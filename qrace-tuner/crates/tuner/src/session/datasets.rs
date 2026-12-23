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

//! A node's dataset, of what was measured of each element.

use std::collections::BTreeMap;

use num_complex::Complex64;
use serde_json::{Value, json};

use crate::fit::{Axis, Dataset, Values, Variable};
use crate::nodes::Node;
use crate::state::{Record, get_value};

/// The axis of a node's shots, before the element's name.
const SHOTS: &str = "shots";
/// The prefix of an element's variable in a dataset, as tergite-tuner names it: `yq06`.
const VARIABLE_PREFIX: &str = "y";
/// The axis of a coupler node's currents, before the element's name, as tergite-tuner names it.
const CURRENTS: &str = "dc_currents";

/// A coupler node's dataset: an axis of the currents, then each sweep's.
pub(super) fn get_coupler_dataset(node: &Node, parts: Vec<DatasetElement>) -> Dataset {
    let names = [&[CURRENTS][..], node.sweeps].concat();
    get_dataset(node, &names, parts)
}

/// One element of a dataset: its name in it, its variable's attributes, and what was measured.
pub(super) struct DatasetElement {
    pub(super) key: String,
    pub(super) attributes: BTreeMap<String, Value>,
    pub(super) record: Record,
    pub(super) points: Vec<Vec<f64>>,
    pub(super) values: Vec<Complex64>,
}

/// What was measured at each point, averaged over the repetitions: an axis of each sweep in `names` and a
/// variable for each element.
pub(super) fn get_dataset(node: &Node, names: &[&str], elements: Vec<DatasetElement>) -> Dataset {
    let mut dataset = Dataset::default();
    dataset.attributes.insert("name".into(), json!(node.name));
    let keys: Vec<&String> = elements.iter().map(|element| &element.key).collect();
    dataset.attributes.insert("elements".into(), json!(keys));
    for element in elements {
        let DatasetElement {
            key,
            attributes,
            record,
            points,
            values,
        } = element;
        let mut kept = attributes.clone();
        for field in node.keeps_fields {
            if let Some(value) = get_value(&record, field) {
                kept.insert(field.to_string(), value.clone());
            }
        }
        let mut axes = Vec::new();
        for (name, points) in names.iter().zip(&points) {
            let axis = format!("{name}{key}");
            let values_axis = Axis {
                values: points.clone(),
                attributes: attributes.clone(),
            };
            dataset.axes.insert(axis.clone(), values_axis);
            axes.push(axis);
        }
        if node.keeps_shots {
            let count = values.len() / points.iter().map(Vec::len).product::<usize>().max(1);
            let axis = format!("{SHOTS}{key}");
            let shots = Axis {
                values: (0..count).map(|shot| shot as f64).collect(),
                attributes: attributes.clone(),
            };
            dataset.axes.insert(axis.clone(), shots);
            axes.push(axis);
        }
        let variable = Variable {
            axes,
            values: Values::Complex(values),
            attributes: kept,
        };
        dataset
            .variables
            .insert(format!("{VARIABLE_PREFIX}{key}"), variable);
    }
    dataset
}
