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
use crate::state::{Record, get_number, get_value};

/// What a node's program includes the device file as.
pub const FILE_NAME: &str = "device.inc";

/// The fields the device file reads of each qubit.
const READOUT_FREQUENCY: &str = "clock_freqs:readout";
const PULSE_AMPLITUDE: &str = "measure:pulse_amp";
const PULSE_DURATION: &str = "measure:pulse_duration";
const ACQUISITION_DELAY: &str = "measure:acq_delay";
const INTEGRATION_TIME: &str = "measure:integration_time";
const RESET_DURATION: &str = "reset:duration";
const DRIVE_FREQUENCY: &str = "clock_freqs:f01";
const SPECTROSCOPY_DURATION: &str = "spec:spec_duration";
const DRAG_DURATION: &str = "rxy:duration";
const DRAG_BETA: &str = "rxy:motzoi";
const PI_AMPLITUDE: &str = "rxy:amp180";
const DRIVE_FREQUENCY_12: &str = "clock_freqs:f12";
const DRAG_DURATION_12: &str = "r12:ef_duration";
const DRAG_BETA_12: &str = "r12:ef_motzoi";
const PI_AMPLITUDE_12: &str = "r12:ef_amp180";
const BIT_FREQUENCY: &str = "extended_clock_freqs:readout_2state_opt";
const BIT_AMPLITUDE: &str = "measure_2state_opt:pulse_amp";
const BIT_ROTATION: &str = "measure_2state_opt:acq_rotation";
const BIT_THRESHOLD: &str = "measure_2state_opt:acq_threshold";
/// Every value the device file reads.
pub const FIELDS: [&str; 19] = [
    READOUT_FREQUENCY,
    PULSE_AMPLITUDE,
    PULSE_DURATION,
    ACQUISITION_DELAY,
    INTEGRATION_TIME,
    RESET_DURATION,
    DRIVE_FREQUENCY,
    SPECTROSCOPY_DURATION,
    DRAG_DURATION,
    DRAG_BETA,
    PI_AMPLITUDE,
    DRIVE_FREQUENCY_12,
    DRAG_DURATION_12,
    DRAG_BETA_12,
    PI_AMPLITUDE_12,
    BIT_FREQUENCY,
    BIT_AMPLITUDE,
    BIT_ROTATION,
    BIT_THRESHOLD,
];

/// A transition a qubit is driven on: its frame, the suffix of its gates' names, and the fields of its drive.
struct Transition {
    frame: &'static str,
    suffix: &'static str,
    frequency: &'static str,
    duration: &'static str,
    motzoi: &'static str,
    amplitude: &'static str,
}

/// The transitions from 0 to 1 and from 1 to 2, on qblox-scheduler's clocks `<qubit>.01` and `<qubit>.12`.
const TRANSITIONS: [Transition; 2] = [
    Transition {
        frame: "01",
        suffix: "",
        frequency: DRIVE_FREQUENCY,
        duration: DRAG_DURATION,
        motzoi: DRAG_BETA,
        amplitude: PI_AMPLITUDE,
    },
    Transition {
        frame: "12",
        suffix: "_12",
        frequency: DRIVE_FREQUENCY_12,
        duration: DRAG_DURATION_12,
        motzoi: DRAG_BETA_12,
        amplitude: PI_AMPLITUDE_12,
    },
];

/// What `measure` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readout {
    /// The integrated I and Q, as a node's program measures.
    Iq,
    /// A 0 or a 1 for a qubit whose two-state readout is calibrated, at its frequency and amplitude, turned
    /// and thresholded; I and Q for any other.
    Bits,
}

/// A qubit's readout as a bit: its frequency and amplitude, and the rotation, in degrees, and threshold that
/// tell 0 from 1.
struct BitReadout {
    frequency: f64,
    amplitude: f64,
    rotation: f64,
    threshold: f64,
}

/// The qubit's readout as a bit, if `readout` asks for one and its record has every value of it.
fn get_bit_readout(
    record: &Record,
    qubit: &str,
    readout: Readout,
) -> Result<Option<BitReadout>, Error> {
    let fields = [BIT_FREQUENCY, BIT_AMPLITUDE, BIT_ROTATION, BIT_THRESHOLD];
    if readout == Readout::Iq
        || fields
            .iter()
            .any(|field| get_value(record, field).is_none())
    {
        return Ok(None);
    }
    let [frequency, amplitude, rotation, threshold] =
        fields.map(|field| get_number(record, qubit, field));
    let bit = BitReadout {
        frequency: frequency?,
        amplitude: amplitude?,
        rotation: rotation?,
        threshold: threshold?,
    };
    if !(-1.0..=1.0).contains(&bit.amplitude) {
        return Err(Error::invalid_input(format!(
            "{qubit} {BIT_AMPLITUDE} is {}, beyond full scale",
            bit.amplitude
        )));
    }
    Ok(Some(bit))
}
/// The longest a pulse or an integration may last: far longer than any of a transmon's.
const MAX_PULSE: f64 = 100e-6;
/// The shortest DRAG pulse, in ns.
const MIN_DRAG: f64 = 8.0;
/// A DRAG pulse is eight of its sigmas long, as qblox-scheduler's and rfqontrol's: `duration / (2 *
/// nr_sigma)`, with `nr_sigma` 4.
const SIGMAS_PER_DRAG: f64 = 8.0;

/// The device file of `qubits`, each with its record: the device state's values with what a node lays over
/// them. Its `measure` returns what `readout` says.
pub fn get_device_file(qubits: &[(String, Record)], readout: Readout) -> Result<String, Error> {
    let mut text = String::from("cal {\n");
    for (index, (qubit, record)) in qubits.iter().enumerate() {
        let bit = get_bit_readout(record, qubit, readout)?;
        write_frames(&mut text, index, qubit, record, bit.as_ref())?;
    }
    text += "}\n";
    for (index, (qubit, record)) in qubits.iter().enumerate() {
        let bit = get_bit_readout(record, qubit, readout)?;
        write_calibrations(&mut text, index, qubit, record, bit.as_ref())?;
    }
    Ok(text)
}

fn write_frames(
    text: &mut String,
    index: usize,
    qubit: &str,
    record: &Record,
    bit: Option<&BitReadout>,
) -> Result<(), Error> {
    let frequency = match bit {
        Some(bit) => bit.frequency,
        None => get_number(record, qubit, READOUT_FREQUENCY)?,
    };
    let _ = write!(
        text,
        "    @rfqontrol.port {qubit}:res\n    port q{index}_res;\n    \
         @rfqontrol.clock {qubit}.ro\n    frame q{index}_ro = newframe(q{index}_res, {frequency:?}, 0.0);\n    \
         @rfqontrol.clock {qubit}.ro\n    frame q{index}_acquire = newframe(q{index}_res, {frequency:?}, 0.0);\n"
    );
    let driven: Vec<&Transition> = (TRANSITIONS.iter())
        .filter(|transition| get_value(record, transition.frequency).is_some())
        .collect();
    if !driven.is_empty() {
        let _ = write!(
            text,
            "    @rfqontrol.port {qubit}:mw\n    port q{index}_mw;\n"
        );
    }
    for transition in driven {
        let frequency = get_number(record, qubit, transition.frequency)?;
        let frame = transition.frame;
        let _ = write!(
            text,
            "    @rfqontrol.clock {qubit}.{frame}\n    \
             frame q{index}_{frame} = newframe(q{index}_mw, {frequency:?}, 0.0);\n"
        );
    }
    Ok(())
}

fn write_calibrations(
    text: &mut String,
    index: usize,
    qubit: &str,
    record: &Record,
    bit: Option<&BitReadout>,
) -> Result<(), Error> {
    let amplitude = match bit {
        Some(bit) => bit.amplitude,
        None => get_number(record, qubit, PULSE_AMPLITUDE)?,
    };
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
    let mut frames = format!("q{index}_ro");
    for transition in &TRANSITIONS {
        if get_value(record, transition.frequency).is_some() {
            frames += &format!(", q{index}_{}", transition.frame);
        }
    }
    let capture = match bit {
        Some(bit) => format!(
            "capture_v2(q{index}_acquire, {integration}, {:?}, {:?})",
            bit.rotation.to_radians(),
            bit.threshold
        ),
        None => format!("capture_v1(q{index}_acquire, {integration})"),
    };
    let _ = write!(
        text,
        "defcal reset ${index} {{ delay[{reset}] {frames}; }}\n\
         defcal set_readout_frequency(float frequency) ${index} {{ set_frequency(q{index}_ro, frequency); }}\n\
         defcal measure ${index} -> bit {{\n    \
         play(q{index}_ro, constant({amplitude:?}, {pulse}));\n    \
         delay[{delay}] q{index}_acquire;\n    \
         return {capture};\n}}\n"
    );
    for transition in &TRANSITIONS {
        if get_value(record, transition.frequency).is_some() {
            write_drive(text, index, qubit, record, transition)?;
        }
    }
    Ok(())
}

/// The gates on the qubit's transition from 0 to 1: each that its record has the values of.
fn write_drive(
    text: &mut String,
    index: usize,
    qubit: &str,
    record: &Record,
    transition: &Transition,
) -> Result<(), Error> {
    let Transition { frame, suffix, .. } = transition;
    let frame = format!("q{index}_{frame}");
    let _ = writeln!(
        text,
        "defcal set_drive_frequency{suffix}(float frequency) ${index} {{ set_frequency({frame}, frequency); }}"
    );
    if get_value(record, SPECTROSCOPY_DURATION).is_some() {
        let duration = get_duration(record, qubit, SPECTROSCOPY_DURATION)?;
        let _ = writeln!(
            text,
            "defcal spectroscopy{suffix}(float amplitude) ${index} {{ play({frame}, constant(amplitude, {duration})); }}"
        );
    }
    if get_value(record, transition.duration).is_none() {
        return Ok(());
    }
    let duration = get_duration(record, qubit, transition.duration)?;
    let sigma = get_number(record, qubit, transition.duration)? / SIGMAS_PER_DRAG;
    let motzoi = match get_value(record, transition.motzoi) {
        Some(_) => get_number(record, qubit, transition.motzoi)?,
        None => 0.0,
    };
    // tergite-tuner's motzoi is unitless; a DRAG pulse's beta is in seconds: motzoi times sigma.
    let beta = motzoi * sigma;
    let sigma = sigma * 1e9;
    let drag = |amplitude: &str| {
        format!("play({frame}, drag({amplitude}, {duration}, {sigma:?}ns, {beta:?}));")
    };
    let _ = writeln!(
        text,
        "defcal drive{suffix}(float amplitude) ${index} {{ {} }}",
        drag("amplitude")
    );
    if get_value(record, transition.amplitude).is_some() {
        let amplitude = get_number(record, qubit, transition.amplitude)?;
        if !(amplitude > 0.0 && amplitude <= 1.0) {
            return Err(Error::invalid_input(format!(
                "{qubit} {} is {amplitude}: give one above 0 and at most full scale, 1",
                transition.amplitude
            )));
        }
        let _ = writeln!(
            text,
            "defcal x{suffix} ${index} {{ {} }}",
            drag(&format!("{amplitude:?}"))
        );
        let _ = writeln!(
            text,
            "defcal x90{suffix} ${index} {{ {} }}",
            drag(&format!("{:?}", amplitude / 2.0))
        );
        // A turn about an axis at `phi` from x: the pulse played in a frame turned by `phi`, as
        // qblox-scheduler's Rxy, its amplitude the pi pulse's times `theta / pi`.
        let turned = |amplitude: &str, phi: &str, beta: &str| {
            format!(
                "shift_phase({frame}, {phi}); \
                 play({frame}, drag({amplitude}, {duration}, {sigma:?}ns, {beta})); \
                 shift_phase({frame}, -{phi});"
            )
        };
        let (pi, half) = (format!("{amplitude:?}"), format!("{:?}", amplitude / 2.0));
        let scaled = format!("{amplitude:?} * theta / pi");
        let beta = format!("{beta:?}");
        let gates = [
            ("y", "", turned(&pi, "pi / 2", &beta)),
            ("y90", "", turned(&half, "pi / 2", &beta)),
            (
                "rxy",
                "(float theta, float phi)",
                turned(&scaled, "phi", &beta),
            ),
            (
                "rxy_motzoi",
                "(float theta, float phi, float motzoi)",
                turned(&scaled, "phi", &format!("motzoi * {sigma:?}e-9")),
            ),
        ];
        for (gate, parameters, body) in gates {
            let _ = writeln!(
                text,
                "defcal {gate}{suffix}{parameters} ${index} {{ {body} }}"
            );
        }
    }
    Ok(())
}

/// A duration in seconds, as whole nanoseconds of OpenQASM.
fn get_duration(record: &Record, qubit: &str, path: &str) -> Result<String, Error> {
    let seconds = get_number(record, qubit, path)?;
    // A pulse or an integration lasts; a wait may be none.
    let is_wait = [ACQUISITION_DELAY, RESET_DURATION].contains(&path);
    if seconds < 0.0 || (!is_wait && seconds == 0.0) {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s: give one above 0"
        )));
    }
    if !is_wait && seconds > MAX_PULSE {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s, longer than the {MAX_PULSE} s a pulse or an integration may last"
        )));
    }
    let nanoseconds = (seconds * 1e9).round();
    if !nanoseconds.is_finite() || (seconds * 1e9 - nanoseconds).abs() > 1e-3 {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s, not a whole number of nanoseconds"
        )));
    }
    // A turned DRAG pulse sets its frame's phase before and after it, which the instrument takes 4 ns apart
    // at the least; a sigma of an eighth of the pulse is then at least 1 ns.
    if [DRAG_DURATION, DRAG_DURATION_12].contains(&path) && nanoseconds < MIN_DRAG {
        return Err(Error::invalid_input(format!(
            "{qubit} {path} is {seconds} s: a DRAG pulse lasts at least {MIN_DRAG} ns"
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

        let text = get_device_file(&qubits, Readout::Iq).unwrap();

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
    fn a_calibrated_two_state_readout_makes_measure_a_bit_when_bits_are_asked_for() {
        let mut record = get_record();
        for (path, value) in [
            (BIT_FREQUENCY, 6.4995e9),
            (BIT_AMPLITUDE, 0.08),
            (BIT_ROTATION, 90.0),
            (BIT_THRESHOLD, -0.002),
        ] {
            crate::state::set_value(&mut record, path, json!(value));
        }
        let qubits = [("q06".to_string(), record)];

        let bits = get_device_file(&qubits, Readout::Bits).unwrap();
        let iq = get_device_file(&qubits, Readout::Iq).unwrap();

        assert!(
            bits.contains("frame q0_acquire = newframe(q0_res, 6499500000.0, 0.0);"),
            "{bits}"
        );
        assert!(
            bits.contains("play(q0_ro, constant(0.08, 2000ns));"),
            "{bits}"
        );
        assert!(
            bits.contains("return capture_v2(q0_acquire, 1500ns, 1.5707963267948966, -0.002);"),
            "{bits}"
        );
        assert!(
            iq.contains("return capture_v1(q0_acquire, 1500ns);"),
            "{iq}"
        );
        assert!(iq.contains("constant(0.1, 2000ns)"), "{iq}");
    }

    #[test]
    fn a_qubit_whose_two_state_readout_is_not_calibrated_is_measured_as_i_and_q() {
        let mut record = get_record();
        crate::state::set_value(&mut record, BIT_ROTATION, json!(90.0));

        let text = get_device_file(&[("q06".to_string(), record)], Readout::Bits).unwrap();

        assert!(
            text.contains("return capture_v1(q0_acquire, 1500ns);"),
            "{text}"
        );
    }

    #[test]
    fn a_qubit_with_a_frequency_from_1_to_2_has_the_gates_of_that_transition_too() {
        let mut record = get_record();
        for (path, value) in [
            (DRIVE_FREQUENCY, 4.8e9),
            (DRAG_DURATION, 56e-9),
            (PI_AMPLITUDE, 0.5),
            (DRIVE_FREQUENCY_12, 4.57e9),
            (DRAG_DURATION_12, 48e-9),
            (PI_AMPLITUDE_12, 0.35),
            (DRAG_BETA_12, 0.02),
        ] {
            crate::state::set_value(&mut record, path, json!(value));
        }

        let text = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap();

        assert_eq!(text.matches("port q0_mw;").count(), 1, "{text}");
        assert!(
            text.contains(
                "@rfqontrol.clock q06.12\n    frame q0_12 = newframe(q0_mw, 4570000000.0, 0.0);"
            ),
            "{text}"
        );
        assert!(
            text.contains("delay[20000ns] q0_ro, q0_01, q0_12;"),
            "{text}"
        );
        for gate in [
            "defcal set_drive_frequency_12(float frequency) $0 { set_frequency(q0_12, frequency); }",
            "defcal x_12 $0 { play(q0_12, drag(0.35, 48ns, 6.0ns, 1.2e-10)); }",
            "defcal x90_12 $0 { play(q0_12, drag(0.175, 48ns, 6.0ns, 1.2e-10)); }",
            "defcal rxy_12(float theta, float phi) $0 {",
            "defcal rxy_motzoi_12(float theta, float phi, float motzoi) $0 {",
            "defcal x $0 { play(q0_01, drag(0.5, 56ns, 7.0ns, 0.0)); }",
        ] {
            assert!(text.contains(gate), "{gate}\n{text}");
        }
    }

    #[test]
    fn a_missing_value_is_named() {
        let mut record = get_record();
        record.remove("reset");

        let error = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap_err();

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

            let error = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap_err();

            assert!(error.message.contains(path), "{}", error.message);
        }
    }

    #[test]
    fn a_drag_pulse_shorter_than_8_ns_is_refused() {
        for path in [DRAG_DURATION, DRAG_DURATION_12] {
            let mut record = get_record();
            crate::state::set_value(&mut record, DRIVE_FREQUENCY, json!(4.8e9));
            crate::state::set_value(&mut record, DRIVE_FREQUENCY_12, json!(4.57e9));
            crate::state::set_value(&mut record, DRAG_DURATION, json!(28e-9));
            crate::state::set_value(&mut record, DRAG_DURATION_12, json!(28e-9));
            crate::state::set_value(&mut record, path, json!(4e-9));

            let error =
                get_device_file(&[("q06".to_string(), record.clone())], Readout::Iq).unwrap_err();

            assert!(error.message.contains(path), "{}", error.message);
            crate::state::set_value(&mut record, path, json!(8e-9));
            get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap();
        }
    }

    #[test]
    fn a_qubit_with_a_drive_frequency_has_the_gates_its_record_has_the_values_of() {
        let mut record = get_record();
        crate::state::set_value(&mut record, DRIVE_FREQUENCY, json!(4.8e9));
        crate::state::set_value(&mut record, DRAG_DURATION, json!(28e-9));

        let text = get_device_file(&[("q06".to_string(), record.clone())], Readout::Iq).unwrap();

        assert!(
            text.contains("@rfqontrol.port q06:mw\n    port q0_mw;"),
            "{text}"
        );
        assert!(
            text.contains("frame q0_01 = newframe(q0_mw, 4800000000.0, 0.0);"),
            "{text}"
        );
        assert!(text.contains("delay[20000ns] q0_ro, q0_01;"), "{text}");
        assert!(text.contains("drag(amplitude, 28ns, 3.5ns, 0.0)"), "{text}");
        assert!(!text.contains("defcal x "), "{text}");
        assert!(!text.contains("spectroscopy"), "{text}");

        crate::state::set_value(&mut record, PI_AMPLITUDE, json!(0.5));
        crate::state::set_value(&mut record, SPECTROSCOPY_DURATION, json!(3e-6));
        let text = get_device_file(&[("q06".to_string(), record.clone())], Readout::Iq).unwrap();

        assert!(
            text.contains("defcal x $0 { play(q0_01, drag(0.5, 28ns, 3.5ns, 0.0)); }"),
            "{text}"
        );
        assert!(
            text.contains("defcal x90 $0 { play(q0_01, drag(0.25, 28ns, 3.5ns, 0.0)); }"),
            "{text}"
        );
        assert!(
            text.contains(
                "defcal y $0 { shift_phase(q0_01, pi / 2); play(q0_01, drag(0.5, 28ns, 3.5ns, 0.0)); \
                 shift_phase(q0_01, -pi / 2); }"
            ),
            "{text}"
        );
        assert!(
            text.contains("defcal rxy_motzoi(float theta, float phi, float motzoi) $0 { shift_phase(q0_01, phi); play(q0_01, drag(0.5 * theta / pi, 28ns, 3.5ns, motzoi * 3.5e-9));"),
            "{text}"
        );
        assert!(
            text.contains("play(q0_01, constant(amplitude, 3000ns))"),
            "{text}"
        );
        // tergite-tuner's motzoi of -0.0538 at 44 ns is a beta of -2.96e-10 s.
        crate::state::set_value(&mut record, "rxy:motzoi", json!(-0.05384615));
        crate::state::set_value(&mut record, "rxy:duration", json!(44e-9));
        let text = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap();
        assert!(text.contains("drag(0.5, 44ns, 5.5ns, -2.961538"), "{text}");
    }

    #[test]
    fn a_pi_amplitude_of_0_or_below_and_a_pulse_of_no_length_or_of_a_second_are_refused() {
        let mut record = get_record();
        crate::state::set_value(&mut record, DRIVE_FREQUENCY, json!(4.8e9));
        crate::state::set_value(&mut record, DRAG_DURATION, json!(28e-9));
        for (path, value) in [
            (PI_AMPLITUDE, 0.0),
            (PI_AMPLITUDE, -0.4),
            (DRAG_DURATION, 0.0),
            (INTEGRATION_TIME, 1.0),
        ] {
            let mut record = record.clone();
            crate::state::set_value(&mut record, PI_AMPLITUDE, json!(0.5));
            crate::state::set_value(&mut record, path, json!(value));

            let error = get_device_file(&[("q06".to_string(), record)], Readout::Iq).unwrap_err();

            assert!(error.message.contains(path), "{}", error.message);
        }
    }
}
