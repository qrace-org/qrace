// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! A coupler node's runs: its couplers in rounds, at each of their currents.

use qrace_control::spirack::SpiDac;
use serde_json::json;

use crate::Error;
use crate::nodes::common::get_points;
use crate::nodes::{Node, Search, Strategy};
use crate::state::{Record, get_value};

use super::datasets::{DatasetElement, get_coupler_dataset};
use super::limits::{Grid, check_current, check_found_current};
use super::node::analyse_elements;
use super::search::{get_every, get_round_records, get_used_search};
use super::stop::lock;
use super::{NodeRun, SIDES, Session};

/// A coupler node's settings of its search's stride and strategy.
pub(super) const STRIDE: &str = "coarse_stride";
const STRATEGY: &str = "search";

/// A coupler of a node's run.
#[derive(Clone)]
pub(super) struct Plan {
    pub(super) coupler: String,
    /// Its control and its target qubit.
    pub(super) roles: [String; 2],
    pub(super) currents: Vec<f64>,
    pub(super) dac: SpiDac,
    pub(super) record: Record,
    pub(super) stride: usize,
    pub(super) strategy: Strategy,
}

impl Plan {
    /// The plan over every `stride`-th of its currents and the last.
    pub(super) fn with_every(&self, stride: usize) -> Self {
        let mut plan = self.clone();
        plan.currents = (get_every(stride, self.currents.len()).iter())
            .map(|index| self.currents[*index])
            .collect();
        plan
    }

    /// The plan over the currents less than `stride` steps from `current`, one of its own. At an end of the
    /// sweep it goes on further to the other side, as couplers measured together sweep as many currents each.
    pub(super) fn with_currents_near(&self, current: f64, stride: usize) -> Self {
        let count = self.currents.len();
        let width = (2 * stride - 1).min(count);
        let index = (self.currents.iter())
            .position(|own| *own == current)
            .unwrap_or(0);
        let start = index.saturating_sub(stride - 1).min(count - width);
        let mut plan = self.clone();
        plan.currents = self.currents[start..start + width].to_vec();
        plan
    }
}

impl Session {
    /// Runs a coupler node that measures: its couplers in rounds, and the analysis of each. Also gives the
    /// device file of the first run.
    pub(super) fn run_couplers(
        &mut self,
        node: &'static Node,
        couplers: &[String],
        get_currents: fn(&str, &Record) -> Result<Vec<f64>, Error>,
        search: Option<Search>,
    ) -> Result<(NodeRun, String), Error> {
        let plans = self.get_plans(node, couplers, get_currents, search)?;
        let rounds = self.get_rounds(node, &plans)?;
        for round in &rounds {
            check_round(&plans, round)?;
        }
        self.check_rounds(node, &plans, &rounds, search)?;
        let (parts, device_file) = self.measure_rounds(node, &plans, &rounds, search)?;
        let run = analyse_couplers(node, couplers, parts);
        Ok((run, device_file))
    }

    /// Runs a coupler node that measures nothing: the analysis of what the state has of each coupler. There is
    /// no device file.
    pub(super) fn fit_couplers(
        &mut self,
        node: &'static Node,
        couplers: &[String],
    ) -> Result<(NodeRun, String), Error> {
        let mut parts = Vec::new();
        for coupler in couplers {
            parts.extend(self.get_kept_parts(node, coupler)?);
        }
        let run = analyse_couplers(node, couplers, parts);
        Ok((run, String::new()))
    }

    /// What each coupler's run takes.
    fn get_plans(
        &self,
        node: &Node,
        couplers: &[String],
        get_currents: fn(&str, &Record) -> Result<Vec<f64>, Error>,
        search: Option<Search>,
    ) -> Result<Vec<Plan>, Error> {
        let mut plans = Vec::new();
        for coupler in couplers {
            plans.push(self.get_plan(node, coupler, get_currents, search)?);
        }
        Ok(plans)
    }

    /// What a coupler's run takes, from its record and the node's configuration.
    fn get_plan(
        &self,
        node: &Node,
        coupler: &str,
        get_currents: fn(&str, &Record) -> Result<Vec<f64>, Error>,
        search: Option<Search>,
    ) -> Result<Plan, Error> {
        let record = self.get_coupler_record(node, coupler)?;
        let roles = self.get_roles(coupler)?;
        let currents = get_currents(coupler, &record)?;
        let dac = self.get_dac(coupler)?;
        check_currents(coupler, &currents, dac)?;
        for current in &currents {
            check_current(self.config.limits.as_ref(), coupler, *current)?;
        }
        let (stride, strategy) = match search {
            Some(search) => (
                get_points(&record, coupler, STRIDE, 1.0, search.stride as f64)?,
                get_strategy(&record, coupler, search.strategy)?,
            ),
            None => (1, Strategy::Grid),
        };
        Ok(Plan {
            coupler: coupler.to_string(),
            roles,
            currents,
            dac,
            record,
            stride,
            strategy,
        })
    }

    /// The couplers, as places in `plans`, in groups to measure together: couplers measured together share no
    /// qubit, and none of their qubits are to be measured apart.
    fn get_rounds(&self, node: &Node, plans: &[Plan]) -> Result<Vec<Vec<usize>>, Error> {
        let limits = self.get_apart(node)?;
        let mut rounds: Vec<Vec<usize>> = Vec::new();
        for (index, plan) in plans.iter().enumerate() {
            let mut free = None;
            for round in rounds.iter_mut() {
                let is_shared = (round.iter())
                    .any(|other| self.are_coupled_apart(plan, &plans[*other], limits));
                if !is_shared {
                    free = Some(round);
                    break;
                }
            }
            match free {
                Some(round) => round.push(index),
                None => rounds.push(vec![index]),
            }
        }
        Ok(rounds)
    }

    /// Whether two couplers cannot be measured together: a qubit of one is, or is to be measured apart from,
    /// a qubit of the other.
    fn are_coupled_apart(&self, plan: &Plan, other: &Plan, limits: (f64, f64)) -> bool {
        other.roles.iter().any(|qubit| {
            plan.roles.contains(qubit)
                || (plan.roles.iter()).any(|own| self.are_apart(own, qubit, limits))
        })
    }

    /// That what the rounds measure is within the limits: of a search, every point that it may choose, but for the
    /// frequencies that follow a qubit, which are known only as it goes.
    fn check_rounds(
        &mut self,
        node: &Node,
        plans: &[Plan],
        rounds: &[Vec<usize>],
        search: Option<Search>,
    ) -> Result<(), Error> {
        if self.config.limits.is_none() {
            return Ok(());
        }
        let mut grids = Vec::new();
        for round in rounds {
            let plans: Vec<&Plan> = round.iter().map(|index| &plans[*index]).collect();
            let couplers = plans.iter();
            grids.push(Grid {
                records: get_round_records(self, node, &plans)?,
                couplers: couplers
                    .map(|plan| (plan.coupler.clone(), plan.record.clone()))
                    .collect(),
                currents: plans[0].currents.len(),
                is_searched: get_used_search(node, &plans, search).is_some(),
            });
        }
        self.check_grids(node, &grids)?;
        self.check_found_currents(plans)
    }

    /// That each coupler is within the limits now, as it is put back where it was once it is measured.
    fn check_found_currents(&mut self, plans: &[Plan]) -> Result<(), Error> {
        let currents = self.read_currents(&plans.iter().collect::<Vec<&Plan>>())?;
        for (plan, current) in plans.iter().zip(currents) {
            check_found_current(self.config.limits.as_ref(), &plan.coupler, current)?;
        }
        Ok(())
    }

    /// Measures each round, and gives the couplers' parts of the dataset and the first run's device file.
    fn measure_rounds(
        &mut self,
        node: &'static Node,
        plans: &[Plan],
        rounds: &[Vec<usize>],
        search: Option<Search>,
    ) -> Result<(Vec<DatasetElement>, String), Error> {
        let mut parts = Vec::new();
        let mut device_file = None;
        for round in rounds {
            let round_plans: Vec<&Plan> = round.iter().map(|index| &plans[*index]).collect();
            let (round_parts, round_file) =
                self.measure_and_put_back(node, &round_plans, search)?;
            parts.extend(round_parts);
            device_file.get_or_insert(round_file);
        }
        let device_file = device_file.expect("a node has a coupler, so a round");
        Ok((parts, device_file))
    }

    /// Measures a round, then puts each coupler's current back to what it was, however the round ended.
    fn measure_and_put_back(
        &mut self,
        node: &'static Node,
        plans: &[&Plan],
        search: Option<Search>,
    ) -> Result<(Vec<DatasetElement>, String), Error> {
        let previous = self.read_currents(plans)?;
        let measured = self.measure_round(node, plans, search);
        let put_back = self.put_currents_back(plans, &previous);
        match (measured, put_back) {
            (Ok(measured), Ok(())) => Ok(measured),
            (Ok(_), Err(error)) => Err(error),
            (Err(error), Ok(())) => Err(error),
            (Err(first), Err(error)) => Err(Error::new(
                first.kind,
                format!(
                    "{}; then putting the currents back: {}",
                    first.message, error.message
                ),
            )),
        }
    }

    /// The current each plan's DAC is at.
    fn read_currents(&mut self, plans: &[&Plan]) -> Result<Vec<f64>, Error> {
        let mut currents = Vec::new();
        for plan in plans {
            let current = self
                .get_rack()?
                .get_current(plan.dac.module, plan.dac.dac)?;
            currents.push(current);
        }
        Ok(currents)
    }

    /// Sets the DACs back to `currents`; a stop does not interrupt it.
    fn put_currents_back(&mut self, plans: &[&Plan], currents: &[f64]) -> Result<(), Error> {
        lock(&self.tuning).is_putting_back = true;
        let put_back = self.set_currents(plans, currents);
        lock(&self.tuning).is_putting_back = false;
        put_back
    }

    /// Sets each plan's DAC to its current of `currents`, stopping at the first that fails.
    fn set_currents(&mut self, plans: &[&Plan], currents: &[f64]) -> Result<(), Error> {
        for (plan, current) in plans.iter().zip(currents) {
            self.get_rack()?
                .set_current(plan.dac.module, plan.dac.dac, *current)?;
        }
        Ok(())
    }

    /// What a coupler's dataset keeps of each of its qubits when nothing is measured: the records, and no
    /// points.
    fn get_kept_parts(&self, node: &Node, coupler: &str) -> Result<Vec<DatasetElement>, Error> {
        let record = self.get_coupler_record(node, coupler)?;
        let roles = self.get_roles(coupler)?;
        let records = self.get_node_records(node, &roles)?;
        let mut parts = Vec::new();
        for ((qubit, qubit_record), side) in records.into_iter().zip(SIDES) {
            check_needs(node, &qubit, &qubit_record)?;
            parts.push(DatasetElement::of_coupler_qubit(
                coupler,
                &record,
                &qubit,
                side,
                qubit_record,
                vec![Vec::new()],
                Vec::new(),
            ));
        }
        Ok(parts)
    }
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
    for (name, strategy) in Strategy::NAMES {
        if value.as_str() == Some(name) {
            return Ok(strategy);
        }
    }
    let names = Strategy::NAMES.map(|entry| entry.0);
    Err(Error::invalid_input(format!(
        "{coupler} search is {value}: give one of {}",
        names.join(", ")
    )))
}

/// That a coupler sweeps at least one current, each within its DAC's limit.
fn check_currents(coupler: &str, currents: &[f64], dac: SpiDac) -> Result<(), Error> {
    let is_within = |current: &f64| current.is_finite() && current.abs() <= dac.max_current;
    if currents.is_empty() || !currents.iter().all(is_within) {
        return Err(Error::invalid_input(format!(
            "{coupler} sweeps currents {currents:?}: give at least one, each within ±{} A, its DAC's \
             max_current",
            dac.max_current
        )));
    }
    Ok(())
}

/// That the couplers of a round search alike and sweep as many currents, as their programs are run together.
fn check_round(plans: &[Plan], round: &[usize]) -> Result<(), Error> {
    let first = &plans[round[0]];
    let others: Vec<&Plan> = round.iter().map(|index| &plans[*index]).collect();
    if let Some(other) = others.iter().find(|other| other.strategy != first.strategy) {
        return Err(Error::invalid_input(format!(
            "{} and {} are measured together and search differently: give each the same search",
            first.coupler, other.coupler
        )));
    }
    if let Some(other) = others.iter().find(|other| other.stride != first.stride) {
        return Err(Error::invalid_input(format!(
            "{} and {} are measured together with a coarse_stride of {} and {}: give each the same",
            first.coupler, other.coupler, first.stride, other.stride
        )));
    }
    let count = first.currents.len();
    if let Some(other) = others.iter().find(|other| other.currents.len() != count) {
        return Err(Error::invalid_input(format!(
            "{} and {} are measured together and sweep {} and {} currents: give each as many",
            first.coupler,
            other.coupler,
            count,
            other.currents.len()
        )));
    }
    Ok(())
}

/// The run of a coupler node: its dataset, and what the node's analysis finds of each coupler in it.
fn analyse_couplers(node: &Node, couplers: &[String], parts: Vec<DatasetElement>) -> NodeRun {
    let mut dataset = get_coupler_dataset(node, parts);
    dataset
        .attributes
        .insert("couplers".into(), json!(couplers));
    analyse_elements(node, couplers, dataset)
}

/// That the qubit's record has every value the node needs.
fn check_needs(node: &Node, qubit: &str, record: &Record) -> Result<(), Error> {
    for field in node.needs {
        if get_value(record, field).is_none() {
            return Err(Error::invalid_input(format!(
                "{qubit} has no {field}, which {} needs",
                node.name
            )));
        }
    }
    Ok(())
}
