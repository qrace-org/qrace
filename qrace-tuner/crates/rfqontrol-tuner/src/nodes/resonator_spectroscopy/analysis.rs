// This code is part of rfqontrol-tuner.
//
// (C) Copyright Eleftherios Moschandreou 2023
// (C) Copyright Michele Faucci Giannelli 2024
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.
//
// Modified from tergite_tuner/lib/nodes/readout/resonator_spectroscopy/analysis.py of tergite-tuner.

use num_complex::Complex64;

use crate::fit::models::resonator;
use crate::fit::{Dataset, Fit, Values, dataset};
use crate::{Error, Fits};

/// A qubit's variable in the dataset is `y` and the qubit's name, as tergite-tuner names it.
const VARIABLE_PREFIX: &str = "y";

/// `qubit`'s resonator in `dataset`: its variable `y<qubit>`, complex S21 over one axis of frequencies.
pub fn analyse(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let name = format!("{VARIABLE_PREFIX}{qubit}");
    let variable = dataset.variables.get(&name).ok_or_else(|| {
        Error::invalid_input(format!("the dataset has no variable {name} for {qubit}"))
    })?;
    let Values::Complex(s21) = &variable.values else {
        return Err(Error::invalid_input(format!("{name} is not complex S21")));
    };
    analyse_s21(dataset::get_axis(dataset, variable)?, s21)
}

/// The resonator's model fitted to `s21` over `frequencies`: each of its parameters, the dip's `frequency`
/// worked out from them, and the `minimum`, the swept frequency with the smallest `|s21|`.
pub fn analyse_s21(frequencies: &[f64], s21: &[Complex64]) -> Result<Fits, Error> {
    let fitted = resonator::fit(frequencies, s21)?;
    let mut fits = fitted.parameters;
    let frequency = get_dip_frequency(&fits);
    if !frequency.is_finite() {
        return Err(Error::analysis_failed(
            "the fitted dip's frequency is not finite",
        ));
    }
    fits.insert(
        "frequency".into(),
        Fit {
            value: frequency,
            error: None,
        },
    );
    let minimum = frequencies[resonator::get_minimum_index(s21)];
    fits.insert(
        "minimum".into(),
        Fit {
            value: minimum,
            error: None,
        },
    );
    Ok(fits)
}

/// The frequency where the fitted `|S21|` is smallest, analytically; with no mismatch it is `fr`.
fn get_dip_frequency(fits: &Fits) -> f64 {
    let [fr, ql, qe, theta] = ["fr", "Ql", "Qe", "theta"].map(|name| fits[name].value);
    if theta == 0.0 {
        return fr;
    }
    let (sin, cos) = theta.sin_cos();
    fr / (4.0 * qe * ql * sin)
        * (4.0 * qe * ql * sin - 2.0 * qe * cos
            + ql
            + (4.0 * qe * qe - 4.0 * qe * ql * cos + ql * ql).sqrt())
}
