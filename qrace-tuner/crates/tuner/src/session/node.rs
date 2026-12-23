// This code is part of rfqontrol-tuner.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! One run of a node: measured, stored and written.

use std::fs;

use serde_json::{Value, json};

use crate::nodes::{Element, Node};
use crate::state::{DeviceState, ERROR_SUFFIX, Record, Status, remove_value, set_value};
use crate::{Error, ErrorKind, Fits};

use super::datasets::{DatasetElement, get_dataset};
use super::output::{RESULTS_FILE, check_node_folder, write_file};
use super::{NodeRun, PARKING_CURRENT, Session};

impl Session {
    /// Runs `node` for `elements`; an error names the node.
    pub(super) fn run_node_on(
        &mut self,
        node: &'static Node,
        elements: &[String],
    ) -> Result<NodeRun, Error> {
        self.run_node_inner(node, elements).map_err(|mut error| {
            error.message = format!("{}: {}", node.name, error.message);
            error
        })
    }

    fn run_node_inner(
        &mut self,
        node: &'static Node,
        elements: &[String],
    ) -> Result<NodeRun, Error> {
        // A folder that cannot be written is found before the instruments run, not after.
        if let Some(folder) = &self.config.output {
            fs::create_dir_all(folder).map_err(|error| {
                Error::new(ErrorKind::Io, format!("{}: {error}", folder.display()))
            })?;
            write_file(&folder.join(RESULTS_FILE), &self.state.to_json())?;
            check_node_folder(&folder.join(node.name))?;
        }
        let (run, device_file) = match node.element {
            Element::Qubit => {
                let records = self.get_node_records(node, elements)?;
                let measured = self.measure_apart(node, &records)?;
                let parts: Vec<DatasetElement> =
                    (records.iter().zip(measured.sweeps).zip(measured.values))
                        .map(|(((qubit, record), (_, points)), values)| DatasetElement {
                            key: qubit.clone(),
                            attributes: [("qubit".to_string(), json!(qubit))].into(),
                            record: record.clone(),
                            points,
                            values,
                        })
                        .collect();
                let dataset = get_dataset(node, node.sweeps, parts);
                let fits = (elements.iter())
                    .map(|qubit| (qubit.clone(), node.analyse_dataset(&dataset, qubit)))
                    .collect();
                (NodeRun { dataset, fits }, measured.device_file)
            }
            Element::Coupler {
                get_currents,
                search,
            } => self.run_couplers(node, elements, get_currents, search)?,
            Element::CouplerFit => self.fit_couplers(node, elements)?,
        };
        let mut state = self.state.clone();
        store(&mut state, node, &run);
        self.write_run(node, &run, &device_file, &state)?;
        // A coupler whose parking current the node found is parked at it, as `open` parks it.
        let parked: Vec<(String, f64)> = (run.fits.iter())
            .filter(|(_, fits)| node.element.is_coupler() && fits.is_ok())
            .filter_map(|(coupler, _)| {
                let current = state
                    .couplers
                    .get(coupler)?
                    .get(PARKING_CURRENT)?
                    .as_f64()?;
                let before = (self.state.couplers.get(coupler))
                    .and_then(|record| record.get(PARKING_CURRENT))
                    .and_then(Value::as_f64);
                (before != Some(current)).then(|| (coupler.clone(), current))
            })
            .collect();
        // The coupler is ramped before the state says it is there, and never beyond its DAC's max_current,
        // whichever node stored the current.
        for (coupler, current) in &parked {
            let dac = self.get_dac(coupler)?;
            if current.abs() > dac.max_current {
                return Err(Error::invalid_input(format!(
                    "{} stores {coupler} {PARKING_CURRENT} as {current} A, beyond its DAC's max_current, ±{} \
                     A: the coupler stays where it is",
                    node.name, dac.max_current
                )));
            }
        }
        for (coupler, current) in &parked {
            let dac = self.get_dac(coupler)?;
            self.get_rack()?
                .set_current(dac.module, dac.dac, *current)?;
        }
        self.state = state;
        for (coupler, _) in parked {
            self.set_parked(node, &coupler)?;
        }
        Ok(run)
    }
}

/// Stores each element's fits, or marks it not calibrated. An element that fails keeps what it had.
fn store(state: &mut DeviceState, node: &Node, run: &NodeRun) {
    for (element, fits) in &run.fits {
        let status = match fits {
            Ok(fits) => {
                let records = match node.element.is_coupler() {
                    false => &mut state.transmons,
                    true => &mut state.couplers,
                };
                let record = records.entry(element.clone()).or_default();
                store_fits(record, node, fits);
                Status::Calibrated
            }
            Err(_) => Status::NotCalibrated,
        };
        let statuses = state.cs.entry(element.clone()).or_default();
        statuses.insert(node.name.to_string(), status);
    }
}

/// Stores each of the node's fits; a field whose fit the run did not find, or found with no error, loses
/// what an earlier run stored, which it no longer stands beside. A list is fits `<fit>[]`, its length, and
/// `<fit>[<index>]`, each item, stored as an array.
fn store_fits(record: &mut Record, node: &Node, fits: &Fits) {
    for (fit, field) in node.stored {
        let error_field = format!("{field}{ERROR_SUFFIX}");
        if let Some(count) = fits.get(&format!("{fit}[]")) {
            let items: Vec<Option<&crate::Fit>> = (0..count.value as usize)
                .map(|index| fits.get(&format!("{fit}[{index}]")))
                .collect();
            let values: Vec<f64> = items.iter().flatten().map(|item| item.value).collect();
            set_value(record, field, json!(values));
            let errors: Vec<f64> = items
                .iter()
                .flatten()
                .filter_map(|item| item.error)
                .collect();
            match errors.len() == values.len() && !values.is_empty() {
                true => set_value(record, &error_field, json!(errors)),
                false => remove_value(record, &error_field),
            }
            continue;
        }
        match fits.get(*fit) {
            Some(fit) => {
                set_value(record, field, json!(fit.value));
                match fit.error {
                    Some(error) => set_value(record, &error_field, json!(error)),
                    None => remove_value(record, &error_field),
                }
            }
            None => {
                remove_value(record, field);
                remove_value(record, &error_field);
            }
        }
    }
}
