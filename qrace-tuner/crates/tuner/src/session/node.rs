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

use std::collections::BTreeMap;

use num_complex::Complex64;
use serde_json::json;

use crate::fit::Dataset;
use crate::nodes::{Element, Node};
use crate::state::{DeviceState, ERROR_SUFFIX, Record, Status, remove_value, set_value};
use crate::{Error, Fit, Fits};

use super::datasets::{DatasetElement, get_dataset};
use super::output::{check_node_folder, create_output};
use super::sweeps::Sweeps;
use super::{NodeRun, PARKING_CURRENT, Session, get_parking_current};

impl Session {
    /// Runs `node` for `elements`; an error names the node.
    pub(super) fn run_node_on(
        &mut self,
        node: &'static Node,
        elements: &[String],
    ) -> Result<NodeRun, Error> {
        self.measure_and_keep(node, elements).map_err(|mut error| {
            error.message = format!("{}: {}", node.name, error.message);
            error
        })
    }

    /// Measures the node, writes what it found and keeps the new state, the couplers it moved parked.
    fn measure_and_keep(
        &mut self,
        node: &'static Node,
        elements: &[String],
    ) -> Result<NodeRun, Error> {
        self.check_output(node)?;
        let (run, device_file) = self.measure_node(node, elements)?;
        let mut state = self.state.clone();
        store(&mut state, node, &run);
        self.write_run(node, &run, &device_file, &state)?;
        self.park_and_keep(node, &run, state)?;
        Ok(run)
    }

    /// That the node's results can be written: a folder that cannot be is found before the instruments run,
    /// not after.
    fn check_output(&self, node: &Node) -> Result<(), Error> {
        let Some(folder) = &self.config.output else {
            return Ok(());
        };
        create_output(folder, &self.state)?;
        check_node_folder(&folder.join(node.name))
    }

    /// Measures and analyses `elements`, as the node's kind of element says: the run, and its device file.
    fn measure_node(
        &mut self,
        node: &'static Node,
        elements: &[String],
    ) -> Result<(NodeRun, String), Error> {
        match node.element {
            Element::Qubit => self.run_qubits(node, elements),
            Element::Coupler {
                get_currents,
                search,
            } => self.run_couplers(node, elements, get_currents, search),
            Element::CouplerFit => self.fit_couplers(node, elements),
        }
    }

    /// Runs a qubit node: its qubits measured, gathered into one dataset, and each analysed.
    fn run_qubits(&mut self, node: &Node, qubits: &[String]) -> Result<(NodeRun, String), Error> {
        let records = self.get_node_records(node, qubits)?;
        let measured = self.measure_apart(node, &records)?;
        let parts = get_qubit_parts(records, measured.sweeps, measured.values);
        let dataset = get_dataset(node, node.sweeps, parts);
        let run = analyse_elements(node, qubits, dataset);
        Ok((run, measured.device_file))
    }

    /// Keeps `state` as the session's, each coupler whose parking current the run found parked at it, as
    /// `open` parks it.
    fn park_and_keep(
        &mut self,
        node: &'static Node,
        run: &NodeRun,
        state: DeviceState,
    ) -> Result<(), Error> {
        let parked = self.get_newly_parked(node, run, &state);
        self.ramp_to_parking(node, &parked)?;
        self.state = state;
        for (coupler, _) in parked {
            self.set_parked(node, &coupler)?;
        }
        Ok(())
    }

    /// The couplers whose parking current the run found to be a new one, each with that current.
    fn get_newly_parked(
        &self,
        node: &Node,
        run: &NodeRun,
        state: &DeviceState,
    ) -> Vec<(String, f64)> {
        let mut parked = Vec::new();
        if !node.element.is_coupler() {
            return parked;
        }
        for (coupler, fits) in &run.fits {
            if fits.is_err() {
                continue;
            }
            let Some(current) = get_parking_current(state, coupler) else {
                continue;
            };
            if get_parking_current(&self.state, coupler) != Some(current) {
                parked.push((coupler.clone(), current));
            }
        }
        parked
    }

    /// Ramps each coupler to its new parking current. A coupler is ramped before the state says it is there,
    /// and never beyond its DAC's max_current, whichever node stored the current: all are checked first.
    fn ramp_to_parking(&mut self, node: &Node, parked: &[(String, f64)]) -> Result<(), Error> {
        self.check_parking_currents(node, parked)?;
        for (coupler, current) in parked {
            let dac = self.get_dac(coupler)?;
            self.get_rack()?
                .set_current(dac.module, dac.dac, *current)?;
        }
        Ok(())
    }

    /// That each coupler's new parking current is one its DAC may set.
    fn check_parking_currents(&self, node: &Node, parked: &[(String, f64)]) -> Result<(), Error> {
        for (coupler, current) in parked {
            let dac = self.get_dac(coupler)?;
            if current.abs() > dac.max_current {
                return Err(Error::invalid_input(format!(
                    "{} stores {coupler} {PARKING_CURRENT} as {current} A, beyond its DAC's max_current, ±{} \
                     A: the coupler stays where it is",
                    node.name, dac.max_current
                )));
            }
        }
        Ok(())
    }
}

/// The run of a node: its `dataset`, and what the node's analysis finds of each of `elements` in it.
pub(super) fn analyse_elements(node: &Node, elements: &[String], dataset: Dataset) -> NodeRun {
    let mut fits = BTreeMap::new();
    for element in elements {
        fits.insert(element.clone(), node.analyse_dataset(&dataset, element));
    }
    NodeRun { dataset, fits }
}

/// Each qubit's part of a qubit node's dataset.
fn get_qubit_parts(
    records: Vec<(String, Record)>,
    sweeps: Vec<Sweeps>,
    values: Vec<Vec<Complex64>>,
) -> Vec<DatasetElement> {
    let mut parts = Vec::new();
    for (((qubit, record), (_, points)), values) in records.into_iter().zip(sweeps).zip(values) {
        parts.push(DatasetElement {
            attributes: [("qubit".to_string(), json!(qubit))].into(),
            key: qubit,
            record,
            points,
            values,
        });
    }
    parts
}

/// Stores each element's fits, or marks it not calibrated. An element that fails keeps what it had.
fn store(state: &mut DeviceState, node: &Node, run: &NodeRun) {
    for (element, fits) in &run.fits {
        let status = match fits {
            Ok(fits) => {
                let records = if node.element.is_coupler() {
                    &mut state.couplers
                } else {
                    &mut state.transmons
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
/// what an earlier run stored, which it no longer stands beside.
fn store_fits(record: &mut Record, node: &Node, fits: &Fits) {
    for (fit, field) in node.stored {
        // A list is fits `<fit>[]`, its length, and `<fit>[<index>]`, each item.
        match fits.get(&format!("{fit}[]")) {
            Some(count) => store_list(record, field, fits, fit, count.value as usize),
            None => store_value(record, field, fits.get(*fit)),
        }
    }
}

/// Stores the `count` items of the list `fit` as an array, and their errors if each has one.
fn store_list(record: &mut Record, field: &str, fits: &Fits, fit: &str, count: usize) {
    let mut values = Vec::new();
    let mut errors = Vec::new();
    for index in 0..count {
        if let Some(item) = fits.get(&format!("{fit}[{index}]")) {
            values.push(item.value);
            if let Some(error) = item.error {
                errors.push(error);
            }
        }
    }
    set_value(record, field, json!(values));
    let error_field = format!("{field}{ERROR_SUFFIX}");
    if errors.len() == values.len() && !values.is_empty() {
        set_value(record, &error_field, json!(errors));
    } else {
        remove_value(record, &error_field);
    }
}

/// Stores one fit's value and error, or removes both where the run did not find it.
fn store_value(record: &mut Record, field: &str, fit: Option<&Fit>) {
    let error_field = format!("{field}{ERROR_SUFFIX}");
    match fit {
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
