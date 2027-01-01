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

//! Which nodes run, for which qubits and couplers, and in what order.

use std::collections::BTreeSet;

use crate::nodes::{Element, Node};
use crate::state::{DeviceState, Status};
use crate::{Error, ErrorKind};

use super::stop::{Tuning, lock};
use super::{NodeRun, Session, get_parking_current};

/// How a tune goes, as each node starts and ends.
// `'a`: the progress borrows the node's name and run from the tune rather than copying them, so a caller reads
// it while it is told and cannot keep it.
#[derive(Debug)]
pub enum Progress<'a> {
    /// A node starts, for these qubits or couplers.
    Started {
        node: &'a str,
        elements: &'a [String],
    },
    /// A node has run.
    Finished { node: &'a str, run: &'a NodeRun },
}

/// The statuses that a coupler parked elsewhere leaves out of date.
enum Stale {
    /// Each qubit node's, of its qubits.
    QubitNodes,
    /// Each parked coupler node's but the one that parked it, which this names.
    ParkedNodesBut(&'static str),
}

impl Session {
    /// Runs the node `name` for every qubit, or every coupler, of the session, calibrated or not.
    pub fn run_node(&mut self, name: &str) -> Result<NodeRun, Error> {
        let node = self.graph.get_node(name)?;
        let elements = self.get_candidates(node).to_vec();
        if elements.is_empty() {
            return Err(Error::invalid_input(format!(
                "{name} calibrates couplers, and the session has none"
            )));
        }
        self.start_tuning();
        let run = self.run_node_on(node, &elements);
        self.end_tuning();
        run
    }

    /// Runs `target`, and the nodes it depends on first, for each element that is not calibrated for them.
    /// An element is run for a node once it is calibrated for each node the node depends on, a coupler for a
    /// qubit's node once both its qubits are: one that fails a node is not run for the nodes after it. Returns
    /// each node that ran, in order, with what it found.
    pub fn tune(&mut self, target: &str) -> Result<Vec<(String, NodeRun)>, Error> {
        self.tune_with(target, |_| {})
    }

    /// As [`Self::tune`], telling `on_progress` as each node starts and ends.
    pub fn tune_with(
        &mut self,
        target: &str,
        // Any function or closure that takes the progress; `FnMut` as it may keep what it was told.
        on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        self.start_tuning();
        let runs = self.tune_nodes(target, on_progress);
        self.end_tuning();
        runs
    }

    /// Runs `nodes` in the order given, each for every qubit, or every coupler, of the session, calibrated
    /// or not, whatever the graph says they depend on: as `run_node` each, but that a qubit or coupler that
    /// fails one is not run for the nodes after it, nor a coupler whose qubit fails one. A node left with
    /// none is skipped. Every name is checked before anything runs. Returns each node that ran, in order,
    /// with what it found.
    pub fn run_nodes(&mut self, nodes: &[&str]) -> Result<Vec<(String, NodeRun)>, Error> {
        self.run_nodes_with(nodes, |_| {})
    }

    /// As [`Self::run_nodes`], telling `on_progress` as each node starts and ends.
    pub fn run_nodes_with(
        &mut self,
        nodes: &[&str],
        on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let nodes = self.get_nodes_to_run(nodes)?;
        self.start_tuning();
        let runs = self.run_each(&nodes, on_progress);
        self.end_tuning();
        runs
    }

    /// Marks in `state` what `node` parking `coupler` elsewhere leaves to be calibrated again: its qubits, and
    /// the parked nodes of each coupler on them.
    pub(super) fn set_parked(
        &self,
        state: &mut DeviceState,
        node: &'static Node,
        coupler: &str,
    ) -> Result<(), Error> {
        let qubits = self.get_roles(coupler)?;
        let couplers = self.get_couplers_of(&qubits)?;
        for qubit in &qubits {
            self.set_not_calibrated(state, qubit, Stale::QubitNodes);
        }
        for other in &couplers {
            self.set_not_calibrated(state, other, Stale::ParkedNodesBut(node.name));
        }
        Ok(())
    }

    /// Runs `target` and its ancestors, for the elements each is still to calibrate.
    fn tune_nodes(
        &mut self,
        target: &str,
        mut on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let mut runs = Vec::new();
        loop {
            // A node that parks a coupler elsewhere leaves its qubits to be calibrated again there, and the
            // tune goes over its nodes again from the first.
            let is_reparked = self.run_pass(target, &mut runs, &mut on_progress)?;
            if !is_reparked {
                return Ok(runs);
            }
        }
    }

    /// The nodes of `names`, each of which the session can run.
    fn get_nodes_to_run(&self, names: &[&str]) -> Result<Vec<&'static Node>, Error> {
        let mut nodes = Vec::new();
        for name in names {
            nodes.push(self.graph.get_node(name)?);
        }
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
        Ok(nodes)
    }

    /// Runs `nodes` in order, leaving out of each what failed an earlier one.
    fn run_each(
        &mut self,
        nodes: &[&'static Node],
        mut on_progress: impl FnMut(Progress<'_>),
    ) -> Result<Vec<(String, NodeRun)>, Error> {
        let mut runs = Vec::new();
        // The qubits and couplers that failed a node of these.
        let mut failed: BTreeSet<String> = BTreeSet::new();
        for node in nodes {
            let elements = self.get_unfailed_elements(node, &failed)?;
            if elements.is_empty() {
                continue;
            }
            self.check_not_stopped("run", node)?;
            let run = self.run_reported(node, &elements, &mut on_progress)?;
            for (element, fit) in &run.fits {
                if fit.is_err() {
                    failed.insert(element.clone());
                }
            }
            runs.push((node.name.to_string(), run));
        }
        Ok(runs)
    }

    /// Goes once over `target` and its ancestors, adding to `runs`, and stops after a node that parks a
    /// coupler elsewhere: whether one did.
    fn run_pass(
        &mut self,
        target: &str,
        runs: &mut Vec<(String, NodeRun)>,
        on_progress: &mut impl FnMut(Progress<'_>),
    ) -> Result<bool, Error> {
        for node in self.graph.get_ancestors(target)? {
            let elements = self.get_uncalibrated_elements(node)?;
            if elements.is_empty() {
                continue;
            }
            self.check_not_stopped("tune", node)?;
            let parked = self.get_parking_currents();
            let run = self.run_reported(node, &elements, on_progress)?;
            runs.push((node.name.to_string(), run));
            if self.get_parking_currents() != parked {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// The qubits, or the couplers, that `node` is not calibrated for and is ready to run for.
    fn get_uncalibrated_elements(&self, node: &'static Node) -> Result<Vec<String>, Error> {
        let qubit_ancestors = self.get_qubit_ancestors(node)?;
        let mut elements = Vec::new();
        for element in self.get_candidates(node) {
            if self.is_due(node, element, &qubit_ancestors)? {
                elements.push(element.clone());
            }
        }
        Ok(elements)
    }

    /// The names of the qubit nodes a coupler's `node` runs after, at any distance; none for a qubit's node.
    fn get_qubit_ancestors(&self, node: &Node) -> Result<Vec<&'static str>, Error> {
        let mut names = Vec::new();
        if node.element.is_coupler() {
            for ancestor in self.graph.get_ancestors(node.name)? {
                if matches!(ancestor.element, Element::Qubit) {
                    names.push(ancestor.name);
                }
            }
        }
        Ok(names)
    }

    /// Whether `element` is not calibrated for `node` and everything it waits for is.
    fn is_due(&self, node: &Node, element: &str, qubit_ancestors: &[&str]) -> Result<bool, Error> {
        let mut is_ready = !self.is_calibrated(element, node.name);
        // A coupler's node waits for its qubits to be calibrated for every qubit node it runs after, not only
        // those it depends on itself: a coupler parked elsewhere leaves them to be calibrated again.
        if node.element.is_coupler() {
            for qubit in self.get_roles(element)? {
                is_ready &= qubit_ancestors
                    .iter()
                    .all(|name| self.is_calibrated(&qubit, name));
            }
        }
        for name in self.graph.get_depends_on(node.name)? {
            is_ready &= self.is_dependency_met(node, element, name)?;
        }
        Ok(is_ready)
    }

    /// Whether `element` is calibrated for the node `dependency`: a coupler, for a qubit's node, once both its
    /// qubits are.
    fn is_dependency_met(
        &self,
        node: &Node,
        element: &str,
        dependency: &str,
    ) -> Result<bool, Error> {
        let dependency_element = self.graph.get_node(dependency)?.element;
        if node.element.is_coupler() && matches!(dependency_element, Element::Qubit) {
            let roles = self.get_roles(element)?;
            return Ok(roles
                .iter()
                .all(|qubit| self.is_calibrated(qubit, dependency)));
        }
        Ok(self.is_calibrated(element, dependency))
    }

    /// Whether the state says `element` is calibrated for `node`.
    fn is_calibrated(&self, element: &str, node: &str) -> bool {
        let Some(statuses) = self.state.cs.get(element) else {
            return false;
        };
        statuses.get(node) == Some(&Status::Calibrated)
    }

    /// The session's qubits or its couplers, whichever `node` calibrates.
    fn get_candidates(&self, node: &Node) -> &[String] {
        if node.element.is_coupler() {
            &self.config.couplers
        } else {
            &self.config.qubits
        }
    }

    /// From here until [`Self::end_tuning`], a [`Stopper`] stops what runs.
    fn start_tuning(&self) {
        *lock(&self.tuning) = Tuning {
            is_running: true,
            is_stopped: false,
            is_putting_back: false,
        };
    }

    /// From here on a [`Stopper`] does nothing.
    fn end_tuning(&self) {
        *lock(&self.tuning) = Tuning::default();
    }

    /// An error of kind `Stopped` if a stop was asked for; `what` is the tune or the run.
    fn check_not_stopped(&self, what: &str, node: &Node) -> Result<(), Error> {
        if lock(&self.tuning).is_stopped {
            return Err(Error::new(
                ErrorKind::Stopped,
                format!("the {what} was stopped before {}", node.name),
            ));
        }
        Ok(())
    }

    /// Runs `node` for `elements`, telling `on_progress` before and after.
    fn run_reported(
        &mut self,
        node: &'static Node,
        elements: &[String],
        on_progress: &mut impl FnMut(Progress<'_>),
    ) -> Result<NodeRun, Error> {
        on_progress(Progress::Started {
            node: node.name,
            elements,
        });
        let run = self.run_node_on(node, elements)?;
        on_progress(Progress::Finished {
            node: node.name,
            run: &run,
        });
        Ok(run)
    }

    /// The qubits, or the couplers, of `node` that are not in `failed`, nor a coupler whose qubit is.
    fn get_unfailed_elements(
        &self,
        node: &Node,
        failed: &BTreeSet<String>,
    ) -> Result<Vec<String>, Error> {
        let mut elements = Vec::new();
        for element in self.get_candidates(node) {
            let mut is_ready = !failed.contains(element);
            if node.element.is_coupler() {
                let roles = self.get_roles(element)?;
                is_ready &= !roles.iter().any(|qubit| failed.contains(qubit));
            }
            if is_ready {
                elements.push(element.clone());
            }
        }
        Ok(elements)
    }

    /// Each coupler's parking current, as its state has it.
    fn get_parking_currents(&self) -> Vec<Option<f64>> {
        (self.config.couplers.iter())
            .map(|coupler| get_parking_current(&self.state, coupler))
            .collect()
    }

    /// The session's couplers that have one of `qubits`.
    fn get_couplers_of(&self, qubits: &[String; 2]) -> Result<Vec<String>, Error> {
        let mut couplers = Vec::new();
        for coupler in &self.config.couplers {
            let roles = self.get_roles(coupler)?;
            if roles.iter().any(|qubit| qubits.contains(qubit)) {
                couplers.push(coupler.clone());
            }
        }
        Ok(couplers)
    }

    /// Marks `element` in `state` not calibrated for each node it was run for whose status is `stale`.
    fn set_not_calibrated(&self, state: &mut DeviceState, element: &str, stale: Stale) {
        let Some(statuses) = state.cs.get_mut(element) else {
            return;
        };
        for (name, status) in statuses.iter_mut() {
            let Ok(node) = self.graph.get_node(name) else {
                continue;
            };
            let is_stale = match stale {
                Stale::QubitNodes => matches!(node.element, Element::Qubit),
                Stale::ParkedNodesBut(parking) => node.name != parking && node.is_parked(),
            };
            if is_stale {
                *status = Status::NotCalibrated;
            }
        }
    }
}
