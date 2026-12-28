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

//! The nodes a session runs, and what each runs after: this library's, or a caller's.

use std::collections::BTreeMap;

use super::{NODES, Node};
use crate::Error;
use crate::device_file::FIELDS;

/// The nodes a session runs, and the nodes each runs after, for an element.
#[derive(Debug, Clone)]
pub struct Graph {
    nodes: Vec<&'static Node>,
    depends_on: BTreeMap<&'static str, Vec<&'static str>>,
}

impl Default for Graph {
    /// This library's nodes, each after the nodes its `depends_on` names, as tergite-tuner's graph.
    fn default() -> Self {
        Self {
            nodes: NODES.to_vec(),
            depends_on: (NODES.iter())
                .map(|node| (node.name, node.depends_on.to_vec()))
                .collect(),
        }
    }
}

impl Graph {
    /// Adds a node of the caller's, after the nodes its `depends_on` names. Its name must be new, and each
    /// node it depends on in the graph.
    pub fn add_node(&mut self, node: &'static Node) -> Result<(), Error> {
        if self.nodes.iter().any(|known| known.name == node.name) {
            return Err(Error::invalid_input(format!(
                "there is a node {:?} already",
                node.name
            )));
        }
        check_node(node)?;
        self.nodes.push(node);
        self.depends_on.insert(node.name, Vec::new());
        let result = self.set_depends_on(node.name, node.depends_on);
        if result.is_err() {
            self.nodes.pop();
            self.depends_on.remove(node.name);
        }
        result
    }

    /// Makes `node` run after `depends_on` in place of the nodes it ran after: each must be in the graph,
    /// and none may depend on `node`.
    pub fn set_depends_on(&mut self, node: &str, depends_on: &[&str]) -> Result<(), Error> {
        let name = self.get_node(node)?.name;
        let mut names = Vec::with_capacity(depends_on.len());
        for other in depends_on {
            names.push(self.get_node(other)?.name);
        }
        let earlier = self.depends_on.insert(name, names);
        if let Err(error) = self.get_ancestors(name) {
            self.depends_on.insert(name, earlier.unwrap_or_default());
            return Err(error);
        }
        Ok(())
    }

    /// The nodes `node` runs after.
    pub fn get_depends_on(&self, node: &str) -> Result<&[&'static str], Error> {
        let name = self.get_node(node)?.name;
        Ok(&self.depends_on[name])
    }

    /// The node of the graph called `name`.
    pub fn get_node(&self, name: &str) -> Result<&'static Node, Error> {
        for &node in &self.nodes {
            if node.name == name {
                return Ok(node);
            }
        }
        let names: Vec<&str> = self.nodes.iter().map(|node| node.name).collect();
        Err(Error::invalid_input(format!(
            "there is no node {name:?}; the nodes are {names:?}"
        )))
    }

    /// The graph's nodes, this library's first.
    pub fn get_nodes(&self) -> &[&'static Node] {
        &self.nodes
    }

    /// `target` and the nodes it depends on, each after those it depends on.
    pub fn get_ancestors(&self, target: &str) -> Result<Vec<&'static Node>, Error> {
        let mut order = Vec::new();
        self.visit(self.get_node(target)?, &mut order, &mut Vec::new())?;
        Ok(order)
    }

    /// Adds to `order` the nodes `node` depends on and then `node`, unless it has it; `path` is the nodes
    /// being visited, to find a circle.
    fn visit(
        &self,
        node: &'static Node,
        order: &mut Vec<&'static Node>,
        path: &mut Vec<&'static str>,
    ) -> Result<(), Error> {
        if order.iter().any(|done| done.name == node.name) {
            return Ok(());
        }
        if path.contains(&node.name) {
            path.push(node.name);
            return Err(Error::invalid_input(format!(
                "the nodes depend on each other in a circle: {}",
                path.join(" -> ")
            )));
        }
        path.push(node.name);
        for name in &self.depends_on[node.name] {
            self.visit(self.get_node(name)?, order, path)?;
        }
        path.pop();
        order.push(node);
        Ok(())
    }
}

/// A node's name is a folder of a run's and an attribute of its dataset: letters, digits and `_`. Its outer
/// sweeps are among its sweeps, and each field an outer sweep sets is one of an outer sweep's and one the
/// device file reads.
pub(super) fn check_node(node: &Node) -> Result<(), Error> {
    check_names(node)?;
    if node.outer_sweeps > node.sweeps.len() {
        return Err(Error::invalid_input(format!(
            "{} has {} outer sweeps of {} sweeps",
            node.name,
            node.outer_sweeps,
            node.sweeps.len()
        )));
    }
    check_reads_from(node)?;
    check_kept_and_set_fields(node)
}

/// That the node's name, and each sweep's, is one a folder, a dataset and a program can take.
fn check_names(node: &Node) -> Result<(), Error> {
    let name = node.name;
    let is_plain = |character: char| character.is_ascii_alphanumeric() || character == '_';
    if name.is_empty() || !name.chars().all(is_plain) {
        return Err(Error::invalid_input(format!(
            "a node's name is letters, digits and _, not {name:?}"
        )));
    }
    // A sweep is an input of the program, beside the ones every program has.
    for sweep in node.sweeps {
        let is_taken =
            ["elements", "points", "measured", "q"].contains(sweep) || sweep.ends_with("_points");
        if sweep.is_empty() || !sweep.chars().all(is_plain) || is_taken {
            return Err(Error::invalid_input(format!(
                "{name} sweeps {sweep:?}: a sweep's name is letters, digits and _, and none of \
                 elements, points, measured, q or a name ending in _points"
            )));
        }
    }
    Ok(())
}

/// That each field the node reads from another is one the device file reads, given once, from one it needs.
fn check_reads_from(node: &Node) -> Result<(), Error> {
    let name = node.name;
    for (index, (field, from)) in node.reads_from.iter().enumerate() {
        let earlier = &node.reads_from[..index];
        if earlier.iter().any(|(other, _)| other == field)
            || node.reads_from.iter().any(|(other, _)| other == from)
        {
            return Err(Error::invalid_input(format!(
                "{name} reads {field} from {from}: give each field once, from a field that no entry of \
                 reads_from sets"
            )));
        }
        if !FIELDS.contains(field) || !node.needs.contains(from) {
            return Err(Error::invalid_input(format!(
                "{name} reads {field} from {from}: give a field the device file reads ({}), and one the \
                 node needs",
                FIELDS.join(", ")
            )));
        }
    }
    Ok(())
}

/// That the node needs each field it keeps, and each outer field is set by an outer sweep of its.
fn check_kept_and_set_fields(node: &Node) -> Result<(), Error> {
    let name = node.name;
    for field in node.keeps_fields {
        if !node.needs.contains(field) {
            return Err(Error::invalid_input(format!(
                "{name} keeps {field} in its dataset: give a value the node needs"
            )));
        }
    }
    for (sweep, field) in node.outer_fields {
        if !node.sweeps[..node.outer_sweeps].contains(sweep) || !FIELDS.contains(field) {
            return Err(Error::invalid_input(format!(
                "{name} sets {field} by {sweep}: give an outer sweep of its, and a field the device file \
                 reads ({})",
                FIELDS.join(", ")
            )));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    //! The nodes of this library against the checks a caller's node passes.

    use super::*;

    #[test]
    fn every_node_of_this_library_is_well_formed() {
        for node in NODES {
            check_node(node).unwrap();
        }
    }
}
