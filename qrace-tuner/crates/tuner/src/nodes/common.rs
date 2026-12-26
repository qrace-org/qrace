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
//! What the nodes share: reading their settings, making their sweeps, and reading their data.

use num_complex::Complex64;
use serde_json::Value;

use crate::Error;
use crate::fit::{Attributes, Dataset, Fit, Values, Variable, dataset};
use crate::session::COUPLER_STATE;
use crate::state::{Record, get_number, get_value};

/// The prefix of an element's variable in a dataset, as tergite-tuner names it: `yq06`.
pub const VARIABLE_PREFIX: &str = "y";

/// A number of the record, or `default` if it has none.
pub fn get_number_or(
    record: &Record,
    element: &str,
    path: &str,
    default: f64,
) -> Result<f64, Error> {
    match get_value(record, path) {
        Some(_) => get_number(record, element, path),
        None => Ok(default),
    }
}

/// A whole number of points from `least` to `super::MAX_POINTS`, or `default`.
pub fn get_points(
    record: &Record,
    element: &str,
    path: &str,
    least: f64,
    default: f64,
) -> Result<usize, Error> {
    let points = get_number_or(record, element, path, default)?;
    if !(least..=super::MAX_POINTS).contains(&points) || points.fract() != 0.0 {
        return Err(Error::invalid_input(format!(
            "{element} {path} is {points}: give a whole number from {least} to {}",
            super::MAX_POINTS
        )));
    }
    Ok(points as usize)
}

/// The record's list of numbers at `path`, which is one chip's, so the node configuration gives it.
pub fn get_numbers(record: &Record, element: &str, path: &str) -> Result<Vec<f64>, Error> {
    if get_value(record, path).is_none() {
        return Err(Error::invalid_input(format!(
            "{element} has no {path}: give it in the node configuration"
        )));
    }
    get_numbers_or(record, element, path, &[])
}

/// A list of numbers of the record, or `default`.
pub fn get_numbers_or(
    record: &Record,
    element: &str,
    path: &str,
    default: &[f64],
) -> Result<Vec<f64>, Error> {
    let Some(value) = get_value(record, path) else {
        return Ok(default.to_vec());
    };
    let list = || {
        Error::invalid_input(format!(
            "{element} {path} is {value}, not a list of numbers"
        ))
    };
    let Value::Array(values) = value else {
        return Err(list());
    };
    let numbers: Option<Vec<f64>> = values.iter().map(Value::as_f64).collect();
    let Some(numbers) = numbers else {
        return Err(list());
    };
    if numbers.is_empty() || numbers.len() as f64 > super::MAX_POINTS {
        return Err(Error::invalid_input(format!(
            "{element} {path} has {} values: give from 1 to {}",
            numbers.len(),
            super::MAX_POINTS
        )));
    }
    Ok(numbers)
}

/// `count` points from `first` to `last`.
pub fn get_linspace(first: f64, last: f64, count: usize) -> Vec<f64> {
    if count == 1 {
        return vec![first];
    }
    let step = (last - first) / (count - 1) as f64;
    get_steps(first, step, count)
}

/// `count` points over `span`, its middle at `centre`.
pub fn get_linspace_around(centre: f64, span: f64, count: usize) -> Vec<f64> {
    get_linspace(centre - span / 2.0, centre + span / 2.0, count)
}

/// `count` points from `first`, `step` apart.
pub fn get_steps(first: f64, step: f64, count: usize) -> Vec<f64> {
    (0..count)
        .map(|index| first + step * index as f64)
        .collect()
}

/// Whether each value is above the one before.
pub fn is_rising(values: &[f64]) -> bool {
    values.windows(2).all(|pair| pair[1] > pair[0])
}

/// That a sweep over `span` around `centre`, in Hz, keeps every frequency above 0.
pub fn check_span(element: &str, span: f64, centre: f64) -> Result<(), Error> {
    if span <= 0.0 || span / 2.0 >= centre {
        return Err(Error::invalid_input(format!(
            "{element} sweeps {span} Hz around {centre} Hz: give a span above 0 that keeps every frequency above 0"
        )));
    }
    Ok(())
}

/// `amplitude_points` amplitudes from `amplitude_lowest` to `amplitude_highest` times the readout's,
/// `measure:pulse_amp`; each of the three settings has the default given here.
pub fn get_readout_amplitudes(
    qubit: &str,
    record: &Record,
    default_lowest: f64,
    default_highest: f64,
    default_points: f64,
) -> Result<Vec<f64>, Error> {
    let readout = get_number(record, qubit, "measure:pulse_amp")?;
    let lowest = get_number_or(record, qubit, "amplitude_lowest", default_lowest)?;
    let highest = get_number_or(record, qubit, "amplitude_highest", default_highest)?;
    let points = get_points(record, qubit, "amplitude_points", 1.0, default_points)?;
    if lowest.is_nan() || lowest <= 0.0 || highest < lowest || readout * highest > 1.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} sweeps from {lowest} to {highest} times measure:pulse_amp, {readout}: give a lowest \
             above 0, a highest not below it, and amplitudes within full scale"
        )));
    }
    Ok(get_linspace(readout * lowest, readout * highest, points))
}

/// `points` currents over `span` around a coupler's `centre`, in A, whose `span` must be above 0.
pub fn get_current_window(
    coupler: &str,
    centre: f64,
    span: f64,
    points: usize,
) -> Result<Vec<f64>, Error> {
    if span.is_nan() || span <= 0.0 {
        return Err(Error::invalid_input(format!(
            "{coupler} current_span is {span}: give one above 0 for {points} currents"
        )));
    }
    Ok(get_linspace_around(centre, span, points))
}

/// The element's complex variable, and the values of each of its axes.
// `'a`: both are slices of the dataset's own values, not copies, so they cannot outlive the dataset.
pub fn get_variable<'a>(
    dataset: &'a Dataset,
    element: &str,
) -> Result<(&'a [Complex64], Vec<&'a [f64]>), Error> {
    let name = format!("{VARIABLE_PREFIX}{element}");
    let (variable, values) = get_complex_variable(dataset, element)?;
    let mut axes = Vec::new();
    for axis in &variable.axes {
        let Some(found) = dataset.axes.get(axis) else {
            return Err(Error::invalid_input(format!(
                "{axis} is not an axis of the dataset"
            )));
        };
        axes.push(found.values.as_slice());
    }
    dataset::check(dataset)?;
    if axes.iter().any(|axis| axis.is_empty()) {
        return Err(Error::invalid_input(format!(
            "{name} is over an axis with no points"
        )));
    }
    Ok((values, axes))
}

/// The element's variable in the dataset, and its complex values.
// `'a`: what is returned borrows from `dataset`, and not from `element`.
pub fn get_complex_variable<'a>(
    dataset: &'a Dataset,
    element: &str,
) -> Result<(&'a Variable, &'a [Complex64]), Error> {
    let name = format!("{VARIABLE_PREFIX}{element}");
    let Some(variable) = dataset.variables.get(&name) else {
        return Err(Error::invalid_input(format!(
            "the dataset has no variable {name} for {element}"
        )));
    };
    let Values::Complex(values) = &variable.values else {
        return Err(Error::invalid_input(format!("{name} is not complex S21")));
    };
    Ok((variable, values))
}

/// That every shot, or value, of the element is finite; `kind` is which of the two the error says.
pub fn check_finite(values: &[Complex64], element: &str, kind: &str) -> Result<(), Error> {
    if !values.iter().all(|value| value.is_finite()) {
        return Err(Error::analysis_failed(format!(
            "y{element} has a {kind} that is not finite"
        )));
    }
    Ok(())
}

/// The attributes of the element's variable, which the dataset must have.
// `'a`: the attributes are the dataset's own, borrowed, not a copy.
pub fn get_attributes<'a>(dataset: &'a Dataset, element: &str) -> &'a Attributes {
    &dataset.variables[&format!("{VARIABLE_PREFIX}{element}")].attributes
}

/// A number the attributes keep, if they keep one under `field`.
pub fn get_attribute_number(attributes: &Attributes, field: &str) -> Option<f64> {
    attributes.get(field)?.as_f64()
}

/// A field of the coupler's record, which the dataset keeps in each of its qubits' attributes.
// `'a`: the value returned is the attributes' own, borrowed, not a copy.
pub fn get_coupler_attribute<'a>(attributes: &'a Attributes, field: &str) -> Option<&'a Value> {
    attributes.get(COUPLER_STATE)?.get(field)
}

/// A number of the coupler's record that the attributes keep.
pub fn get_coupler_attribute_number(attributes: &Attributes, field: &str) -> Option<f64> {
    get_coupler_attribute(attributes, field)?.as_f64()
}

/// Each point's distance along the line the points spread most along, from the first point: what a qubit's
/// state moves a readout along. Its sign is such that the points' mean is at or above 0. A fit's offset then
/// starts away from 0, where a step of a part of it is too small to tell a slope by.
pub fn get_projection(values: &[Complex64]) -> Vec<f64> {
    let count = values.len().max(1) as f64;
    let mean = values.iter().sum::<Complex64>() / count;
    let [mut xx, mut yy, mut xy] = [0.0; 3];
    for value in values {
        let d = value - mean;
        xx += d.re * d.re;
        yy += d.im * d.im;
        xy += d.re * d.im;
    }
    let angle = 0.5 * (2.0 * xy).atan2(xx - yy);
    let direction = Complex64::from_polar(1.0, -angle);
    let first = values.first().copied().unwrap_or_default();
    let mut projection: Vec<f64> = values
        .iter()
        .map(|value| ((value - first) * direction).re)
        .collect();
    if projection.iter().sum::<f64>() < 0.0 {
        projection.iter_mut().for_each(|value| *value = -*value);
    }
    projection
}

/// The median of `values`, of which there is at least one: of an even count, the mean of the middle two.
pub fn get_median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let middle = sorted.len() / 2;
    if sorted.len() % 2 == 1 {
        sorted[middle]
    } else {
        (sorted[middle - 1] + sorted[middle]) / 2.0
    }
}

/// The top, or the bottom, of the parabola through three points.
pub fn get_vertex(x: &[f64], y: &[f64]) -> f64 {
    let denominator = y[0] - 2.0 * y[1] + y[2];
    if denominator == 0.0 {
        return x[1];
    }
    x[1] + (x[2] - x[0]) / 4.0 * (y[0] - y[2]) / denominator
}

/// The first place of the highest value; none if there are no values.
pub fn find_first_highest(values: &[f64]) -> Option<usize> {
    let mut best: Option<usize> = None;
    for (index, value) in values.iter().enumerate() {
        if best.is_none_or(|best| *value > values[best]) {
            best = Some(index);
        }
    }
    best
}

/// The shape of a SQUID's frequency at `angle`, half the phase of its flux, and `asymmetry`: 1 at its top.
pub fn get_squid_shape(angle: f64, asymmetry: f64) -> f64 {
    let (sin, cos) = angle.sin_cos();
    (cos * cos + asymmetry * asymmetry * sin * sin)
        .sqrt()
        .sqrt()
}

/// A fit of a value with no error to give.
pub fn get_fit_without_error(value: f64) -> Fit {
    Fit { value, error: None }
}

/// The state of each shot, `shots` of each of the `states` from 0 in turn.
pub fn get_labels(states: u8, shots: usize) -> Vec<u8> {
    let mut labels = Vec::with_capacity(usize::from(states) * shots);
    for state in 0..states {
        labels.extend(std::iter::repeat_n(state, shots));
    }
    labels
}

/// A fitting error as a failed analysis, whatever its kind.
pub fn get_analysis_error(error: crate::fit::Error) -> Error {
    Error::analysis_failed(error.message)
}
