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

//! Linear discriminant analysis of two states' single shots in the IQ plane, as scikit-learn's
//! `LinearDiscriminantAnalysis`: one covariance shared by both states, and priors their shares of the shots.

use num_complex::Complex64;

use crate::Error;

/// A line in the IQ plane between two states: a shot at `(I, Q)` is read as state 1 where
/// `coefficients[0] * I + coefficients[1] * Q + intercept` is above 0, and as state 0 elsewhere.
/// scikit-learn's `coef_[0]` and `intercept_[0]`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Discriminant {
    pub coefficients: [f64; 2],
    pub intercept: f64,
    /// Each state's mean shot.
    pub means: [Complex64; 2],
}

/// The discriminant of `shots`, each prepared in the state `states` gives, 0 or 1: their pooled covariance
/// over the shots less the two states, as scikit-learn's.
pub fn fit(shots: &[Complex64], states: &[u8]) -> Result<Discriminant, Error> {
    if shots.len() != states.len() {
        return Err(Error::invalid_input(format!(
            "{} shots and {} states: give a state for each shot",
            shots.len(),
            states.len()
        )));
    }
    if let Some(state) = states.iter().find(|state| **state > 1) {
        return Err(Error::invalid_input(format!(
            "a shot's state is {state}: two states are 0 and 1"
        )));
    }
    if shots
        .iter()
        .any(|shot| !shot.re.is_finite() || !shot.im.is_finite())
    {
        return Err(Error::invalid_input("a shot is not finite"));
    }
    let counts = [0, 1].map(|state| states.iter().filter(|shot| **shot == state).count());
    if counts.iter().any(|count| *count < 2) {
        return Err(Error::invalid_input(format!(
            "the states have {counts:?} shots: give each at least 2"
        )));
    }
    let means = [0, 1].map(|state| {
        let sum: Complex64 = (shots.iter().zip(states))
            .filter(|(_, shot)| **shot == state)
            .map(|(value, _)| value)
            .sum();
        sum / counts[usize::from(state)] as f64
    });
    // The within-state scatter, [II, IQ, QQ], over the shots less the two means.
    let mut scatter = [0.0; 3];
    for (shot, state) in shots.iter().zip(states) {
        let deviation = shot - means[usize::from(*state)];
        scatter[0] += deviation.re * deviation.re;
        scatter[1] += deviation.re * deviation.im;
        scatter[2] += deviation.im * deviation.im;
    }
    let degrees = (shots.len() - 2) as f64;
    let [ii, iq, qq] = scatter.map(|value| value / degrees);
    let determinant = ii * qq - iq * iq;
    if determinant.is_nan() || determinant <= f64::EPSILON * (ii * qq).max(f64::MIN_POSITIVE) {
        return Err(Error::invalid_input(
            "the shots do not spread over the IQ plane, so no covariance of them can be inverted",
        ));
    }
    let inverse = |value: Complex64| {
        [
            (qq * value.re - iq * value.im) / determinant,
            (ii * value.im - iq * value.re) / determinant,
        ]
    };
    let dot = |weights: [f64; 2], value: Complex64| weights[0] * value.re + weights[1] * value.im;
    let coefficients = inverse(means[1] - means[0]);
    let total = shots.len() as f64;
    let priors = counts.map(|count| count as f64 / total);
    let intercept = -0.5 * (dot(inverse(means[1]), means[1]) - dot(inverse(means[0]), means[0]))
        + (priors[1] / priors[0]).ln();
    Ok(Discriminant {
        coefficients,
        intercept,
        means,
    })
}

impl Discriminant {
    /// The state `shot` is read as.
    pub fn get_state(&self, shot: Complex64) -> u8 {
        u8::from(
            self.coefficients[0] * shot.re + self.coefficients[1] * shot.im + self.intercept > 0.0,
        )
    }

    /// The share of each state's shots read as each, `[prepared][read]`: scikit-learn's `confusion_matrix`
    /// normalised by the prepared state. A state with no shots has a row of 0.
    pub fn get_confusion(&self, shots: &[Complex64], states: &[u8]) -> [[f64; 2]; 2] {
        let mut counts = [[0.0; 2]; 2];
        for (shot, state) in shots.iter().zip(states) {
            counts[usize::from(*state & 1)][usize::from(self.get_state(*shot))] += 1.0;
        }
        counts.map(|row| {
            let total = row[0] + row[1];
            if total == 0.0 {
                row
            } else {
                row.map(|count| count / total)
            }
        })
    }

    /// The assignment fidelity: the mean share of each state's shots read as it.
    pub fn get_fidelity(&self, shots: &[Complex64], states: &[u8]) -> f64 {
        let confusion = self.get_confusion(shots, states);
        (confusion[0][0] + confusion[1][1]) / 2.0
    }
}
