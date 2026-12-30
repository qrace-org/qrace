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

//! Least squares as lmfit's `leastsq` does it: Levenberg-Marquardt (MINPACK's) over each varying parameter,
//! with bounds kept by lmfit's change of variables, and each parameter's error from the covariance scaled by
//! the reduced chi-square.
//!
//! Unlike lmfit, the covariance is of the parameters themselves, not of the change of variables: that has no
//! slope on a bound, so a parameter the data hardly know, which the fit leaves on its bound, would have a
//! column of rounding there, and leave every error unknown.
//!
//! Unlike lmfit, a fit that converges is started again from where it stopped, until its chi-square stops
//! falling: in a flat valley, such as a resonator's with the amplitude's slope free, MINPACK stops short of
//! the minimum.

use std::collections::{BTreeMap, BTreeSet};

use levenberg_marquardt::{LeastSquaresProblem, LevenbergMarquardt};
use nalgebra::{DMatrix, DVector, Dyn, Owned};
use serde::{Deserialize, Serialize};

use crate::fit::{Error, ErrorKind};

/// lmfit's `xtol`, `ftol` and `gtol` for `leastsq`.
const TOLERANCE: f64 = 1e-7;
/// lmfit's `leastsq` evaluates the residuals at most 2000 times for each varying parameter, and once more.
const EVALUATIONS_PER_PARAMETER: usize = 2000;
/// A bound on the restarts, which on the recorded resonators take at most a few. Together they evaluate the
/// residuals no more often than one fit may.
const MAX_RESTARTS: usize = 20;
/// How far inside a bound a start on it is moved, as a part of the range, or of the bound where the other
/// is infinite: the change of variables has no slope on a bound, and a fit that starts there stays.
const BOUND_MARGIN: f64 = 1e-3;

/// A parameter of a model: its first guess, its bounds, and whether the fit varies it.
#[derive(Debug, Clone, PartialEq)]
pub struct Parameter {
    pub name: String,
    pub value: f64,
    pub min: f64,
    pub max: f64,
    pub vary: bool,
}

impl Parameter {
    /// A parameter the fit varies, with no bounds.
    pub fn new(name: &str, value: f64) -> Self {
        Self::bounded(name, value, f64::NEG_INFINITY, f64::INFINITY)
    }

    /// A parameter the fit varies, between `min` and `max`; either may be infinite.
    pub fn bounded(name: &str, value: f64, min: f64, max: f64) -> Self {
        let name = name.to_string();
        let vary = true;
        Self {
            name,
            value,
            min,
            max,
            vary,
        }
    }
}

/// A fitted value and its standard error, which is `None` where it could not be worked out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Fit {
    pub value: f64,
    pub error: Option<f64>,
}

/// What a fit found.
#[derive(Debug, Clone, PartialEq)]
pub struct Fitted {
    /// Each parameter's fit, a fixed one with no error.
    pub parameters: BTreeMap<String, Fit>,
    /// Each varying parameter's error before the reduced chi-square scales it, for residuals in units of their own
    /// noise: known even where they are all 0. Empty where the covariance is singular.
    pub unscaled_errors: BTreeMap<String, f64>,
    /// The sum of the squared residuals.
    pub chi_square: f64,
    /// `chi_square` over the number of residuals less the number of varying parameters.
    pub reduced_chi_square: f64,
    /// How many times the residuals were evaluated, not counting those of a finite difference.
    pub evaluations: usize,
}

/// The parameters that minimise the sum of the squares of `residuals`, which is given every parameter's
/// value in the order of `parameters`.
// `impl Fn`: `residuals` is any function or closure from the values to the residuals.
pub fn fit(
    parameters: &[Parameter],
    residuals: impl Fn(&[f64]) -> Vec<f64>,
) -> Result<Fitted, Error> {
    check_parameters(parameters)?;
    let start = Problem::new(parameters, &residuals);
    check_start(&start)?;
    let (problem, evaluations) = minimise(start)?;
    get_fitted(&problem, evaluations)
}

/// Checks that each parameter is named once and starts between bounds in order.
fn check_parameters(parameters: &[Parameter]) -> Result<(), Error> {
    let mut names = BTreeSet::new();
    for parameter in parameters {
        let Parameter {
            name,
            value,
            min,
            max,
            ..
        } = parameter;
        if !names.insert(name) {
            return Err(Error::invalid_input(format!(
                "two parameters are named {name}"
            )));
        }
        if !value.is_finite() || min.is_nan() || max.is_nan() || min > max {
            return Err(Error::invalid_input(format!(
                "parameter {name} starts at {value} between {min} and {max}"
            )));
        }
    }
    Ok(())
}

/// The fit seen from inside: the varying parameters as lmfit's change of variables gives them, unbounded.
struct Problem<F> {
    parameters: Vec<Parameter>,
    residuals: F,
    /// The indices of the varying parameters.
    varying: Vec<usize>,
    internal: DVector<f64>,
}

/// What the `levenberg_marquardt` crate asks of a problem. `Dyn` says that the numbers of residuals and of
/// parameters are known only when it runs, and `Owned` that the vectors are the problem's own.
impl<F: Fn(&[f64]) -> Vec<f64>> LeastSquaresProblem<f64, Dyn, Dyn> for Problem<F> {
    type ResidualStorage = Owned<f64, Dyn>;
    type JacobianStorage = Owned<f64, Dyn, Dyn>;
    type ParameterStorage = Owned<f64, Dyn>;

    /// Moves the problem to `internal`.
    fn set_params(&mut self, internal: &DVector<f64>) {
        self.internal.copy_from(internal);
    }

    /// Where the problem stands.
    fn params(&self) -> DVector<f64> {
        self.internal.clone()
    }

    /// The residuals, or `None`, which stops the minimizer, where one is not finite.
    fn residuals(&self) -> Option<DVector<f64>> {
        let residuals = self.get_residuals();
        if residuals.iter().all(|residual| residual.is_finite()) {
            Some(residuals)
        } else {
            None
        }
    }

    /// The Jacobian, or `None`, which stops the minimizer, where a slope is not finite.
    fn jacobian(&self) -> Option<DMatrix<f64>> {
        let jacobian = self.get_jacobian();
        if jacobian.iter().all(|slope| slope.is_finite()) {
            Some(jacobian)
        } else {
            None
        }
    }
}

/// Checks that there are more residuals than varying parameters, each finite.
fn check_start<F: Fn(&[f64]) -> Vec<f64>>(start: &Problem<F>) -> Result<(), Error> {
    let first = start.get_residuals();
    let varying = start.internal.len();
    if first.len() <= varying {
        return Err(Error::invalid_input(format!(
            "{} residuals cannot fit {varying} parameters",
            first.len()
        )));
    }
    if !first.iter().all(|residual| residual.is_finite()) {
        return Err(Error::invalid_input(
            "the residuals are not finite at the start: start the parameters elsewhere",
        ));
    }
    Ok(())
}

/// Minimises from the start, then again from where it stopped while the chi-square falls: the problem where it
/// ended, and how many times the residuals were evaluated.
// `F` is the type of the residuals' closure: each closure has a type of its own, so the functions that take
// one are generic over it.
fn minimise<F: Fn(&[f64]) -> Vec<f64>>(start: Problem<F>) -> Result<(Problem<F>, usize), Error> {
    let budget = EVALUATIONS_PER_PARAMETER * (start.internal.len() + 1);
    let minimizer = LevenbergMarquardt::new()
        .with_xtol(TOLERANCE)
        .with_ftol(TOLERANCE)
        .with_gtol(TOLERANCE)
        .with_patience(EVALUATIONS_PER_PARAMETER);
    // The minimizer takes the problem and hands it back, moved to where it stopped.
    let (mut problem, mut report) = minimizer.minimize(start);
    let mut evaluations = report.number_of_evaluations;
    for _ in 0..MAX_RESTARTS {
        if !report.termination.was_successful() || evaluations >= budget {
            break;
        }
        let objective = report.objective_function;
        (problem, report) = minimizer.minimize(problem);
        evaluations += report.number_of_evaluations;
        if report.objective_function >= objective * (1.0 - TOLERANCE) {
            break;
        }
    }
    if !report.termination.was_successful() {
        return Err(Error::new(
            ErrorKind::NotConverged,
            format!("the fit did not converge: {:?}", report.termination),
        ));
    }
    Ok((problem, evaluations))
}

impl<F: Fn(&[f64]) -> Vec<f64>> Problem<F> {
    /// The problem at its first guess.
    fn new(parameters: &[Parameter], residuals: F) -> Self {
        let varying: Vec<usize> = (0..parameters.len())
            .filter(|&index| is_varying(&parameters[index]))
            .collect();
        let internal = varying
            .iter()
            .map(|&index| to_internal(&parameters[index], get_start(&parameters[index])))
            .collect::<Vec<_>>();
        Self {
            parameters: parameters.to_vec(),
            residuals,
            varying,
            internal: DVector::from_vec(internal),
        }
    }

    /// Every parameter's value at `internal`, a fixed one's kept within its bounds.
    fn get_values(&self, internal: &DVector<f64>) -> Vec<f64> {
        let mut values: Vec<f64> = (self.parameters.iter())
            .map(|parameter| parameter.value.clamp(parameter.min, parameter.max))
            .collect();
        for (position, &index) in self.varying.iter().enumerate() {
            values[index] = from_internal(&self.parameters[index], internal[position]);
        }
        values
    }

    /// The residuals at `internal`.
    fn get_residuals_at(&self, internal: &DVector<f64>) -> DVector<f64> {
        DVector::from_vec((self.residuals)(&self.get_values(internal)))
    }

    /// The residuals where the problem stands.
    fn get_residuals(&self) -> DVector<f64> {
        self.get_residuals_at(&self.internal)
    }

    /// The Jacobian by forward differences, as MINPACK's `lmdif`: each step relative to the internal value.
    fn get_jacobian(&self) -> DMatrix<f64> {
        let residuals = self.get_residuals();
        let mut jacobian = DMatrix::zeros(residuals.len(), self.internal.len());
        for column in 0..self.internal.len() {
            let mut internal = self.internal.clone();
            let delta = get_step(internal[column].abs());
            internal[column] += delta;
            let shifted = self.get_residuals_at(&internal);
            jacobian.set_column(column, &((shifted - &residuals) / delta));
        }
        jacobian
    }

    /// The Jacobian in the varying parameters themselves, for the errors, by forward differences. Each step
    /// is relative to the value, or to half the range of a parameter bounded both ways where that is
    /// larger: a value near 0, such as a slope, then still moves the residuals by more than the rounding.
    /// A step that would cross the upper bound is taken back from it instead.
    fn get_external_jacobian(&self) -> DMatrix<f64> {
        let values = self.get_values(&self.internal);
        let residuals = DVector::from_vec((self.residuals)(&values));
        let mut jacobian = DMatrix::zeros(residuals.len(), self.varying.len());
        for (column, &index) in self.varying.iter().enumerate() {
            let Parameter { min, max, .. } = self.parameters[index];
            let half_range = if min.is_finite() && max.is_finite() {
                (max - min) / 2.0
            } else {
                0.0
            };
            let mut delta = get_step(values[index].abs().max(half_range));
            if values[index] + delta > max {
                delta = -delta;
            }
            let mut shifted = values.clone();
            shifted[index] += delta;
            let shifted = DVector::from_vec((self.residuals)(&shifted));
            jacobian.set_column(column, &((shifted - &residuals) / delta));
        }
        jacobian
    }
}

/// Whether the fit moves the parameter: it is set to, and its bounds leave room.
fn is_varying(parameter: &Parameter) -> bool {
    parameter.vary && parameter.min < parameter.max
}

/// The start: the first guess within the bounds, and off them.
fn get_start(parameter: &Parameter) -> f64 {
    let Parameter { min, max, .. } = *parameter;
    let value = parameter.value.clamp(min, max);
    let margin = match (min.is_finite(), max.is_finite()) {
        (true, true) => BOUND_MARGIN * (max - min),
        (true, false) => BOUND_MARGIN * min.abs().max(1.0),
        (false, true) => BOUND_MARGIN * max.abs().max(1.0),
        (false, false) => 0.0,
    };
    if value == min {
        value + margin
    } else if value == max {
        value - margin
    } else {
        value
    }
}

/// lmfit's change of variables (MINUIT's): a bounded parameter is a sine of an unbounded one, a parameter
/// bounded on one side a hyperbola.
fn to_internal(parameter: &Parameter, value: f64) -> f64 {
    let Parameter { min, max, .. } = *parameter;
    match (min.is_finite(), max.is_finite()) {
        (true, true) => (2.0 * (value - min) / (max - min) - 1.0).asin(),
        (true, false) => ((value - min + 1.0).powi(2) - 1.0).sqrt(),
        (false, true) => ((max - value + 1.0).powi(2) - 1.0).sqrt(),
        (false, false) => value,
    }
}

/// The inverse of [`to_internal`].
fn from_internal(parameter: &Parameter, internal: f64) -> f64 {
    let Parameter { min, max, .. } = *parameter;
    match (min.is_finite(), max.is_finite()) {
        (true, true) => min + (internal.sin() + 1.0) * (max - min) / 2.0,
        (true, false) => min - 1.0 + (internal * internal + 1.0).sqrt(),
        (false, true) => max + 1.0 - (internal * internal + 1.0).sqrt(),
        (false, false) => internal,
    }
}

/// A forward difference's step for a value of `scale`, as MINPACK's: the square root of the machine's
/// precision, relative to it, or absolute at 0.
fn get_step(scale: f64) -> f64 {
    let step = f64::EPSILON.sqrt();
    match step * scale {
        0.0 => step,
        delta => delta,
    }
}

/// What the fit found where the problem ended.
fn get_fitted<F: Fn(&[f64]) -> Vec<f64>>(
    problem: &Problem<F>,
    evaluations: usize,
) -> Result<Fitted, Error> {
    let values = problem.get_values(&problem.internal);
    let residuals = problem.get_residuals();
    if values
        .iter()
        .chain(residuals.iter())
        .any(|value| !value.is_finite())
    {
        return Err(Error::new(
            ErrorKind::NotConverged,
            "the fit found values that are not finite",
        ));
    }
    let chi_square = residuals.norm_squared();
    let degrees_of_freedom = residuals.len().saturating_sub(problem.varying.len()).max(1);
    let reduced_chi_square = chi_square / degrees_of_freedom as f64;
    let variances = get_variances(problem);
    let errors =
        (variances.as_ref()).and_then(|variances| get_errors(variances, reduced_chi_square));
    let unscaled = variances.and_then(|variances| get_errors(&variances, 1.0));
    let parameters = get_parameter_fits(problem, &values, errors);
    Ok(Fitted {
        parameters,
        unscaled_errors: name_errors(problem, unscaled),
        chi_square,
        reduced_chi_square,
        evaluations,
    })
}

/// Each parameter's value and, for a varying one, its error.
fn get_parameter_fits<F>(
    problem: &Problem<F>,
    values: &[f64],
    errors: Option<Vec<f64>>,
) -> BTreeMap<String, Fit> {
    let mut fits = BTreeMap::new();
    for (index, parameter) in problem.parameters.iter().enumerate() {
        let mut error = None;
        let position = (problem.varying.iter()).position(|&varying| varying == index);
        if let (Some(position), Some(errors)) = (position, &errors) {
            error = Some(errors[position]);
        }
        let value = values[index];
        fits.insert(parameter.name.clone(), Fit { value, error });
    }
    fits
}

/// Each varying parameter's error by its name, none where they are not known.
fn name_errors<F>(problem: &Problem<F>, errors: Option<Vec<f64>>) -> BTreeMap<String, f64> {
    let mut named = BTreeMap::new();
    for (position, error) in errors.unwrap_or_default().into_iter().enumerate() {
        let parameter = &problem.parameters[problem.varying[position]];
        named.insert(parameter.name.clone(), error);
    }
    named
}

/// Each varying parameter's variance for residuals that scatter by 1, or `None` where the covariance is singular.
fn get_variances<F: Fn(&[f64]) -> Vec<f64>>(problem: &Problem<F>) -> Option<Vec<f64>> {
    let covariance = invert_normal_matrix(problem.get_external_jacobian())?;
    Some(covariance.diagonal().iter().copied().collect())
}

/// Each varying parameter's standard error, or `None` where one is not finite.
fn get_errors(variances: &[f64], reduced_chi_square: f64) -> Option<Vec<f64>> {
    let errors: Vec<f64> = (variances.iter())
        .map(|variance| (variance * reduced_chi_square).sqrt())
        .collect();
    if errors.iter().all(|error| error.is_finite()) {
        Some(errors)
    } else {
        None
    }
}

/// The inverse of `JᵀJ` for the Jacobian `J`, or `None` where it has none.
fn invert_normal_matrix(mut jacobian: DMatrix<f64>) -> Option<DMatrix<f64>> {
    // Each column scaled to unit length, and the inverse scaled back: the same covariance, but one that
    // parameters of very different scales, such as a phase's slope and offset over a frequency in GHz, do
    // not leave to the rounding.
    let norms: Vec<f64> = (jacobian.column_iter())
        .map(|column| column.norm())
        .collect();
    if norms.iter().any(|norm| !norm.is_normal()) {
        return None;
    }
    for (mut column, norm) in jacobian.column_iter_mut().zip(&norms) {
        column /= *norm;
    }
    let mut inverse = (jacobian.transpose() * &jacobian).try_inverse()?;
    for row in 0..norms.len() {
        for column in 0..norms.len() {
            inverse[(row, column)] /= norms[row] * norms[column];
        }
    }
    Some(inverse)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A Lorentzian dip at 6.5 GHz, its centre bounded by the sweep and started 30 Hz from the middle of it,
    /// where its internal value is near 0: its error is known, as from any other start.
    #[test]
    fn a_frequency_in_the_middle_of_its_bounds_has_an_error() {
        let centre = 6.5e9 + 40.0;
        let frequencies: Vec<f64> = (0..41).map(|i| 6.498e9 + 1e5 * f64::from(i)).collect();
        let get_dip = |frequency: f64, values: &[f64]| {
            1.0 - values[1] / (1.0 + ((frequency - values[0]) / 1.6e5).powi(2))
        };
        let measured: Vec<f64> = (frequencies.iter().enumerate())
            .map(|(i, frequency)| {
                get_dip(*frequency, &[centre, 0.9]) + 1e-3 * (f64::from(i as u32) * 2.4).sin()
            })
            .collect();
        let parameters = [
            Parameter::bounded("centre", 6.5e9 + 30.0, 6.498e9, 6.502e9),
            Parameter::bounded("depth", 0.5, 0.0, 1.0),
        ];
        let fitted = fit(&parameters, |values| {
            (frequencies.iter().zip(&measured))
                .map(|(frequency, measured)| get_dip(*frequency, values) - measured)
                .collect()
        })
        .unwrap();
        let centre_fit = fitted.parameters["centre"];
        let error = centre_fit.error.expect("an error");
        assert!(error > 0.0 && error < 1e3, "{centre_fit:?}");
        assert!(
            (centre_fit.value - centre).abs() < 5.0 * error + 100.0,
            "{centre_fit:?}"
        );
    }

    /// A line and a curvature the data hardly know, which the fit leaves on its bound, where the change of
    /// variables has no slope: every error is still known, the curvature's larger than its range.
    #[test]
    fn a_parameter_on_its_bound_leaves_the_errors_known() {
        let xs: Vec<f64> = (0..21).map(|i| f64::from(i) / 20.0).collect();
        let measured: Vec<f64> = (xs.iter().enumerate())
            .map(|(i, x)| 0.3 + 2.0 * x + 1e-3 * (f64::from(i as u32) * 2.4).sin())
            .collect();
        let residuals = |values: &[f64]| -> Vec<f64> {
            (xs.iter().zip(&measured))
                .map(|(x, measured)| {
                    values[0] + values[1] * x + 1e-4 * values[2] * x * x - measured
                })
                .collect()
        };
        let parameters = [
            Parameter::new("offset", 0.3),
            Parameter::new("slope", 2.0),
            Parameter::bounded("curvature", 0.0, -1.0, 1.0),
        ];
        let mut problem = Problem::new(&parameters, &residuals);
        problem.internal[2] = std::f64::consts::FRAC_PI_2;
        assert_eq!(problem.get_values(&problem.internal)[2], 1.0);

        let variances = get_variances(&problem).expect("variances");
        let errors = get_errors(&variances, 1e-6).expect("errors");

        assert!(errors[0] > 0.0 && errors[0] < 1e-2, "{errors:?}");
        assert!(errors[1] > 0.0 && errors[1] < 1e-1, "{errors:?}");
        assert!(errors[2] > 2.0, "{errors:?}");
    }

    #[test]
    fn a_bounded_value_survives_the_change_of_variables() {
        for (min, max) in [(-2.0, 3.0), (-2.0, f64::INFINITY), (f64::NEG_INFINITY, 3.0)] {
            for value in [-2.0, -1.5, 0.0, 2.5, 3.0] {
                let parameter = Parameter::bounded("p", value, min, max);
                let value = value.clamp(min, max);
                let back = from_internal(&parameter, to_internal(&parameter, value));
                assert!((back - value).abs() < 1e-12, "{min} {max} {value} {back}");
            }
        }
    }

    #[test]
    fn a_start_on_a_bound_is_moved_inside_it() {
        assert_eq!(get_start(&Parameter::bounded("p", 5.0, 1.0, 5.0)), 4.996);
        assert_eq!(get_start(&Parameter::bounded("p", 9.0, 1.0, 5.0)), 4.996);
        assert_eq!(
            get_start(&Parameter::bounded("p", -4.0, 0.0, f64::INFINITY)),
            1e-3
        );
        assert_eq!(get_start(&Parameter::new("p", 3.0)), 3.0);
    }
}
