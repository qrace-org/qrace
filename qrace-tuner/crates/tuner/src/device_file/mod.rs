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

mod coupler;
mod duration;
mod qubit;
#[cfg(test)]
mod tests;

use std::fmt::Write;

use crate::Error;
use crate::config::get_cz_mixer_frequency;
use crate::state::Record;

pub use self::coupler::{COUPLER_FIELDS, MIN_CZ};
use self::coupler::{get_cz_frame_frequency, get_cz_frequency, get_cz_transition, write_cz};
pub use self::qubit::FIELDS;
use self::qubit::{get_bit_readout, write_calibrations, write_frames};

/// What a node's program includes the device file as.
pub const FILE_NAME: &str = "device.inc";

/// A coupler of the device file: its name, its record, and its control and target qubit's places among the
/// qubits.
// `'a`: the name and record are borrowed from the session or the caller for as long as the file is written.
#[derive(Debug, Clone, Copy)]
pub struct Coupler<'a> {
    pub name: &'a str,
    pub record: &'a Record,
    pub control: usize,
    pub target: usize,
}

/// What `measure` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Readout {
    /// The integrated I and Q, as a node's program measures.
    Iq,
    /// A 0 or a 1 for a qubit whose two-state readout is calibrated, at its frequency and amplitude, turned
    /// and thresholded; I and Q for any other.
    Bits,
}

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
        write_cz_frame(&mut text, index, coupler, qubits)?;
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

/// Declares a coupler's flux port and the frame its CZ plays in, at the frequency the frame starts at.
fn write_cz_frame(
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
    // Writing into a `String` cannot fail, so the result is dropped.
    let _ = write!(
        text,
        "    @rfqontrol.port {name}:fl\n    port c{index}_fl;\n    \
         @rfqontrol.clock {name}.cz\n    frame c{index}_cz = newframe(c{index}_fl, {frequency:?}, 0.0);\n"
    );
    Ok(())
}
