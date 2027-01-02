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

//! How far a session may go: the largest pulses, sweeps and currents, and how far a frame moves.

use std::collections::BTreeMap;
use std::fmt;
use std::path::Path;

use serde::de::Error as _;
use serde::{Deserialize, Deserializer, Serialize};

use crate::Error;
use crate::config::{Format, parse, read};

/// The limits of a session. What is beyond one is refused before it is played or set.
///
/// Every limit is given, as one that is left out would hold nothing back. A kind of frame that `max_amplitude` or
/// an energy leaves out may not be played at all.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Limits {
    /// The largest magnitude of a pulse's samples, as a part of full scale.
    #[serde(deserialize_with = "read_limits_by_kind")]
    pub max_amplitude: BTreeMap<FrameKind, f64>,
    /// How far, in Hz, a frame may be from its frequency in `frequencies`.
    #[serde(deserialize_with = "read_limit")]
    pub max_frequency_offset: f64,
    /// The energy on one port in a repetition of a program: the sum of its samples' squared magnitudes, times
    /// the nanosecond that each lasts, in seconds of full scale.
    #[serde(deserialize_with = "read_limits_by_kind")]
    pub max_energy_per_shot: BTreeMap<FrameKind, f64>,
    /// The same over all repetitions of all programs of one run of a node.
    #[serde(deserialize_with = "read_limits_by_kind")]
    pub max_energy_per_run: BTreeMap<FrameKind, f64>,
    /// How long, in seconds, a repetition of a program lasts, with its resets and other delays.
    #[serde(deserialize_with = "read_limit")]
    pub max_pulse_duration: f64,
    /// The samples of one pulse, one each nanosecond.
    pub max_samples_per_waveform: u64,
    /// How long, in seconds, one capture lasts.
    #[serde(deserialize_with = "read_limit")]
    pub max_capture_duration: f64,
    /// The repetitions of a program.
    pub max_repetitions: u64,
    /// The points a node sweeps of a qubit or a coupler: those of each sweep multiplied, its currents too.
    pub max_points: u64,
    /// How long, in seconds, the programs of one run of a node play, all together.
    #[serde(deserialize_with = "read_limit")]
    pub max_run_duration: f64,
    /// The largest current of a coupler, in A, either way.
    #[serde(deserialize_with = "read_limit")]
    pub max_current: f64,
    /// The frequency, in Hz, that each frame is measured from, by its port and clock as the hardware
    /// configuration names them, such as `q06:mw-q06.01`. A frame that is not here may not be used.
    #[serde(deserialize_with = "read_frequencies")]
    pub frequencies: BTreeMap<String, f64>,
}

/// What a frame is for, as its port says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FrameKind {
    /// A qubit's drive, on a port `<qubit>:mw`.
    Drive,
    /// A qubit's readout, on a port `<qubit>:res`.
    Readout,
    /// A coupler's flux, on a port `<coupler>:fl`.
    Coupler,
}

impl Limits {
    /// The limits from text of `format`.
    pub fn parse(text: &str, format: Format) -> Result<Self, Error> {
        parse(text, format, "the limits")
    }

    /// Reads a file of JSON or TOML, by its extension.
    pub fn read(path: &Path) -> Result<Self, Error> {
        read(path, "the limits")
    }
}

impl FrameKind {
    /// The kind of the frames on `port`, if it is one of a qubit's or a coupler's.
    pub fn from_port(port: &str) -> Option<Self> {
        let (_, line) = port.split_once(':')?;
        match line {
            "mw" => Some(Self::Drive),
            "res" => Some(Self::Readout),
            "fl" => Some(Self::Coupler),
            _ => None,
        }
    }
}

impl fmt::Display for FrameKind {
    /// The name that the limits have it under.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Drive => "drive",
            Self::Readout => "readout",
            Self::Coupler => "coupler",
        })
    }
}

/// Reads a limit: a finite number of 0 or more.
// `D` is whichever format is read, and `'de` how long its text lives; serde's readers are all written so.
fn read_limit<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
    let limit = f64::deserialize(deserializer)?;
    check_limit::<D>(limit)?;
    Ok(limit)
}

/// Reads a limit for each kind of frame named.
fn read_limits_by_kind<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<FrameKind, f64>, D::Error> {
    let limits = BTreeMap::deserialize(deserializer)?;
    for limit in limits.values() {
        check_limit::<D>(*limit)?;
    }
    Ok(limits)
}

/// Reads a frequency for each port and clock named.
fn read_frequencies<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<BTreeMap<String, f64>, D::Error> {
    let frequencies = BTreeMap::deserialize(deserializer)?;
    for frequency in frequencies.values() {
        check_limit::<D>(*frequency)?;
    }
    Ok(frequencies)
}

/// That a number is finite and not negative.
fn check_limit<'de, D: Deserializer<'de>>(limit: f64) -> Result<(), D::Error> {
    if limit.is_finite() && limit >= 0.0 {
        return Ok(());
    }
    Err(D::Error::custom(format!(
        "{limit} is not a finite number of 0 or more"
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ErrorKind;

    const LIMITS: &str = r#"
        max_amplitude = { drive = 0.5, readout = 0.3 }
        max_frequency_offset = 20e6
        max_energy_per_shot = { drive = 1e-8, readout = 1e-7 }
        max_energy_per_run = { drive = 1e-4, readout = 1e-3 }
        max_pulse_duration = 50e-6
        max_samples_per_waveform = 16384
        max_capture_duration = 16e-6
        max_repetitions = 1000
        max_points = 100
        max_run_duration = 60
        max_current = 1e-3
        [frequencies]
        "q06:mw-q06.01" = 4.1e9
    "#;

    #[test]
    fn limits_are_read_and_written_alike() {
        let limits = Limits::parse(LIMITS, Format::Toml).unwrap();

        assert_eq!(limits.max_amplitude[&FrameKind::Readout], 0.3);
        assert_eq!(limits.max_samples_per_waveform, 16384);
        assert_eq!(limits.frequencies["q06:mw-q06.01"], 4.1e9);
        let text = serde_json::to_string(&limits).unwrap();
        assert_eq!(Limits::parse(&text, Format::Json).unwrap(), limits);
    }

    #[test]
    fn a_limit_that_is_missing_unknown_or_no_limit_is_refused() {
        let cases = [
            ("max_points = 100", "", "max_points"),
            ("max_points = 100", "max_points = -1", "-1"),
            ("max_current = 1e-3", "max_currents = 1e-3", "max_currents"),
            ("max_current = 1e-3", "max_current = inf", "finite"),
            ("max_run_duration = 60", "max_run_duration = nan", "finite"),
            ("drive = 0.5", "drive = -0.5", "-0.5"),
            ("drive = 0.5", "flux = 0.5", "flux"),
            ("4.1e9", "-4.1e9", "finite"),
        ];
        for (from, to, expected) in cases {
            let text = LIMITS.replace(from, to);

            let error = Limits::parse(&text, Format::Toml).unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
            assert!(error.message.contains(expected), "{to}: {error}");
        }
    }
}
