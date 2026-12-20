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

//! The device file: the device state as OpenPulse, which a node's program includes. Each qubit of the session
//! is `$0`, `$1` and so on in its order, with its ports and clocks under the names qblox-scheduler gives them.

use std::fmt::Write;

use crate::Error;
use crate::state::{Record, get_number};

/// What a node's program includes the device file as.
pub const FILE_NAME: &str = "device.inc";

/// The fields the device file reads of each qubit.
const READOUT_FREQUENCY: &str = "clock_freqs:readout";
const PULSE_AMPLITUDE: &str = "measure:pulse_amp";
const PULSE_DURATION: &str = "measure:pulse_duration";
const ACQUISITION_DELAY: &str = "measure:acq_delay";
const INTEGRATION_TIME: &str = "measure:integration_time";
const RESET_DURATION: &str = "reset:duration";

/// The device file of `qubits`, each with its record: the device state's values with what a node lays over
/// them.
pub fn get_device_file(qubits: &[(String, Record)]) -> Result<String, Error> {
    let mut text = String::from("cal {\n");
    for (index, (qubit, record)) in qubits.iter().enumerate() {
        write_frames(&mut text, index, qubit, record)?;
    }
    text += "}\n";
    for (index, (qubit, record)) in qubits.iter().enumerate() {
        write_calibrations(&mut text, index, qubit, record)?;
    }
    Ok(text)
}

fn write_frames(
    text: &mut String,
    index: usize,
    qubit: &str,
    record: &Record,
) -> Result<(), Error> {
    let frequency = get_number(record, qubit, READOUT_FREQUENCY)?;
    let _ = write!(
        text,
        "    @rfqontrol.port {qubit}:res\n    port q{index}_res;\n    \
         @rfqontrol.clock {qubit}.ro\n    frame q{index}_ro = newframe(q{index}_res, {frequency:?}, 0.0);\n    \
         @rfqontrol.clock {qubit}.ro\n    frame q{index}_acquire = newframe(q{index}_res, {frequency:?}, 0.0);\n"
    );
    Ok(())
}

fn write_calibrations(
    text: &mut String,
    index: usize,
    qubit: &str,
    record: &Record,
) -> Result<(), Error> {
    let amplitude = get_number(record, qubit, PULSE_AMPLITUDE)?;
    if !(-1.0..=1.0).contains(&amplitude) {
        return Err(Error::invalid_input(format!(
            "{qubit} {PULSE_AMPLITUDE} is {amplitude}, beyond full scale"
        )));
    }
    let [pulse, delay, integration, reset] = [
        PULSE_DURATION,
        ACQUISITION_DELAY,
        INTEGRATION_TIME,
        RESET_DURATION,
    ]
    .map(|path| get_duration(record, qubit, path));
    let (pulse, delay, integration, reset) = (pulse?, delay?, integration?, reset?);
    let _ = write!(
        text,
        "defcal reset ${index} {{ delay[{reset}] q{index}_ro; }}\n\
         defcal set_readout_frequency(float frequency) ${index} {{ set_frequency(q{index}_ro, frequency); }}\n\
         defcal measure ${index} -> bit {{\n    \
         play(q{index}_ro, constant({amplitude:?}, {pulse}));\n    \
         delay[{delay}] q{index}_acquire;\n    \
         return capture_v1(q{index}_acquire, {integration});\n}}\n"
    );
    Ok(())
}

/// A duration in seconds, as whole nanoseconds of OpenQASM.
fn get_duration(record: &Record, qubit: &str, path: &str) -> Result<String, Error> {
    let seconds = get_number(record, qubit, path)?;
    if seconds < 0.0 {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s, below 0"
        )));
    }
    let nanoseconds = (seconds * 1e9).round();
    if !nanoseconds.is_finite() || (seconds * 1e9 - nanoseconds).abs() > 1e-3 {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s, not a whole number of nanoseconds"
        )));
    }
    Ok(format!("{nanoseconds}ns"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn get_record() -> Record {
        json!({
            "clock_freqs": {"readout": 6.5e9},
            "measure": {"pulse_amp": 0.1, "pulse_duration": 2e-6, "acq_delay": 2.2e-7, "integration_time": 1.5e-6},
            "reset": {"duration": 2e-5},
        })
        .as_object()
        .unwrap()
        .clone()
    }

    #[test]
    fn each_qubit_is_numbered_in_order_with_its_ports_and_clocks_named_by_qblox_scheduler() {
        let qubits = [
            ("q06".to_string(), get_record()),
            ("q07".to_string(), get_record()),
        ];

        let text = get_device_file(&qubits).unwrap();

        assert!(
            text.contains("@rfqontrol.port q07:res\n    port q1_res;"),
            "{text}"
        );
        assert!(text.contains(
            "@rfqontrol.clock q06.ro\n    frame q0_ro = newframe(q0_res, 6500000000.0, 0.0);"
        ));
        assert!(
            text.contains("defcal reset $1 { delay[20000ns] q1_ro; }"),
            "{text}"
        );
        assert!(
            text.contains("play(q0_ro, constant(0.1, 2000ns));"),
            "{text}"
        );
        assert!(text.contains("delay[220ns] q0_acquire;"), "{text}");
        assert!(
            text.contains("return capture_v1(q0_acquire, 1500ns);"),
            "{text}"
        );
    }

    #[test]
    fn a_missing_value_is_named() {
        let mut record = get_record();
        record.remove("reset");

        let error = get_device_file(&[("q06".to_string(), record)]).unwrap_err();

        assert!(
            error.message.contains("q06 has no reset:duration"),
            "{}",
            error.message
        );
    }

    #[test]
    fn a_duration_of_part_of_a_nanosecond_or_an_amplitude_beyond_full_scale_is_refused() {
        for (path, value) in [("measure:acq_delay", 2.205e-7), ("measure:pulse_amp", 1.5)] {
            let mut record = get_record();
            crate::state::set_value(&mut record, path, json!(value));

            let error = get_device_file(&[("q06".to_string(), record)]).unwrap_err();

            assert!(error.message.contains(path), "{}", error.message);
        }
    }
}
