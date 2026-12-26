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

//! A coupler's gates: its CZ, a pulse on its flux line.

use std::fmt::Write;

use crate::Error;
use crate::config::{CZ_MIXER_FREQUENCY, get_cz_mixer_frequency};
use crate::state::{Record, get_number, get_value};

use super::Coupler;
use super::duration::{NANOSECONDS, get_duration};
use super::qubit::{DRIVE_FREQUENCY, DRIVE_FREQUENCY_12};

/// The fields the device file reads of each coupler: its CZ, a pulse on its flux line at a frequency, and the
/// turn of each qubit's phase that corrects the CZ's, in degrees.
const CZ_FREQUENCY: &str = "cz_pulse_frequency";
const CZ_AMPLITUDE: &str = "cz_pulse_amplitude";
const CZ_DURATION: &str = "cz_pulse_duration";
const CZ_PHASE_CONTROL: &str = "cz_dynamic_control";
const CZ_PHASE_TARGET: &str = "cz_dynamic_target";
/// A coupler's field of the path its CZ takes, and the value that takes it through |02>.
const CZ_PHASE_PATH: &str = "cz_phase_path";
const VIA_02: &str = "via_02";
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

/// Declares a coupler's flux port and the frame its CZ plays in, at the frequency the frame starts at.
pub(super) fn write_cz_frame(
    text: &mut String,
    index: usize,
    coupler: &Coupler,
    qubits: &[(String, Record)],
) -> Result<(), Error> {
    let mixer = get_cz_mixer_frequency(coupler.record, coupler.name)?;
    let frequency = match get_cz_frequency(coupler)? {
        Some(frequency) => get_cz_frame_frequency(mixer, frequency),
        // The compiler takes the sequencer's modulation from this, whatever a program sets later, so behind a
        // mixer it must be near the frequencies to come: where the qubits put the transition.
        None => match mixer {
            Some(mixer) => mixer - get_cz_transition(coupler, qubits).unwrap_or(0.0),
            None => 0.0,
        },
    };
    let name = coupler.name;
    let _ = write!(
        text,
        "    @rfqontrol.port {name}:fl\n    port c{index}_fl;\n    \
         @rfqontrol.clock {name}.cz\n    frame c{index}_cz = newframe(c{index}_fl, {frequency:?}, 0.0);\n"
    );
    Ok(())
}

/// Writes a coupler's gates: those that set its CZ's frequency and play its pulse, and, once it is
/// calibrated, `cz` on its qubits in either order.
pub(super) fn write_cz(
    text: &mut String,
    index: usize,
    coupler: &Coupler,
    qubits: &[(String, Record)],
) -> Result<(), Error> {
    check_places(coupler, qubits.len())?;
    let Coupler {
        name,
        record,
        control,
        target,
    } = *coupler;
    let pair = format!("${control}, ${target}");
    let frame = format!("c{index}_cz");
    let mixer = get_cz_mixer_frequency(record, name)?;
    write_cz_primitives(text, &pair, &frame, mixer);
    let is_calibrated = [CZ_FREQUENCY, CZ_AMPLITUDE, CZ_DURATION]
        .iter()
        .all(|field| get_value(record, field).is_some());
    if !is_calibrated {
        return Ok(());
    }
    let body = get_cz_body(coupler, &frame, mixer)?;
    for qubits in [pair, format!("${target}, ${control}")] {
        let _ = writeln!(text, "defcal cz {qubits} {{ {body} }}");
    }
    Ok(())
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

/// The frequency of a coupler's CZ frame for the coupler to see `frequency`: `frequency` itself, or, where
/// a mixer of a local oscillator at `mixer` brings the flux line's output down, what it brings down to it.
fn get_cz_frame_frequency(mixer: Option<f64>, frequency: f64) -> f64 {
    match mixer {
        Some(mixer) => mixer - frequency,
        None => frequency,
    }
}

/// Where a coupler with no CZ frequency yet has its CZ, if its qubits have their frequencies: between |11>
/// and |20> of its control and target, or |02> where its `cz_phase_path` is `via_02`, around which
/// `cz_parametrization` sweeps.
fn get_cz_transition(coupler: &Coupler, qubits: &[(String, Record)]) -> Option<f64> {
    let is_via_02 = match get_value(coupler.record, CZ_PHASE_PATH) {
        Some(path) => path.as_str() == Some(VIA_02),
        None => false,
    };
    let (excited, doubled) = if is_via_02 {
        (coupler.control, coupler.target)
    } else {
        (coupler.target, coupler.control)
    };
    // `?` gives `None` at once where a qubit or its frequency is missing.
    let single = get_value(&qubits.get(excited)?.1, DRIVE_FREQUENCY)?.as_f64()?;
    let second = get_value(&qubits.get(doubled)?.1, DRIVE_FREQUENCY_12)?.as_f64()?;
    Some((single - second).abs())
}

/// That the coupler's control and target are two qubits of the `count` of the file.
fn check_places(coupler: &Coupler, count: usize) -> Result<(), Error> {
    let Coupler {
        name,
        control,
        target,
        ..
    } = *coupler;
    if control == target || control >= count || target >= count {
        return Err(Error::invalid_input(format!(
            "{name}'s control and target qubit are not two qubits of the device file"
        )));
    }
    Ok(())
}

/// Writes the gates a node sweeps a CZ by: one that sets its frequency, and one that plays its pulse.
fn write_cz_primitives(text: &mut String, pair: &str, frame: &str, mixer: Option<f64>) {
    let played = match mixer {
        Some(mixer) => format!("{mixer:?} - frequency"),
        None => "frequency".to_string(),
    };
    let _ = write!(
        text,
        "defcal set_cz_frequency(float frequency) {pair} {{ set_frequency({frame}, {played}); }}\n\
         defcal cz_pulse(float amplitude, duration length) {pair} {{ {} }}\n",
        get_pulse(frame, "amplitude", "length")
    );
}

/// What `cz` does: its frame set to the CZ's frequency, the pulse of the record, and each qubit's frame turned
/// by its correction.
fn get_cz_body(coupler: &Coupler, frame: &str, mixer: Option<f64>) -> Result<String, Error> {
    let amplitude = get_amplitude(coupler)?;
    let duration = get_length(coupler)?;
    let frequency = get_cz_frame_frequency(mixer, get_cz_frequency(coupler)?.unwrap_or_default());
    let mut body = format!(
        "set_frequency({frame}, {frequency:?}); {}",
        get_pulse(frame, &format!("{amplitude:?}"), &duration)
    );
    write_corrections(&mut body, coupler)?;
    Ok(body)
}

/// The amplitude of the coupler's CZ, above 0 and at most full scale.
fn get_amplitude(coupler: &Coupler) -> Result<f64, Error> {
    let name = coupler.name;
    let amplitude = get_number(coupler.record, name, CZ_AMPLITUDE)?;
    if !(amplitude > 0.0 && amplitude <= 1.0) {
        return Err(Error::invalid_input(format!(
            "{name} {CZ_AMPLITUDE} is {amplitude}: give one above 0 and at most full scale, 1"
        )));
    }
    Ok(amplitude)
}

/// The duration of the coupler's CZ as written, no shorter than its rise and fall.
fn get_length(coupler: &Coupler) -> Result<String, Error> {
    let name = coupler.name;
    let duration = get_duration(coupler.record, name, CZ_DURATION)?;
    if get_number(coupler.record, name, CZ_DURATION)? * NANOSECONDS < MIN_CZ {
        return Err(Error::invalid_input(format!(
            "{name} {CZ_DURATION} is shorter than a CZ's rise and fall, {MIN_CZ} ns"
        )));
    }
    Ok(duration)
}

/// Appends to `body` the turn of each qubit's phase that the coupler has a correction for.
fn write_corrections(body: &mut String, coupler: &Coupler) -> Result<(), Error> {
    let Coupler {
        name,
        record,
        control,
        target,
    } = *coupler;
    for (field, qubit) in [(CZ_PHASE_CONTROL, control), (CZ_PHASE_TARGET, target)] {
        if get_value(record, field).is_none() {
            continue;
        }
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
    Ok(())
}

/// A flux pulse in `frame`, its rise and fall of [`CZ_SIGMA`] and flat between.
fn get_pulse(frame: &str, amplitude: &str, length: &str) -> String {
    format!(
        "play({frame}, gaussian_square({amplitude}, {length}, {length} - {MIN_CZ:?}ns, {CZ_SIGMA:?}ns));"
    )
}
