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

//! What a schedule leaves for compiling it for a device to work out: how long a delay with a
//! stretch in it is, and a phase that depends on what gates of the device shift a clock by.
//! These are extensions of qrace-control; qblox-scheduler has none of them, and a timed schedule
//! has none left.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// An operation that compiling for a device resolves.
///
/// Durations are seconds and phases degrees, as in a
/// [`PulseOperation`](crate::schedule::PulseOperation).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "name", deny_unknown_fields)]
pub enum DeferredOperation {
    /// A wait of `duration` seconds and of each stretch times its factor. The stretches are
    /// solved so that the line it is in, what is placed one after another between two
    /// [`Synchronize`]s, lasts until the second of them, or until the end of the schedule.
    /// One with no stretches holds its line to that too.
    ///
    /// [`Synchronize`]: DeferredOperation::Synchronize
    StretchDelay {
        duration: f64,
        /// By the name of each stretch, how many times it is waited.
        #[serde(default)]
        stretches: BTreeMap<String, f64>,
    },
    /// A point where lines meet, such as a `barrier`: it lasts no time and plays nothing,
    /// and the lines with a stretch before it end at it.
    Synchronize {},
    /// Keeps the phase a clock has at this point, from 0 to 360 degrees, under a name.
    ReadClockPhase { clock: String, reading: String },
    /// Shifts the phase of a clock by `phase_shift` and by each reading times its factor.
    ShiftClockPhaseByReadings {
        clock: String,
        #[serde(default)]
        phase_shift: f64,
        readings: BTreeMap<String, f64>,
    },
    /// Sets the phase of a clock to `phase` and each reading times its factor, as a
    /// [`SetClockPhase`](crate::schedule::PulseOperation::SetClockPhase) does.
    SetClockPhaseByReadings {
        clock: String,
        #[serde(default)]
        phase: f64,
        readings: BTreeMap<String, f64>,
    },
}

/// The names of the [`DeferredOperation`]s in a schedule.
pub(crate) const DEFERRED_NAMES: &[&str] = &[
    "StretchDelay",
    "Synchronize",
    "ReadClockPhase",
    "ShiftClockPhaseByReadings",
    "SetClockPhaseByReadings",
];

impl DeferredOperation {
    /// The clock the operation is on, if it has one.
    pub fn get_clock(&self) -> Option<&str> {
        match self {
            Self::ReadClockPhase { clock, .. }
            | Self::ShiftClockPhaseByReadings { clock, .. }
            | Self::SetClockPhaseByReadings { clock, .. } => Some(clock),
            Self::StretchDelay { .. } | Self::Synchronize {} => None,
        }
    }

    /// What is wrong with the operation, as the end of a sentence that starts with what it is.
    pub(crate) fn check(&self) -> Result<(), String> {
        match self {
            Self::StretchDelay {
                duration,
                stretches,
            } => {
                check_terms(*duration, stretches)?;
                if stretches.is_empty() && *duration < 0.0 {
                    return Err(format!(
                        "is a StretchDelay with no stretches that lasts {duration} s"
                    ));
                }
                Ok(())
            }
            Self::Synchronize {} => Ok(()),
            Self::ReadClockPhase { clock, reading } => {
                check_is_named("clock", clock)?;
                check_is_named("reading", reading)
            }
            Self::ShiftClockPhaseByReadings {
                clock,
                phase_shift: phase,
                readings,
            }
            | Self::SetClockPhaseByReadings {
                clock,
                phase,
                readings,
            } => {
                check_is_named("clock", clock)?;
                check_terms(*phase, readings)
            }
        }
    }
}

/// Checks that the name of a `what` is not empty.
fn check_is_named(what: &str, name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(format!("has an empty {what}"));
    }
    Ok(())
}

/// Checks a value and the factors added to it, and the names they are factors of.
fn check_terms(value: f64, terms: &BTreeMap<String, f64>) -> Result<(), String> {
    if !value.is_finite() || terms.values().any(|factor| !factor.is_finite()) {
        return Err("has a value or a factor that is not a number".to_owned());
    }
    for name in terms.keys() {
        check_is_named("name", name)?;
    }
    Ok(())
}
