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

//! A qubit's ports, frames and gates.

use std::fmt::Write;

use crate::Error;
use crate::state::{Record, get_number, get_value};

use super::Readout;
use super::duration::get_duration;

/// The fields the device file reads of each qubit.
const READOUT_FREQUENCY: &str = "clock_freqs:readout";
const PULSE_AMPLITUDE: &str = "measure:pulse_amp";
const PULSE_DURATION: &str = "measure:pulse_duration";
pub(super) const ACQUISITION_DELAY: &str = "measure:acq_delay";
pub(super) const INTEGRATION_TIME: &str = "measure:integration_time";
pub(super) const RESET_DURATION: &str = "reset:duration";
pub(super) const DRIVE_FREQUENCY: &str = "clock_freqs:f01";
pub(super) const SPECTROSCOPY_DURATION: &str = "spec:spec_duration";
pub(super) const DRAG_DURATION: &str = "rxy:duration";
const DRAG_BETA: &str = "rxy:motzoi";
pub(super) const PI_AMPLITUDE: &str = "rxy:amp180";
pub(super) const DRIVE_FREQUENCY_12: &str = "clock_freqs:f12";
pub(super) const DRAG_DURATION_12: &str = "r12:ef_duration";
pub(super) const DRAG_BETA_12: &str = "r12:ef_motzoi";
pub(super) const PI_AMPLITUDE_12: &str = "r12:ef_amp180";
pub(super) const BIT_FREQUENCY: &str = "extended_clock_freqs:readout_2state_opt";
pub(super) const BIT_AMPLITUDE: &str = "measure_2state_opt:pulse_amp";
pub(super) const BIT_ROTATION: &str = "measure_2state_opt:acq_rotation";
pub(super) const BIT_THRESHOLD: &str = "measure_2state_opt:acq_threshold";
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

/// A DRAG pulse is eight of its sigmas long, as qblox-scheduler's and rfqontrol's: `duration / (2 *
/// nr_sigma)`, with `nr_sigma` 4.
const SIGMAS_PER_DRAG: f64 = 8.0;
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

/// A transition a qubit is driven on: its frame, the suffix of its gates' names, and the fields of its drive.
struct Transition {
    frame: &'static str,
    suffix: &'static str,
    frequency: &'static str,
    duration: &'static str,
    motzoi: &'static str,
    amplitude: &'static str,
}

/// A qubit's readout as a bit: its frequency and amplitude, and the rotation, in degrees, and threshold that
/// tell 0 from 1.
pub(super) struct BitReadout {
    pub(super) frequency: f64,
    pub(super) amplitude: f64,
    pub(super) rotation: f64,
    pub(super) threshold: f64,
}

/// The qubit's readout as a bit, if `readout` asks for one and its record has every value of it.
pub(super) fn get_bit_readout(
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

pub(super) fn write_frames(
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

pub(super) fn write_calibrations(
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

/// The gates on one transition of the qubit: each that its record has the values of.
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
    let drag = get_drag(record, qubit, frame, transition)?;
    let _ = writeln!(
        text,
        "defcal drive{suffix}(float amplitude) ${index} {{ {} }}",
        drag.play("amplitude")
    );
    if get_value(record, transition.amplitude).is_some() {
        let amplitude = get_number(record, qubit, transition.amplitude)?;
        if !(amplitude > 0.0 && amplitude <= 1.0) {
            return Err(Error::invalid_input(format!(
                "{qubit} {} is {amplitude}: give one above 0 and at most full scale, 1",
                transition.amplitude
            )));
        }
        write_turns(text, index, suffix, &drag, amplitude);
    }
    Ok(())
}

/// A DRAG pulse of a transition: its frame, its duration, its sigma in ns and its beta in seconds.
struct Drag {
    frame: String,
    duration: String,
    sigma: f64,
    beta: f64,
}

impl Drag {
    /// The pulse of `amplitude`, as written.
    fn play(&self, amplitude: &str) -> String {
        let Self {
            frame,
            duration,
            sigma,
            beta,
        } = self;
        format!("play({frame}, drag({amplitude}, {duration}, {sigma:?}ns, {beta:?}));")
    }

    /// A turn about an axis at `phi` from x: the pulse played in a frame turned by `phi`, as
    /// qblox-scheduler's Rxy, its amplitude the pi pulse's times `theta / pi`.
    fn play_turned(&self, amplitude: &str, phi: &str, beta: &str) -> String {
        let Self {
            frame,
            duration,
            sigma,
            ..
        } = self;
        format!(
            "shift_phase({frame}, {phi}); \
             play({frame}, drag({amplitude}, {duration}, {sigma:?}ns, {beta})); \
             shift_phase({frame}, -{phi});"
        )
    }
}

fn get_drag(
    record: &Record,
    qubit: &str,
    frame: String,
    transition: &Transition,
) -> Result<Drag, Error> {
    let duration = get_duration(record, qubit, transition.duration)?;
    let sigma = get_number(record, qubit, transition.duration)? / SIGMAS_PER_DRAG;
    let motzoi = match get_value(record, transition.motzoi) {
        Some(_) => get_number(record, qubit, transition.motzoi)?,
        None => 0.0,
    };
    // tergite-tuner's motzoi is unitless; a DRAG pulse's beta is in seconds: motzoi times sigma.
    let beta = motzoi * sigma;
    let sigma = sigma * 1e9;
    Ok(Drag {
        frame,
        duration,
        sigma,
        beta,
    })
}

/// The gates of a calibrated pi pulse of `amplitude`: pi and pi-half turns about x and y, and about any axis.
fn write_turns(text: &mut String, index: usize, suffix: &str, drag: &Drag, amplitude: f64) {
    let _ = writeln!(
        text,
        "defcal x{suffix} ${index} {{ {} }}",
        drag.play(&format!("{amplitude:?}"))
    );
    let _ = writeln!(
        text,
        "defcal x90{suffix} ${index} {{ {} }}",
        drag.play(&format!("{:?}", amplitude / 2.0))
    );
    let (pi, half) = (format!("{amplitude:?}"), format!("{:?}", amplitude / 2.0));
    let scaled = format!("{amplitude:?} * theta / pi");
    let beta = format!("{:?}", drag.beta);
    let motzoi_beta = format!("motzoi * {:?}e-9", drag.sigma);
    let gates = [
        ("y", "", drag.play_turned(&pi, "pi / 2", &beta)),
        ("y90", "", drag.play_turned(&half, "pi / 2", &beta)),
        (
            "rxy",
            "(float theta, float phi)",
            drag.play_turned(&scaled, "phi", &beta),
        ),
        (
            "rxy_motzoi",
            "(float theta, float phi, float motzoi)",
            drag.play_turned(&scaled, "phi", &motzoi_beta),
        ),
    ];
    for (gate, parameters, body) in gates {
        let _ = writeln!(
            text,
            "defcal {gate}{suffix}{parameters} ${index} {{ {body} }}"
        );
    }
}
