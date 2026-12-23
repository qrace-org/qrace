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
//! A coupler's gates are on its control and target qubit, in that order.

use std::fmt::Write;

use crate::Error;
use crate::config::{CZ_MIXER_FREQUENCY, get_cz_mixer_frequency};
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

/// The fields the device file reads of each coupler: its CZ, a pulse on its flux line at a frequency, and the
/// turn of each qubit's phase that corrects the CZ's, in degrees.
const CZ_FREQUENCY: &str = "cz_pulse_frequency";
const CZ_AMPLITUDE: &str = "cz_pulse_amplitude";
const CZ_DURATION: &str = "cz_pulse_duration";
const CZ_PHASE_CONTROL: &str = "cz_dynamic_control";
const CZ_PHASE_TARGET: &str = "cz_dynamic_target";
/// Every value the device file reads of a coupler.
pub const COUPLER_FIELDS: [&str; 6] = [
    CZ_FREQUENCY,
    CZ_MIXER_FREQUENCY,
    CZ_AMPLITUDE,
    CZ_DURATION,
    CZ_PHASE_CONTROL,
    CZ_PHASE_TARGET,
];
/// A CZ's pulse rises and falls as a Gaussian of this sigma, in ns, over two sigmas each way, and is flat
/// between.
const CZ_SIGMA: f64 = 5.0;
/// The shortest CZ pulse, in ns: its rise and its fall.
pub const MIN_CZ: f64 = 4.0 * CZ_SIGMA;
/// The highest frequency a sequencer's oscillator plays, in Hz: the most of a CZ's flux pulse from a
/// baseband output.
const MAX_CZ_FREQUENCY: f64 = 500e6;
/// The largest turn of a qubit's frame a CZ takes, in degrees: a whole turn either way.
const MAX_CZ_PHASE: f64 = 360.0;

/// A coupler of the device file: its name, its record, and its control and target qubit's places among the
/// qubits.
#[derive(Debug, Clone, Copy)]
pub struct Coupler<'a> {
    pub name: &'a str,
    pub record: &'a Record,
    pub control: usize,
    pub target: usize,
}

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
    get_device_file_with(qubits, &[], readout)
}

/// The device file of `qubits` and of `couplers` between them.
pub fn get_device_file_with(
    qubits: &[(String, Record)],
    couplers: &[Coupler],
    readout: Readout,
) -> Result<String, Error> {
    let mut text = String::from("cal {\n");
    for (index, (qubit, record)) in qubits.iter().enumerate() {
        let bit = get_bit_readout(record, qubit, readout)?;
        write_frames(&mut text, index, qubit, record, bit.as_ref())?;
    }
    for (index, coupler) in couplers.iter().enumerate() {
        let mixer = get_cz_mixer_frequency(coupler.record, coupler.name)?;
        let frequency = match get_cz_frequency(coupler)? {
            Some(frequency) => get_cz_frame_frequency(mixer, frequency),
            // The compiler takes the sequencer's modulation from this, whatever a program sets later, so
            // behind a mixer it must be near the frequencies to come: where the qubits put the transition.
            None => mixer.map_or(0.0, |mixer| {
                mixer - get_cz_transition(coupler, qubits).unwrap_or(0.0)
            }),
        };
        let name = coupler.name;
        let _ = write!(
            text,
            "    @rfqontrol.port {name}:fl\n    port c{index}_fl;\n    \
             @rfqontrol.clock {name}.cz\n    frame c{index}_cz = newframe(c{index}_fl, {frequency:?}, 0.0);\n"
        );
    }
    text += "}\n";
    for (index, (qubit, record)) in qubits.iter().enumerate() {
        let bit = get_bit_readout(record, qubit, readout)?;
        write_calibrations(&mut text, index, qubit, record, bit.as_ref())?;
    }
    for (index, coupler) in couplers.iter().enumerate() {
        write_cz(&mut text, index, coupler, qubits)?;
    }
    Ok(text)
}

/// The frequency of a coupler's CZ frame for the coupler to see `frequency`: `frequency` itself, or, where
/// a mixer of a local oscillator at `mixer` brings the flux line's output down, what it brings down to it.
fn get_cz_frame_frequency(mixer: Option<f64>, frequency: f64) -> f64 {
    mixer.map_or(frequency, |mixer| mixer - frequency)
}

/// Where a coupler with no CZ frequency yet has its CZ, if its qubits have their frequencies: between |11>
/// and |20> of its control and target, or |02> where its `cz_phase_path` is `via_02`, around which
/// `cz_parametrization` sweeps.
fn get_cz_transition(coupler: &Coupler, qubits: &[(String, Record)]) -> Option<f64> {
    let via_02 =
        get_value(coupler.record, "cz_phase_path").and_then(|path| path.as_str()) == Some("via_02");
    let (excited, doubled) = match via_02 {
        true => (coupler.control, coupler.target),
        false => (coupler.target, coupler.control),
    };
    let get = |qubit: usize, field| get_value(&qubits.get(qubit)?.1, field)?.as_f64();
    Some((get(excited, DRIVE_FREQUENCY)? - get(doubled, DRIVE_FREQUENCY_12)?).abs())
}

/// A coupler's CZ frequency, if it has one, as the coupler sees it: above 0, and below its mixer's frequency
/// or, without one, at most what a sequencer plays.
fn get_cz_frequency(coupler: &Coupler) -> Result<Option<f64>, Error> {
    if get_value(coupler.record, CZ_FREQUENCY).is_none() {
        return Ok(None);
    }
    let frequency = get_number(coupler.record, coupler.name, CZ_FREQUENCY)?;
    let name = coupler.name;
    match get_cz_mixer_frequency(coupler.record, name)? {
        // What a sequencer reaches is then the mixer's frequency less this, from its module's local
        // oscillator, which the compiler checks.
        Some(mixer) if !(frequency > 0.0 && frequency < mixer) => {
            return Err(Error::invalid_input(format!(
                "{name} {CZ_FREQUENCY} is {frequency} Hz: give one above 0 and below \
                 {CZ_MIXER_FREQUENCY}, {mixer} Hz"
            )));
        }
        None if !(frequency > 0.0 && frequency <= MAX_CZ_FREQUENCY) => {
            return Err(Error::invalid_input(format!(
                "{name} {CZ_FREQUENCY} is {frequency} Hz: give one above 0 and at most \
                 {MAX_CZ_FREQUENCY} Hz, the highest a sequencer plays"
            )));
        }
        _ => {}
    }
    Ok(Some(frequency))
}

/// Writes a coupler's gates: `set_cz_frequency` and `cz_pulse`, of an amplitude and a duration at the
/// frequency, for the nodes, on its control and target in that order, and, once its record has them, `cz`, the
/// pulse of its record with each qubit's phase turned by its correction, on both orders, as a CZ is
/// symmetric. `cz` sets its frame's frequency, so that it plays at the CZ's whatever played on the frame
/// before.
fn write_cz(
    text: &mut String,
    index: usize,
    coupler: &Coupler,
    qubits: &[(String, Record)],
) -> Result<(), Error> {
    let Coupler {
        name,
        record,
        control,
        target,
    } = *coupler;
    if control == target || control >= qubits.len() || target >= qubits.len() {
        return Err(Error::invalid_input(format!(
            "{name}'s control and target qubit are not two qubits of the device file"
        )));
    }
    let qubits = format!("${control}, ${target}");
    let frame = format!("c{index}_cz");
    let pulse = |amplitude: &str, length: &str| {
        format!(
            "play({frame}, gaussian_square({amplitude}, {length}, {length} - {MIN_CZ:?}ns, {CZ_SIGMA:?}ns));"
        )
    };
    let mixer = get_cz_mixer_frequency(record, name)?;
    let played = mixer.map_or_else(
        || "frequency".to_string(),
        |mixer| format!("{mixer:?} - frequency"),
    );
    let _ = write!(
        text,
        "defcal set_cz_frequency(float frequency) {qubits} {{ set_frequency({frame}, {played}); }}\n\
         defcal cz_pulse(float amplitude, duration length) {qubits} {{ {} }}\n",
        pulse("amplitude", "length")
    );
    if [CZ_FREQUENCY, CZ_AMPLITUDE, CZ_DURATION]
        .iter()
        .any(|field| get_value(record, field).is_none())
    {
        return Ok(());
    }
    let amplitude = get_number(record, name, CZ_AMPLITUDE)?;
    if !(amplitude > 0.0 && amplitude <= 1.0) {
        return Err(Error::invalid_input(format!(
            "{name} {CZ_AMPLITUDE} is {amplitude}: give one above 0 and at most full scale, 1"
        )));
    }
    let duration = get_duration(record, name, CZ_DURATION)?;
    if get_number(record, name, CZ_DURATION)? * 1e9 < MIN_CZ {
        return Err(Error::invalid_input(format!(
            "{name} {CZ_DURATION} is shorter than a CZ's rise and fall, {MIN_CZ} ns"
        )));
    }
    let frequency = get_cz_frame_frequency(mixer, get_cz_frequency(coupler)?.unwrap_or_default());
    let mut body = format!(
        "set_frequency({frame}, {frequency:?}); {}",
        pulse(&format!("{amplitude:?}"), &duration)
    );
    for (field, qubit) in [(CZ_PHASE_CONTROL, control), (CZ_PHASE_TARGET, target)] {
        if get_value(record, field).is_some() {
            let degrees = get_number(record, name, field)?;
            if degrees.abs() > MAX_CZ_PHASE {
                return Err(Error::invalid_input(format!(
                    "{name} {field} is {degrees} degrees: give one within a turn, {MAX_CZ_PHASE}, either way"
                )));
            }
            let _ = write!(
                body,
                " shift_phase(q{qubit}_01, {:?});",
                degrees.to_radians()
            );
        }
    }
    for qubits in [qubits, format!("${target}, ${control}")] {
        let _ = writeln!(text, "defcal cz {qubits} {{ {body} }}");
    }
    Ok(())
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

    fn get_coupler_record(fields: serde_json::Value) -> Record {
        fields.as_object().unwrap().clone()
    }

    #[test]
    fn a_coupler_has_its_flux_port_and_cz_frame_and_its_gates_once_calibrated() {
        let qubits = [
            ("q06".to_string(), get_record()),
            ("q07".to_string(), get_record()),
        ];
        let uncalibrated = get_coupler_record(json!({"control_qubit": "q07"}));
        let coupler = Coupler {
            name: "q06_q07",
            record: &uncalibrated,
            control: 1,
            target: 0,
        };

        let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

        assert!(
            text.contains("@rfqontrol.port q06_q07:fl\n    port c0_fl;"),
            "{text}"
        );
        assert!(
            text.contains(
                "@rfqontrol.clock q06_q07.cz\n    frame c0_cz = newframe(c0_fl, 0.0, 0.0);"
            ),
            "{text}"
        );
        assert!(
            text.contains("defcal set_cz_frequency(float frequency) $1, $0 { set_frequency(c0_cz, frequency); }"),
            "{text}"
        );
        assert!(
            text.contains("defcal cz_pulse(float amplitude, duration length) $1, $0 { play(c0_cz, gaussian_square(amplitude, length, length - 20.0ns, 5.0ns)); }"),
            "{text}"
        );
        assert!(!text.contains("defcal cz $"), "{text}");

        let calibrated = get_coupler_record(json!({
            "cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 0.15, "cz_pulse_duration": 3.16e-7,
            "cz_dynamic_control": 90.0, "cz_dynamic_target": -180.0,
        }));
        let coupler = Coupler {
            record: &calibrated,
            ..coupler
        };

        let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

        assert!(text.contains("newframe(c0_fl, 83000000.0, 0.0)"), "{text}");
        let turns = format!(
            "shift_phase(q1_01, {:?}); shift_phase(q0_01, {:?});",
            90f64.to_radians(),
            (-180f64).to_radians()
        );
        assert!(
            text.contains(&format!("defcal cz $1, $0 {{ set_frequency(c0_cz, 83000000.0); play(c0_cz, gaussian_square(0.15, 316ns, 316ns - 20.0ns, 5.0ns)); {turns} }}")),
            "{text}"
        );
        assert!(
            text.contains(&format!("defcal cz $0, $1 {{ set_frequency(c0_cz, 83000000.0); play(c0_cz, gaussian_square(0.15, 316ns, 316ns - 20.0ns, 5.0ns)); {turns} }}")),
            "{text}"
        );
    }

    #[test]
    fn a_coupler_with_a_mixer_has_its_cz_frame_at_the_mixers_frequency_less_the_couplers() {
        let qubits = [
            ("q06".to_string(), get_record()),
            ("q07".to_string(), get_record()),
        ];
        let uncalibrated = get_coupler_record(json!({"cz_mixer_frequency": 4.4e9}));
        let coupler = Coupler {
            name: "q06_q07",
            record: &uncalibrated,
            control: 1,
            target: 0,
        };

        let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

        assert!(
            text.contains("newframe(c0_fl, 4400000000.0, 0.0)"),
            "{text}"
        );
        assert!(
            text.contains("defcal set_cz_frequency(float frequency) $1, $0 { set_frequency(c0_cz, 4400000000.0 - frequency); }"),
            "{text}"
        );

        // With the qubits' frequencies, the frame starts at the transition: here |11> to |20> of q07, the
        // control, then |02> of q06.
        let mut qubits_12 = qubits.clone();
        for ((_, record), (f01, f12)) in
            (qubits_12.iter_mut()).zip([(4.8e9, 4.55e9), (5.3e9, 5.05e9)])
        {
            crate::state::set_value(record, DRIVE_FREQUENCY, json!(f01));
            crate::state::set_value(record, DRIVE_FREQUENCY_12, json!(f12));
        }
        for (path, frame) in [("via_20", "4150000000.0"), ("via_02", "3650000000.0")] {
            let record =
                get_coupler_record(json!({"cz_mixer_frequency": 4.4e9, "cz_phase_path": path}));
            let coupler = Coupler {
                record: &record,
                ..coupler
            };
            let text = get_device_file_with(&qubits_12, &[coupler], Readout::Iq).unwrap();
            assert!(
                text.contains(&format!("newframe(c0_fl, {frame}, 0.0)")),
                "{path}: {text}"
            );
        }

        // Above what a sequencer plays, which a mixer's output is not held to.
        let calibrated = get_coupler_record(json!({
            "cz_mixer_frequency": 4.4e9, "cz_pulse_frequency": 6e8, "cz_pulse_amplitude": 0.15,
            "cz_pulse_duration": 3.16e-7,
        }));
        let coupler = Coupler {
            record: &calibrated,
            ..coupler
        };

        let text = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap();

        assert!(
            text.contains("newframe(c0_fl, 3800000000.0, 0.0)"),
            "{text}"
        );
        assert!(
            text.contains("defcal cz $1, $0 { set_frequency(c0_cz, 3800000000.0); play("),
            "{text}"
        );
    }

    #[test]
    fn a_cz_that_cannot_be_played_is_invalid_input() {
        let qubits = [
            ("q06".to_string(), get_record()),
            ("q07".to_string(), get_record()),
        ];
        let fields = [
            json!({"cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 1.5, "cz_pulse_duration": 3e-7}),
            json!({"cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 1e-8}),
            json!({"cz_pulse_frequency": -8.3e7, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 3e-7}),
            json!({"cz_pulse_frequency": 3e9, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 3e-7}),
            json!({"cz_pulse_frequency": 3e9}),
            json!({"cz_mixer_frequency": 4.4e9, "cz_pulse_frequency": 4.4e9}),
            json!({"cz_mixer_frequency": 4.4e9, "cz_pulse_frequency": -8.3e7}),
            json!({"cz_mixer_frequency": 0}),
            json!({"cz_pulse_frequency": 8.3e7, "cz_pulse_amplitude": 0.1, "cz_pulse_duration": 3e-7,
                   "cz_dynamic_control": 1e30}),
        ];
        for fields in fields {
            let record = get_coupler_record(fields);
            let coupler = Coupler {
                name: "c",
                record: &record,
                control: 1,
                target: 0,
            };
            let error = get_device_file_with(&qubits, &[coupler], Readout::Iq).unwrap_err();
            assert_eq!(error.kind, crate::ErrorKind::InvalidInput, "{error}");
        }
        let record = Record::new();
        let coupler = Coupler {
            name: "c",
            record: &record,
            control: 0,
            target: 0,
        };
        assert!(get_device_file_with(&qubits, &[coupler], Readout::Iq).is_err());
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
