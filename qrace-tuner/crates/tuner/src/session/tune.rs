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

//! Which nodes run, for which qubits and couplers, and in what order.

use std::collections::BTreeSet;

use serde_json::Value;

use crate::nodes::{Element, Node};
use crate::state::Status;
use crate::{Error, ErrorKind};

use super::stop::{Tuning, lock};
use super::{NodeRun, PARKING_CURRENT, Session};

/// How a tune goes, as each node starts and ends.
#[derive(Debug)]
pub enum Progress<'a> {
    /// A node starts, for these qubits or couplers.
    Started {
        node: &'a str,
        elements: &'a [String],
    },
    Finished {
        node: &'a str,
        run: &'a NodeRun,
    },
}

impl Session {
    /// Runs `node` for every qubit, or every coupler, of the session, analyses what it measured, and stores
    /// each element's fits or marks it not calibrated. An element that fails is in the run's `fits`; an error
    /// is returned only when nothing could be measured. A stop asked for by a [`Stopper`] ends a coupler
    /// node before its next current, with an error of kind `Stopped`; a qubit node runs to its end.
    pub fn run_node(&mut self, name: &str) -> Result<NodeRun, Error> {
        let node = self.graph.get_node(name)?;
        let elements = match node.element.is_coupler() {
            false => self.config.qubits.clone(),
            true => self.config.couplers.clone(),
        };
        if elements.is_empty() {
            return Err(Error::invalid_input(format!(
                "{name} calibrates couplers, and the session has none"
            )));
        }
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
            is_putting_back: false,
        };
        let run = self.run_node_on(node, &elements);
        *lock(&self.tuning) = Tuning::default();
        run
    }

    /// Runs `target`, and the nodes it depends on first, for each element that is not calibrated for them.
    /// An element is run for a node once it is calibrated for each node the node depends on, a coupler for a
    /// qubit's node once both its qubits are: one that fails a node is not run for the nodes after it. Returns
    /// each node that ran, in order, with what it found.
    pub fn tune(&mut self, target: &str) -> Result<Vec<(String, NodeRun)>, Error> {
        self.tune_with(target, |_| {})
    }

    /// As `tune`, telling `on_progress` as each node starts and ends. A stop asked for by a [`Stopper`]
    /// while it runs ends it before the next node, with an error of kind `Stopped`; what the nodes before it
    /// stored is kept.
    pub fn tune_with(
        &mut self,
        target: &str,
        on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
            is_putting_back: false,
        };
        let runs = self.tune_inner(target, on_progress);
        *lock(&self.tuning) = Tuning::default();
        runs
    }

    fn tune_inner(
        &mut self,
        target: &str,
        mut on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let mut runs = Vec::new();
        // A node that parks a coupler elsewhere leaves its qubits to be calibrated again there, and the tune
        // goes over its nodes again from the first.
        'pass: loop {
            for node in self.graph.get_ancestors(target)? {
                let depends_on = self.graph.get_depends_on(node.name)?;
                let is_calibrated = |element: &str, name: &str| {
                    (self.state.cs.get(element)).and_then(|statuses| statuses.get(name))
                        == Some(&Status::Calibrated)
                };
                let candidates = match node.element.is_coupler() {
                    false => &self.config.qubits,
                    true => &self.config.couplers,
                };
                // A coupler's node waits for its qubits to be calibrated for every qubit node it runs after,
                // not only those it depends on itself: a coupler parked elsewhere leaves them to be calibrated
                // again.
                let qubit_ancestors: Vec<&str> = match node.element.is_coupler() {
                    false => Vec::new(),
                    true => (self.graph.get_ancestors(node.name)?.into_iter())
                        .filter(|other| matches!(other.element, Element::Qubit))
                        .map(|other| other.name)
                        .collect(),
                };
                let mut elements = Vec::new();
                for element in candidates {
                    let mut is_ready = !is_calibrated(element, node.name);
                    if node.element.is_coupler() {
                        for qubit in self.get_roles(element)? {
                            is_ready &= qubit_ancestors
                                .iter()
                                .all(|name| is_calibrated(&qubit, name));
                        }
                    }
                    for name in depends_on {
                        let is_done = match (node.element, self.graph.get_node(name)?.element) {
                            (coupler, Element::Qubit) if coupler.is_coupler() => {
                                (self.get_roles(element)?.iter())
                                    .all(|qubit| is_calibrated(qubit, name))
                            }
                            _ => is_calibrated(element, name),
                        };
                        is_ready &= is_done;
                    }
                    if is_ready {
                        elements.push(element.clone());
                    }
                }
                if elements.is_empty() {
                    continue;
                }
                if lock(&self.tuning).is_stopped {
                    return Err(Error::new(
                        ErrorKind::Stopped,
                        format!("the tune was stopped before {}", node.name),
                    ));
                }
                on_progress(Progress::Started {
                    node: node.name,
                    elements: &elements,
                });
                let parked = self.get_parking_currents();
                let run = self.run_node_on(node, &elements)?;
                on_progress(Progress::Finished {
                    node: node.name,
                    run: &run,
                });
                runs.push((node.name.to_string(), run));
                if self.get_parking_currents() != parked {
                    continue 'pass;
                }
            }
            break;
        }
        Ok(runs)
    }

    /// Runs `nodes` in the order given, each for every qubit, or every coupler, of the session, calibrated
    /// or not, whatever the graph says they depend on: as `run_node` each, but that a qubit or coupler that
    /// fails one is not run for the nodes after it, nor a coupler whose qubit fails one. A node left with
    /// none is skipped. Every name is checked before anything runs. Returns each node that ran, in order,
    /// with what it found.
    pub fn run_nodes(&mut self, nodes: &[&str]) -> Result<Vec<(String, NodeRun)>, Error> {
        self.run_nodes_with(nodes, |_| {})
    }

    /// As `run_nodes`, telling `on_progress` as each node starts and ends. A stop asked for by a
    /// [`Stopper`] while it runs ends it before the next node, or a coupler node before its next current,
    /// with an error of kind `Stopped`; what the nodes before it stored is kept.
    pub fn run_nodes_with(
        &mut self,
        nodes: &[&str],
        on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let nodes = (nodes.iter())
            .map(|name| self.graph.get_node(name))
            .collect::<Result<Vec<_>, _>>()?;
        if nodes.is_empty() {
            return Err(Error::invalid_input("no node is given to run"));
        }
        if let Some(node) = nodes.iter().find(|node| node.element.is_coupler())
            && self.config.couplers.is_empty()
        {
            return Err(Error::invalid_input(format!(
                "{} calibrates couplers, and the session has none",
                node.name
            )));
        }
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
            is_putting_back: false,
        };
        let runs = self.run_nodes_inner(&nodes, on_progress);
        *lock(&self.tuning) = Tuning::default();
        runs
    }

    fn run_nodes_inner(
        &mut self,
        nodes: &[&'static Node],
        mut on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let mut runs = Vec::new();
        // The qubits and couplers that failed a node of these.
        let mut failed: BTreeSet<String> = BTreeSet::new();
        for node in nodes {
            let candidates = match node.element.is_coupler() {
                false => &self.config.qubits,
                true => &self.config.couplers,
            };
            let mut elements = Vec::new();
            for element in candidates {
                let mut is_ready = !failed.contains(element);
                if node.element.is_coupler() {
                    is_ready &=
                        !(self.get_roles(element)?.iter()).any(|qubit| failed.contains(qubit));
                }
                if is_ready {
                    elements.push(element.clone());
                }
            }
            if elements.is_empty() {
                continue;
            }
            if lock(&self.tuning).is_stopped {
                return Err(Error::new(
                    ErrorKind::Stopped,
                    format!("the run was stopped before {}", node.name),
                ));
            }
            on_progress(Progress::Started {
                node: node.name,
                elements: &elements,
            });
            let run = self.run_node_on(node, &elements)?;
            on_progress(Progress::Finished {
                node: node.name,
                run: &run,
            });
            for (element, fit) in &run.fits {
                if fit.is_err() {
                    failed.insert(element.clone());
                }
            }
            runs.push((node.name.to_string(), run));
        }
        Ok(runs)
    }

    /// Each coupler's parking current, as its state has it.
    fn get_parking_currents(&self) -> Vec<Option<f64>> {
        (self.config.couplers.iter())
            .map(|coupler| {
                (self.state.couplers.get(coupler))
                    .and_then(|record| record.get(PARKING_CURRENT))
                    .and_then(Value::as_f64)
            })
            .collect()
    }

    /// Marks what a coupler's new parking current leaves to be calibrated again: every node of its qubits,
    /// whose frequencies it moves; and the nodes of each coupler of those qubits that measure at or around
    /// its parking current, but `node`, which found it.
    pub(super) fn set_parked(&mut self, node: &'static Node, coupler: &str) -> Result<(), Error> {
        let qubits = self.get_roles(coupler)?;
        let mut couplers = Vec::new();
        for other in &self.config.couplers {
            let roles = self.get_roles(other)?;
            if roles.iter().any(|qubit| qubits.contains(qubit)) {
                couplers.push(other.clone());
            }
        }
        let graph = &self.graph;
        let mut set = |element: &str, is_stale: &dyn Fn(&'static Node) -> bool| {
            if let Some(statuses) = self.state.cs.get_mut(element) {
                for (name, status) in statuses.iter_mut() {
                    if graph.get_node(name).is_ok_and(is_stale) {
                        *status = Status::NotCalibrated;
                    }
                }
            }
        };
        for qubit in &qubits {
            set(qubit, &|other| matches!(other.element, Element::Qubit));
        }
        for other in &couplers {
            set(other, &|other| other.name != node.name && other.is_parked());
        }
        Ok(())
    }
}
