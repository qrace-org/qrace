// This code is part of qrace
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The device's calibration from the tuner's device state, as tergite-tuner's results give
//! it

use std::collections::{BTreeMap, BTreeSet};

use qrace_backend_config::datetime::utc_now_str;
use qrace_backend_config::device_parameters::{
    BackendConfig, CalibrationValue, CouplerCalibration, DeviceCalibration, QubitCalibration,
    ResonatorCalibration, Scalar,
};
use qrace_tuner::DeviceState;
use qrace_tuner::state::{Record, get_value};
use serde_json::{Map, Value, json};

use crate::CalibratorError;

/// The frequency of the mixer that the couplers' CZ pulses play through, which the tuner
/// keeps each CZ's frequency as its offset from
const CZ_MIXER_FREQUENCY: f64 = 4.4e9;
/// A DRAG pulse is this many of its sigmas long, as the tuner's
const DRAG_SIGMAS: f64 = 8.0;

/// Gets the device's calibration from the tuner's device state
///
/// `coupler_roles` are each coupler's control and target qubits, by its name; one without
/// takes the order of its name. `tuned_couplers` are those the tuner calibrated; the
/// others keep the calibration the device has; all of the state's if none.
pub fn get_calibration(
    state: &DeviceState,
    backend_config: &BackendConfig,
    coupler_roles: &BTreeMap<String, (String, String)>,
    tuned_couplers: Option<&BTreeSet<String>>,
) -> Result<DeviceCalibration, CalibratorError> {
    let transmons = &state.transmons;
    let general = &backend_config.general_config;
    let couplers = collect_couplers(state, backend_config, coupler_roles, tuned_couplers)?;
    Ok(DeviceCalibration {
        name: general.name.clone(),
        version: general.version.clone(),
        qubits: transmons
            .iter()
            .map(|(name, record)| get_qubit(name, record))
            .collect::<Result<_, _>>()?,
        resonators: Some(
            transmons
                .iter()
                .map(|(name, record)| get_resonator(name, record))
                .collect::<Result<_, _>>()?,
        ),
        couplers: Some(couplers),
        discriminators: Some(get_discriminators(state)),
        frames: None,
        defcals: None,
        last_calibrated: utc_now_str(),
    })
}

/// The couplers' calibrations: from the state for those the tuner calibrated, and those the
/// device has for the others, in the order of their ids
fn collect_couplers(
    state: &DeviceState,
    backend_config: &BackendConfig,
    coupler_roles: &BTreeMap<String, (String, String)>,
    tuned_couplers: Option<&BTreeSet<String>>,
) -> Result<Vec<CouplerCalibration>, CalibratorError> {
    let is_tuned = |name: &str| match tuned_couplers {
        Some(couplers) => couplers.contains(name),
        None => state.couplers.contains_key(name),
    };
    let coupler_ids = index_coupler_ids(backend_config)?;

    let mut couplers = Vec::new();
    for (name, record) in &state.couplers {
        if let Some(&id) = coupler_ids.get(name)
            && is_tuned(name)
        {
            let role = match coupler_roles.get(name) {
                Some(role) => Some(role.clone()),
                None => parse_role(name),
            };
            couplers.push(get_coupler(name, record, id, role)?);
        }
    }

    if backend_config.calibration_config.is_some() {
        let kept = DeviceCalibration::from_config(backend_config)?.couplers;
        for coupler in kept.into_iter().flatten() {
            let is_replaced = match &coupler.full_name {
                Some(name) => is_tuned(name),
                None => false,
            };
            if !is_replaced {
                couplers.push(coupler);
            }
        }
    }
    couplers.sort_by_key(|coupler| coupler.id);
    Ok(couplers)
}

/// Each coupler's id, by its qubits' names joined as the tuner names it
fn index_coupler_ids(
    backend_config: &BackendConfig,
) -> Result<BTreeMap<String, i64>, CalibratorError> {
    let mut coupler_ids = BTreeMap::new();
    for (key, (first, second)) in &backend_config.device_config.coupling_dict {
        let id: i64 = parse_id(key, 'u')?;
        coupler_ids.insert(format!("{first}_{second}"), id);
    }
    Ok(coupler_ids)
}

/// The number after the prefix, e.g. 2 of u2
fn parse_id(name: &str, prefix: char) -> Result<i64, CalibratorError> {
    name.trim_start_matches(prefix)
        .parse()
        .map_err(|_| CalibratorError::Invalid(format!("{name} is not {prefix} and a number")))
}

/// The control and target qubits of a coupler named after them, as `q12_q13`
fn parse_role(name: &str) -> Option<(String, String)> {
    let (first, rest) = name.split_once('_')?;
    let second = match rest.split_once('_') {
        Some((second, _)) => second,
        None => rest,
    };
    Some((first.to_owned(), second.to_owned()))
}

/// A coupler's calibration: its CZ, at its parking current
fn get_coupler(
    name: &str,
    record: &Record,
    id: i64,
    role: Option<(String, String)>,
) -> Result<CouplerCalibration, CalibratorError> {
    let (control_qubit, target_qubit) = role.ok_or_else(|| {
        CalibratorError::Invalid(format!("{name} is not two qubits' names joined by _"))
    })?;
    let phase = |field: &str| -> Result<_, CalibratorError> {
        Ok(read_number(record, field)?
            .map(|degrees| get_undated_value(Scalar::Float(degrees.to_radians()), "rad")))
    };
    Ok(CouplerCalibration {
        id: Some(id),
        short_name: Some(format!("u{id}")),
        full_name: Some(name.to_owned()),
        control_qubit: Some(control_qubit),
        target_qubit: Some(target_qubit),
        frequency: read_number(record, "cz_pulse_frequency")?
            .map(|frequency| get_undated_value(CZ_MIXER_FREQUENCY - frequency, "Hz")),
        cz_pulse_amplitude: read_value(record, "cz_pulse_amplitude", "")?,
        cz_pulse_dc_bias: read_value(record, "parking_current", "")?,
        cz_pulse_duration_constant: read_value(record, "cz_pulse_duration", "s")?,
        control_rz_lambda: phase("cz_dynamic_control")?,
        target_rz_lambda: phase("cz_dynamic_target")?,
        pulse_type: Some(get_undated_value("wacqt_cz".to_owned(), "")),
        frequency_detuning: None,
        anharmonicity: None,
        coupling_strength_02: None,
        coupling_strength_12: None,
        cz_pulse_phase_offset: None,
        cz_pulse_duration_before: None,
        cz_pulse_duration_rise: None,
    })
}

/// A record's number at the field, `{group}:{name}`, or none
fn read_number(record: &Record, field: &str) -> Result<Option<f64>, CalibratorError> {
    let refused =
        |value: &Value| CalibratorError::Invalid(format!("{field} is {value}, not a number"));
    match get_value(record, field) {
        None | Some(Value::Null) => Ok(None),
        Some(value @ Value::Number(number)) => match number.as_f64() {
            Some(number) => Ok(Some(number)),
            None => Err(refused(value)),
        },
        Some(value) => Err(refused(value)),
    }
}

/// The value with its unit, of no date
fn get_undated_value<T>(value: T, unit: &str) -> CalibrationValue<T> {
    CalibrationValue {
        value,
        unit: unit.to_owned(),
        date: None,
    }
}

/// A qubit's calibration of its record
fn get_qubit(name: &str, record: &Record) -> Result<QubitCalibration, CalibratorError> {
    let id = parse_id(name, 'q')?;
    let duration = read_number(record, "rxy:duration")?;
    Ok(QubitCalibration {
        id: Some(id),
        name: Some(format!("q{id}")),
        frequency: read_value(record, "clock_freqs:f01", "Hz")?,
        pi_pulse_amplitude: read_value(record, "rxy:amp180", "")?,
        pi_pulse_duration: duration.map(|duration| get_undated_value(duration, "s")),
        pi_pulse_motzoi: read_value(record, "rxy:motzoi", "")?,
        pulse_type: Some(get_undated_value("Gaussian".to_owned(), "")),
        pulse_sigma: duration.map(|duration| get_undated_value(duration / DRAG_SIGMAS, "s")),
        t1_decoherence: read_value(record, "t1_time", "us")?,
        t2_decoherence: read_value(record, "t2_echo_time", "us")?,
        anharmonicity: None,
        readout_assignment_error: None,
        index: None,
        x_position: None,
        y_position: None,
        xy_drive_line: None,
        z_drive_line: None,
    })
}

/// A record's number at the field, with its unit
fn read_value(
    record: &Record,
    field: &str,
    unit: &str,
) -> Result<Option<CalibrationValue<f64>>, CalibratorError> {
    Ok(read_number(record, field)?.map(|number| get_undated_value(number, unit)))
}

/// A qubit's resonator's calibration: its readout of two states
fn get_resonator(name: &str, record: &Record) -> Result<ResonatorCalibration, CalibratorError> {
    let id = parse_id(name, 'q')?;
    let pulse_delay = read_number(record, "measure:ro_pulse_delay")?.filter(|&delay| delay != 0.0);
    Ok(ResonatorCalibration {
        id: Some(id),
        name: Some(format!("q{id}")),
        acq_delay: read_value(record, "measure:acq_delay", "s")?,
        acq_integration_time: read_value(record, "measure:integration_time", "s")?,
        frequency: read_value(record, "extended_clock_freqs:readout_2state_opt", "Hz")?,
        pulse_delay: Some(get_undated_value(pulse_delay.unwrap_or(0.0), "s")),
        pulse_duration: read_value(record, "measure:pulse_duration", "s")?,
        pulse_amplitude: read_value(record, "measure_2state_opt:pulse_amp", "")?,
        pulse_type: Some(get_undated_value("Square".to_owned(), "")),
        index: None,
        x_position: None,
        y_position: None,
        readout_line: None,
    })
}

/// Each qubit's discriminator of its readout's states, by the kind of discriminator
fn get_discriminators(state: &DeviceState) -> Map<String, Value> {
    let mut lda_by_qubit = Map::new();
    for (name, record) in &state.transmons {
        let value = |field: &str| record.get(field).cloned().unwrap_or(Value::Null);
        let lda = json!({
            "coef_0": value("lda_coef_0"),
            "coef_1": value("lda_coef_1"),
            "intercept": value("lda_intercept"),
        });
        lda_by_qubit.insert(name.clone(), lda);
    }
    let mut discriminators = Map::new();
    discriminators.insert("lda".to_owned(), lda_by_qubit.into());
    discriminators
}
