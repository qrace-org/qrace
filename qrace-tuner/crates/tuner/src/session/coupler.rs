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

//! A coupler node's runs: its couplers in rounds, at each of their currents.

use serde_json::{Value, json};

use crate::Error;
use crate::config::SpiDac;
use crate::nodes::common::get_points;
use crate::nodes::{Node, Search, Strategy};
use crate::state::{Record, get_value};

use super::datasets::{DatasetElement, get_coupler_dataset};
use super::stop::lock;
use super::{COUPLER_STATE, NodeRun, Session};

/// A coupler node's settings of its search's stride and strategy.
pub(super) const STRIDE: &str = "coarse_stride";
const STRATEGY: &str = "search";

impl Session {
    /// Runs a coupler node: its couplers in rounds, none of whose couplers share a qubit, each round's
    /// qubits measured together at each of its couplers' currents. The dataset names each qubit's axes and
    /// variable by its coupler and itself, `<coupler>_<qubit>`, its attributes saying which is which. A node
    /// with a search measures a part of its grid: see [`Search`].
    pub(super) fn run_couplers(
        &mut self,
        node: &'static Node,
        couplers: &[String],
        get_currents: fn(&str, &Record) -> Result<Vec<f64>, Error>,
        search: Option<Search>,
    ) -> Result<(NodeRun, String), Error> {
        let mut plans = Vec::new();
        for coupler in couplers {
            let record = self.get_coupler_record(node, coupler)?;
            let roles = self.get_roles(coupler)?;
            let currents = get_currents(coupler, &record)?;
            let dac = self.get_dac(coupler)?;
            if currents.is_empty()
                || !(currents.iter())
                    .all(|current| current.is_finite() && current.abs() <= dac.max_current)
            {
                return Err(Error::invalid_input(format!(
                    "{coupler} sweeps currents {currents:?}: give at least one, each within ±{} A, its DAC's \
                     max_current",
                    dac.max_current
                )));
            }
            let (stride, strategy) = match search {
                Some(search) => (
                    get_points(&record, coupler, STRIDE, 1.0, search.stride as f64)?,
                    get_strategy(&record, coupler, search.strategy)?,
                ),
                None => (1, Strategy::Grid),
            };
            plans.push(Plan {
                coupler: coupler.clone(),
                roles,
                currents,
                dac,
                record,
                stride,
                strategy,
            });
        }
        // Couplers measured together share no qubit, and none of their qubits are to be measured apart.
        let apart = self.get_apart(node)?;
        let mut rounds: Vec<Vec<usize>> = Vec::new();
        for (index, plan) in plans.iter().enumerate() {
            let shares = |round: &Vec<usize>| {
                (round.iter()).any(|other| {
                    (plans[*other].roles.iter()).any(|qubit| {
                        plan.roles.contains(qubit)
                            || (plan.roles.iter()).any(|own| self.are_apart(own, qubit, apart))
                    })
                })
            };
            match rounds.iter_mut().find(|round| !shares(round)) {
                Some(round) => round.push(index),
                None => rounds.push(vec![index]),
            }
        }
        for round in &rounds {
            let first = &plans[round[0]];
            if let Some(index) = round
                .iter()
                .find(|index| plans[**index].strategy != first.strategy)
            {
                return Err(Error::invalid_input(format!(
                    "{} and {} are measured together and search differently: give each the same search",
                    first.coupler, plans[*index].coupler
                )));
            }
            if let Some(index) = round
                .iter()
                .find(|index| plans[**index].stride != first.stride)
            {
                return Err(Error::invalid_input(format!(
                    "{} and {} are measured together with a coarse_stride of {} and {}: give each the same",
                    first.coupler, plans[*index].coupler, first.stride, plans[*index].stride
                )));
            }
            let count = plans[round[0]].currents.len();
            if let Some(index) = round
                .iter()
                .find(|index| plans[**index].currents.len() != count)
            {
                return Err(Error::invalid_input(format!(
                    "{} and {} are measured together and sweep {} and {} currents: give each as many",
                    plans[round[0]].coupler,
                    plans[*index].coupler,
                    count,
                    plans[*index].currents.len()
                )));
            }
        }
        let mut parts = Vec::new();
        let mut device_file = None;
        for round in &rounds {
            let plans: Vec<&Plan> = round.iter().map(|index| &plans[*index]).collect();
            let previous = (plans.iter())
                .map(|plan| {
                    self.get_rack()?
                        .get_current(plan.dac.module, plan.dac.dac)
                        .map_err(Error::from)
                })
                .collect::<Result<Vec<f64>, Error>>()?;
            let measured = self.measure_round(node, &plans, search);
            // The currents are put back however the round ends, and a stop does not interrupt it.
            lock(&self.tuning).is_putting_back = true;
            let put_back = (plans.iter().zip(&previous)).try_for_each(|(plan, current)| {
                Ok::<_, Error>(self.get_rack()?.set_current(
                    plan.dac.module,
                    plan.dac.dac,
                    *current,
                )?)
            });
            lock(&self.tuning).is_putting_back = false;
            let (round_parts, round_file) = match (measured, put_back) {
                (Ok(measured), Ok(())) => measured,
                (Ok(_), Err(error)) => return Err(error),
                (Err(error), Ok(())) => return Err(error),
                (Err(first), Err(error)) => {
                    return Err(Error::new(
                        first.kind,
                        format!(
                            "{}; then putting the currents back: {}",
                            first.message, error.message
                        ),
                    ));
                }
            };
            parts.extend(round_parts);
            device_file.get_or_insert(round_file);
        }
        let mut dataset = get_coupler_dataset(node, parts);
        dataset
            .attributes
            .insert("couplers".into(), json!(couplers));
        let fits = (couplers.iter())
            .map(|coupler| (coupler.clone(), node.analyse_dataset(&dataset, coupler)))
            .collect();
        let device_file = device_file.expect("a node has a coupler, so a round");
        Ok((NodeRun { dataset, fits }, device_file))
    }

    /// Runs a coupler node that measures nothing: its dataset keeps each coupler's record and its qubits'
    /// kept fields in their attributes, over no points, and its analysis fits them.
    pub(super) fn fit_couplers(
        &mut self,
        node: &'static Node,
        couplers: &[String],
    ) -> Result<(NodeRun, String), Error> {
        let mut parts = Vec::new();
        for coupler in couplers {
            let record = self.get_coupler_record(node, coupler)?;
            let roles = self.get_roles(coupler)?;
            let records = self.get_node_records(node, &roles)?;
            for ((qubit, qubit_record), role) in records.into_iter().zip(["control", "target"]) {
                for field in node.needs {
                    get_value(&qubit_record, field).ok_or_else(|| {
                        Error::invalid_input(format!(
                            "{qubit} has no {field}, which {} needs",
                            node.name
                        ))
                    })?;
                }
                parts.push(DatasetElement {
                    key: format!("{coupler}_{qubit}"),
                    attributes: [
                        ("qubit".to_string(), json!(qubit)),
                        ("coupler".to_string(), json!(coupler)),
                        ("role".to_string(), json!(role)),
                        (COUPLER_STATE.to_string(), Value::Object(record.clone())),
                    ]
                    .into(),
                    record: qubit_record,
                    points: vec![Vec::new()],
                    values: Vec::new(),
                });
            }
        }
        let mut dataset = get_coupler_dataset(node, parts);
        dataset
            .attributes
            .insert("couplers".into(), json!(couplers));
        let fits = (couplers.iter())
            .map(|coupler| (coupler.clone(), node.analyse_dataset(&dataset, coupler)))
            .collect();
        Ok((NodeRun { dataset, fits }, String::new()))
    }
}

/// A coupler of a node's run: its qubits, control and target, its currents, its DAC, its record, and its
/// search's stride.
pub(super) struct Plan {
    pub(super) coupler: String,
    pub(super) roles: [String; 2],
    pub(super) currents: Vec<f64>,
    pub(super) dac: SpiDac,
    pub(super) record: Record,
    pub(super) stride: usize,
    pub(super) strategy: Strategy,
}

/// The coupler's `search`, or the node's.
pub(super) fn get_strategy(
    record: &Record,
    coupler: &str,
    default: Strategy,
) -> Result<Strategy, Error> {
    let Some(value) = get_value(record, STRATEGY) else {
        return Ok(default);
    };
    (Strategy::NAMES.iter())
        .find(|(name, _)| value.as_str() == Some(name))
        .map(|(_, strategy)| *strategy)
        .ok_or_else(|| {
            let names: Vec<&str> = Strategy::NAMES.iter().map(|(name, _)| *name).collect();
            Error::invalid_input(format!(
                "{coupler} search is {value}: give one of {}",
                names.join(", ")
            ))
        })
}
