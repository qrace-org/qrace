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

//! Linear discriminant analysis of two or three states' single shots in the IQ plane, as scikit-learn's
//! `LinearDiscriminantAnalysis`: one covariance shared by the states, and priors their shares of the shots.

use num_complex::Complex64;

use crate::Error;

/// The two states each of [`Sectors::omegas`]' boundaries divides.
const BOUNDARY_STATES: [[u8; 2]; 3] = [[0, 1], [1, 2], [2, 0]];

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
    let statistics = Statistics::new(shots, states, 2)?;
    let means = [statistics.means[0], statistics.means[1]];
    let coefficients = statistics.get_weights(means[1] - means[0]);
    let priors = &statistics.priors;
    let intercept = -0.5
        * (dot(statistics.get_weights(means[1]), means[1])
            - dot(statistics.get_weights(means[0]), means[0]))
        + (priors[1] / priors[0]).ln();
    Ok(Discriminant {
        coefficients: coefficients.map(|coefficient| coefficient / statistics.scale),
        intercept,
        means: means.map(|mean| mean * statistics.scale),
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
    pub fn get_confusion(
        &self,
        shots: &[Complex64],
        states: &[u8],
    ) -> Result<[[f64; 2]; 2], Error> {
        check_states(shots, states, 2)?;
        let mut counts = [[0.0; 2]; 2];
        for (shot, state) in shots.iter().zip(states) {
            counts[usize::from(*state)][usize::from(self.get_state(*shot))] += 1.0;
        }
        Ok(get_shares(counts))
    }

    /// The assignment fidelity: the mean share of each state's shots read as it.
    pub fn get_fidelity(&self, shots: &[Complex64], states: &[u8]) -> Result<f64, Error> {
        let confusion = self.get_confusion(shots, states)?;
        Ok((confusion[0][0] + confusion[1][1]) / 2.0)
    }
}

/// Lines in the IQ plane among three states, scikit-learn's `coef_` and `intercept_`: a shot `(I, Q)` is read
/// as the state whose `coefficients[k][0] * I + coefficients[k][1] * Q + intercepts[k]` is highest.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreeStates {
    pub coefficients: [[f64; 2]; 3],
    pub intercepts: [f64; 3],
    /// Each state's mean shot.
    pub means: [Complex64; 3],
}

/// The discriminant of `shots`, each prepared in the state `states` gives, 0, 1 or 2, as scikit-learn's: its
/// lines are taken about the mean of every shot.
pub fn fit_three(shots: &[Complex64], states: &[u8]) -> Result<ThreeStates, Error> {
    let statistics = Statistics::new(shots, states, 3)?;
    let means = [0, 1, 2].map(|state| statistics.means[state]);
    let centre: Complex64 = (means.iter().zip(&statistics.priors))
        .map(|(mean, prior)| mean * prior)
        .sum();
    // scikit-learn's: coef_k = (mu_k - mean) S^-1, and intercept_k = -(mu_k - mean) S^-1 (mu_k - mean) / 2
    // + ln prior_k - mean S^-1 (mu_k - mean).
    let coefficients = means.map(|mean| statistics.get_weights(mean - centre));
    let intercepts = [0, 1, 2].map(|state| {
        let weights = coefficients[state];
        -0.5 * dot(weights, means[state] - centre) + statistics.priors[state].ln()
            - dot(weights, centre)
    });
    let scale = statistics.scale;
    Ok(ThreeStates {
        coefficients: coefficients.map(|weights| weights.map(|weight| weight / scale)),
        intercepts,
        means: means.map(|mean| mean * scale),
    })
}

impl ThreeStates {
    /// Each state's score of `shot`.
    fn get_scores(&self, shot: Complex64) -> [f64; 3] {
        [0, 1, 2].map(|state| dot(self.coefficients[state], shot) + self.intercepts[state])
    }

    /// The state `shot` is read as; of equal scores, the first, as numpy's argmax.
    pub fn get_state(&self, shot: Complex64) -> u8 {
        let scores = self.get_scores(shot);
        let mut best = 0;
        for state in 1..3 {
            if scores[state] > scores[best] {
                best = state;
            }
        }
        best as u8
    }

    /// The share of each state's shots read as each, `[prepared][read]`.
    pub fn get_confusion(
        &self,
        shots: &[Complex64],
        states: &[u8],
    ) -> Result<[[f64; 3]; 3], Error> {
        check_states(shots, states, 3)?;
        let mut counts = [[0.0; 3]; 3];
        for (shot, state) in shots.iter().zip(states) {
            counts[usize::from(*state)][usize::from(self.get_state(*shot))] += 1.0;
        }
        Ok(get_shares(counts))
    }

    /// The assignment fidelity: the mean share of each state's shots read as it.
    pub fn get_fidelity(&self, shots: &[Complex64], states: &[u8]) -> Result<f64, Error> {
        let confusion = self.get_confusion(shots, states)?;
        Ok((confusion[0][0] + confusion[1][1] + confusion[2][2]) / 3.0)
    }

    /// The boundaries between the states as a point and three angles from it.
    pub fn get_sectors(&self) -> Result<Sectors, Error> {
        let centroid = self.find_centroid()?;
        let omegas = [
            self.get_boundary_angle(0, 1, 2),
            self.get_boundary_angle(1, 2, 0),
            self.get_boundary_angle(2, 0, 1),
        ];
        Ok(Sectors { centroid, omegas })
    }

    /// The line where the scores of the states `a` and `b` are equal, as its normal and offset.
    fn get_boundary(&self, a: usize, b: usize) -> ([f64; 2], f64) {
        let normal = [0, 1].map(|axis| self.coefficients[a][axis] - self.coefficients[b][axis]);
        (normal, self.intercepts[b] - self.intercepts[a])
    }

    /// Where the three boundaries meet: where the scores of 0 and 1, and of 1 and 2, are equal.
    fn find_centroid(&self) -> Result<Complex64, Error> {
        let (a, e) = self.get_unit_boundary(0, 1);
        let (b, f) = self.get_unit_boundary(1, 2);
        let determinant = a[0] * b[1] - a[1] * b[0];
        if determinant.is_nan() || determinant.abs() <= 1e-12 {
            return Err(Error::invalid_input(
                "the boundaries between the states are parallel, so they do not meet",
            ));
        }
        Ok(Complex64::new(
            (e * b[1] - f * a[1]) / determinant,
            (a[0] * f - b[0] * e) / determinant,
        ))
    }

    /// The boundary of `a` and `b` divided by the size of its coefficients, so that coefficients of any
    /// magnitude neither overflow nor underflow.
    fn get_unit_boundary(&self, a: usize, b: usize) -> ([f64; 2], f64) {
        let (normal, offset) = self.get_boundary(a, b);
        let size = normal[0].hypot(normal[1]);
        (normal.map(|value| value / size), offset / size)
    }

    /// The angle of the boundary of `a` and `b`, in degrees: it runs across their coefficients' difference,
    /// away from the `third` state.
    fn get_boundary_angle(&self, a: usize, b: usize, third: usize) -> f64 {
        let (normal, _) = self.get_boundary(a, b);
        let mut direction = Complex64::new(-normal[1], normal[0]);
        let toward = [0, 1].map(|axis| self.coefficients[a][axis] - self.coefficients[third][axis]);
        if dot(toward, direction) < 0.0 {
            direction = -direction;
        }
        direction.arg().to_degrees().rem_euclid(360.0)
    }
}

/// Three states' boundaries as tergite-tuner stores them: the point they meet at, and the angle of each
/// from it, in degrees from 0 to 360, of the boundary between 0 and 1, 1 and 2, and 2 and 0. A shot is
/// read as the state of the sector it falls in, from the centroid. tergite-tuner's are the same for states
/// of as many shots each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sectors {
    pub centroid: Complex64,
    pub omegas: [f64; 3],
}

impl Sectors {
    /// The state `shot` is read as, as tergite-tuner's `assign_state`: the state on both sides of the two
    /// boundaries its sector lies between. A shot that is not finite is read as 0, as there.
    pub fn get_state(&self, shot: Complex64) -> u8 {
        let angle = (shot - self.centroid).arg().to_degrees().rem_euclid(360.0);
        if !angle.is_finite() {
            return 0;
        }
        let (below, above) = self.find_boundaries_around(angle);
        let (lower, upper) = (BOUNDARY_STATES[below], BOUNDARY_STATES[above]);
        if upper.contains(&lower[0]) {
            lower[0]
        } else {
            lower[1]
        }
    }

    /// The boundary at or below `angle`, cyclically, and the next one above it, as indices of `omegas`.
    fn find_boundaries_around(&self, angle: f64) -> (usize, usize) {
        let mut order = [0, 1, 2];
        order.sort_by(|a, b| self.omegas[*a].total_cmp(&self.omegas[*b]));
        let mut below = 2;
        for (position, boundary) in order.iter().enumerate() {
            if self.omegas[*boundary] <= angle {
                below = position;
            }
        }
        (order[below], order[(below + 1) % 3])
    }
}

/// What a discriminant is made of: each state's mean and share of the shots, and the covariance pooled over
/// the shots less their states' means, `n - k` the degrees of freedom, as scikit-learn's. Shots are in units
/// of the largest component, so that shots of any magnitude neither overflow nor underflow.
struct Statistics {
    scale: f64,
    means: Vec<Complex64>,
    priors: Vec<f64>,
    /// The covariance: II, IQ and QQ.
    covariance: [f64; 3],
    determinant: f64,
}

impl Statistics {
    /// The statistics of `count` states' shots.
    fn new(shots: &[Complex64], states: &[u8], count: u8) -> Result<Self, Error> {
        check_states(shots, states, count)?;
        check_finite(shots)?;
        let counts = count_shots(states, count)?;
        let scale = get_largest_component(shots)?;
        let shots: Vec<Complex64> = shots.iter().map(|shot| shot / scale).collect();
        let means = get_means(&shots, states, &counts);
        let covariance = get_covariance(&shots, states, &means);
        let determinant = get_determinant(covariance)?;
        let total = shots.len() as f64;
        let priors = counts.iter().map(|count| *count as f64 / total).collect();
        Ok(Self {
            scale,
            means,
            priors,
            covariance,
            determinant,
        })
    }

    /// The inverse covariance times `value`.
    fn get_weights(&self, value: Complex64) -> [f64; 2] {
        let [ii, iq, qq] = self.covariance;
        [
            (qq * value.re - iq * value.im) / self.determinant,
            (ii * value.im - iq * value.re) / self.determinant,
        ]
    }
}

/// A state, from 0 to `count - 1`, for each shot.
fn check_states(shots: &[Complex64], states: &[u8], count: u8) -> Result<(), Error> {
    if shots.len() != states.len() {
        return Err(Error::invalid_input(format!(
            "{} shots and {} states: give a state for each shot",
            shots.len(),
            states.len()
        )));
    }
    if let Some(state) = states.iter().find(|state| **state >= count) {
        return Err(Error::invalid_input(format!(
            "a shot's state is {state}: {count} states are 0 to {}",
            count - 1
        )));
    }
    Ok(())
}

/// Checks that every shot is finite.
fn check_finite(shots: &[Complex64]) -> Result<(), Error> {
    for shot in shots {
        if !shot.re.is_finite() || !shot.im.is_finite() {
            return Err(Error::invalid_input("a shot is not finite"));
        }
    }
    Ok(())
}

/// How many shots each state has: each needs at least 2.
fn count_shots(states: &[u8], count: u8) -> Result<Vec<usize>, Error> {
    let counts: Vec<usize> = (0..count)
        .map(|state| states.iter().filter(|shot| **shot == state).count())
        .collect();
    if counts.iter().any(|count| *count < 2) {
        return Err(Error::invalid_input(format!(
            "the states have {counts:?} shots: give each at least 2"
        )));
    }
    Ok(counts)
}

/// The largest `I` or `Q` of any shot, either way, to scale the shots by.
fn get_largest_component(shots: &[Complex64]) -> Result<f64, Error> {
    let mut largest = 0.0;
    for shot in shots {
        largest = f64::max(largest, shot.re.abs().max(shot.im.abs()));
    }
    if largest == 0.0 {
        return Err(Error::invalid_input(
            "every shot is 0, so the shots do not spread over the IQ plane",
        ));
    }
    Ok(largest)
}

/// Each state's mean shot.
fn get_means(shots: &[Complex64], states: &[u8], counts: &[usize]) -> Vec<Complex64> {
    let mut means = Vec::new();
    for (state, count) in counts.iter().enumerate() {
        let sum: Complex64 = (shots.iter().zip(states))
            .filter(|(_, shot)| usize::from(**shot) == state)
            .map(|(value, _)| value)
            .sum();
        means.push(sum / *count as f64);
    }
    means
}

/// The covariance of the shots about their states' means, pooled: II, IQ and QQ.
fn get_covariance(shots: &[Complex64], states: &[u8], means: &[Complex64]) -> [f64; 3] {
    let mut scatter = [0.0; 3];
    for (shot, state) in shots.iter().zip(states) {
        let deviation = shot - means[usize::from(*state)];
        scatter[0] += deviation.re * deviation.re;
        scatter[1] += deviation.re * deviation.im;
        scatter[2] += deviation.im * deviation.im;
    }
    let degrees = (shots.len() - means.len()) as f64;
    scatter.map(|value| value / degrees)
}

/// The covariance's determinant, which must be far enough from 0 for the covariance to be inverted.
fn get_determinant(covariance: [f64; 3]) -> Result<f64, Error> {
    let [ii, iq, qq] = covariance;
    let determinant = ii * qq - iq * iq;
    if determinant.is_nan() || determinant <= f64::EPSILON * (ii * qq).max(f64::MIN_POSITIVE) {
        return Err(Error::invalid_input(
            "the shots do not spread over the IQ plane, so no covariance of them can be inverted; \
             scikit-learn would fit them in the one direction they spread along",
        ));
    }
    Ok(determinant)
}

/// The dot product of the weights with a point of the IQ plane.
fn dot(weights: [f64; 2], value: Complex64) -> f64 {
    weights[0] * value.re + weights[1] * value.im
}

/// Each row's counts as shares of its total; a row of no shots stays 0.
// `const N: usize`: the number of states is part of the array's type, so one function serves 2 and 3.
fn get_shares<const N: usize>(mut counts: [[f64; N]; N]) -> [[f64; N]; N] {
    for row in &mut counts {
        let total: f64 = row.iter().sum();
        if total == 0.0 {
            continue;
        }
        for count in row {
            *count /= total;
        }
    }
    counts
}
