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

//! A device state as the calibration seed file of qrace-backend: what the backend starts from.

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::config::get_cz_mixer_frequency;
use crate::state::{Record, get_value};
use crate::{DeviceState, Error};

/// How many of its sigmas a DRAG pulse is long.
const DRAG_SIGMAS: f64 = 8.0;

/// The unit of each value, by the kind of element.
const UNITS: [(&str, &[(&str, &str)]); 3] = [
    (
        "qubit",
        &[
            ("frequency", "Hz"),
            ("pi_pulse_amplitude", ""),
            ("pi_pulse_duration", "s"),
            ("pi_pulse_motzoi", ""),
            ("pulse_type", ""),
            ("pulse_sigma", "s"),
            ("t1_decoherence", "us"),
            ("t2_decoherence", "us"),
        ],
    ),
    (
        "readout_resonator",
        &[
            ("acq_delay", "s"),
            ("acq_integration_time", "s"),
            ("frequency", "Hz"),
            ("pulse_amplitude", ""),
            ("pulse_delay", "s"),
            ("pulse_duration", "s"),
            ("pulse_type", ""),
        ],
    ),
    (
        "coupler",
        &[
            ("frequency", "Hz"),
            ("cz_pulse_amplitude", ""),
            ("cz_pulse_dc_bias", ""),
            ("cz_pulse_duration_constant", "s"),
            ("control_rz_lambda", "rad"),
            ("target_rz_lambda", "rad"),
            ("pulse_type", ""),
        ],
    ),
];

#[derive(Serialize)]
struct SeedFile {
    calibration_config: Seed,
}

#[derive(Serialize)]
struct Seed {
    qubit: Vec<Qubit>,
    readout_resonator: Vec<Resonator>,
    coupler: Vec<Coupler>,
    units: BTreeMap<&'static str, BTreeMap<&'static str, &'static str>>,
    discriminators: Discriminators,
}

/// A qubit's DRAG pulse. What was not measured is left out of the file, here and below.
#[derive(Serialize)]
struct Qubit {
    id: u32,
    name: String,
    frequency: Option<f64>,
    pi_pulse_amplitude: Option<f64>,
    pi_pulse_duration: Option<f64>,
    pi_pulse_motzoi: Option<f64>,
    pulse_type: &'static str,
    pulse_sigma: Option<f64>,
    t1_decoherence: Option<f64>,
    t2_decoherence: Option<f64>,
}

/// The readout of a qubit's two states.
#[derive(Serialize)]
struct Resonator {
    id: u32,
    name: String,
    acq_delay: Option<f64>,
    acq_integration_time: Option<f64>,
    frequency: Option<f64>,
    pulse_amplitude: Option<f64>,
    pulse_delay: f64,
    pulse_duration: Option<f64>,
    pulse_type: &'static str,
}

/// A coupler's CZ, at its parking current.
#[derive(Serialize)]
struct Coupler {
    id: usize,
    short_name: String,
    full_name: String,
    control_qubit: String,
    target_qubit: String,
    frequency: Option<f64>,
    cz_pulse_amplitude: Option<f64>,
    cz_pulse_dc_bias: Option<f64>,
    cz_pulse_duration_constant: Option<f64>,
    control_rz_lambda: Option<f64>,
    target_rz_lambda: Option<f64>,
    pulse_type: &'static str,
}

#[derive(Serialize)]
struct Discriminators {
    lda: BTreeMap<String, Discriminator>,
}

/// The line that tells a qubit's two states apart in what its readout gives.
#[derive(Serialize)]
struct Discriminator {
    coef_0: f64,
    coef_1: f64,
    intercept: f64,
}

/// Writes a device state as the text of a calibration seed file. The couplers are numbered from 0, in the order of their
/// names.
///
/// # Errors
///
/// A qubit is not named as `q12` is, a coupler has no `control_qubit` or `target_qubit`, a value is not a number, or a
/// `cz_mixer_frequency` is not above 0.
pub fn write_calibration_seed(state: &DeviceState) -> Result<String, Error> {
    let mut seed = Seed {
        qubit: Vec::new(),
        readout_resonator: Vec::new(),
        coupler: Vec::new(),
        units: list_units(),
        discriminators: Discriminators {
            lda: BTreeMap::new(),
        },
    };
    for (name, record) in &state.transmons {
        let values = Values { name, record };
        seed.qubit.push(read_qubit(&values)?);
        seed.readout_resonator.push(read_resonator(&values)?);
        if let Some(discriminator) = read_discriminator(&values)? {
            seed.discriminators.lda.insert(name.clone(), discriminator);
        }
    }
    for (id, (name, record)) in state.couplers.iter().enumerate() {
        seed.coupler
            .push(read_coupler(id, &Values { name, record })?);
    }
    let file = SeedFile {
        calibration_config: seed,
    };
    toml::to_string(&file).map_err(|error| Error::invalid_input(error.to_string()))
}

/// The values of one element.
// `'a`: they are borrowed from the state, for as long as its seed is written.
struct Values<'a> {
    name: &'a str,
    record: &'a Record,
}

impl Values<'_> {
    /// Gets a number, or none where nothing was measured.
    fn get_number(&self, path: &str) -> Result<Option<f64>, Error> {
        match get_value(self.record, path) {
            None | Some(Value::Null) => Ok(None),
            Some(value) => value
                .as_f64()
                .map(Some)
                .ok_or_else(|| self.refuse(&format!("{path} is {value}, not a number"))),
        }
    }

    fn get_text(&self, path: &str) -> Result<String, Error> {
        get_value(self.record, path)
            .and_then(Value::as_str)
            .map(str::to_string)
            .ok_or_else(|| self.refuse(&format!("has no {path}")))
    }

    /// Gets the number in a qubit's name: 12 of `q12`.
    fn get_id(&self) -> Result<u32, Error> {
        self.name
            .strip_prefix('q')
            .and_then(|number| number.parse().ok())
            .ok_or_else(|| {
                self.refuse("is not named by q and a number, as the backend's qubits are")
            })
    }

    fn refuse(&self, reason: &str) -> Error {
        Error::invalid_input(format!("{} {reason}", self.name))
    }
}

fn read_qubit(values: &Values) -> Result<Qubit, Error> {
    let duration = values.get_number("rxy:duration")?;
    Ok(Qubit {
        id: values.get_id()?,
        name: values.name.to_string(),
        frequency: values.get_number("clock_freqs:f01")?,
        pi_pulse_amplitude: values.get_number("rxy:amp180")?,
        pi_pulse_duration: duration,
        pi_pulse_motzoi: values.get_number("rxy:motzoi")?,
        pulse_type: "Gaussian",
        pulse_sigma: duration.map(|duration| duration / DRAG_SIGMAS),
        t1_decoherence: values.get_number("t1_time")?,
        t2_decoherence: values.get_number("t2_echo_time")?,
    })
}

fn read_resonator(values: &Values) -> Result<Resonator, Error> {
    Ok(Resonator {
        id: values.get_id()?,
        name: values.name.to_string(),
        acq_delay: values.get_number("measure:acq_delay")?,
        acq_integration_time: values.get_number("measure:integration_time")?,
        frequency: values.get_number("extended_clock_freqs:readout_2state_opt")?,
        pulse_amplitude: values.get_number("measure_2state_opt:pulse_amp")?,
        pulse_delay: values.get_number("measure:ro_pulse_delay")?.unwrap_or(0.0),
        pulse_duration: values.get_number("measure:pulse_duration")?,
        pulse_type: "Square",
    })
}

fn read_coupler(id: usize, values: &Values) -> Result<Coupler, Error> {
    let get_radians = |path: &str| -> Result<Option<f64>, Error> {
        Ok(values.get_number(path)?.map(f64::to_radians))
    };
    Ok(Coupler {
        id,
        short_name: format!("u{id}"),
        full_name: values.name.to_string(),
        control_qubit: values.get_text("control_qubit")?,
        target_qubit: values.get_text("target_qubit")?,
        frequency: read_cz_frequency(values)?,
        cz_pulse_amplitude: values.get_number("cz_pulse_amplitude")?,
        cz_pulse_dc_bias: values.get_number("parking_current")?,
        cz_pulse_duration_constant: values.get_number("cz_pulse_duration")?,
        control_rz_lambda: get_radians("cz_dynamic_control")?,
        target_rz_lambda: get_radians("cz_dynamic_target")?,
        pulse_type: "wacqt_cz",
    })
}

/// Reads the frequency a CZ plays at. A state keeps it as the offset below the mixer, where the pulse plays through one.
fn read_cz_frequency(values: &Values) -> Result<Option<f64>, Error> {
    let frequency = values.get_number("cz_pulse_frequency")?;
    let mixer_frequency = get_cz_mixer_frequency(values.record, values.name)?;
    Ok(match mixer_frequency {
        Some(mixer_frequency) => frequency.map(|frequency| mixer_frequency - frequency),
        None => frequency,
    })
}

/// Reads what tells a qubit's states apart, or none where they were not told apart.
fn read_discriminator(values: &Values) -> Result<Option<Discriminator>, Error> {
    let coef_0 = values.get_number("lda_coef_0")?;
    let coef_1 = values.get_number("lda_coef_1")?;
    let intercept = values.get_number("lda_intercept")?;
    Ok(match (coef_0, coef_1, intercept) {
        (Some(coef_0), Some(coef_1), Some(intercept)) => Some(Discriminator {
            coef_0,
            coef_1,
            intercept,
        }),
        _ => None,
    })
}

fn list_units() -> BTreeMap<&'static str, BTreeMap<&'static str, &'static str>> {
    UNITS
        .iter()
        .map(|(kind, units)| (*kind, units.iter().copied().collect()))
        .collect()
}
