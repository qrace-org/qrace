// This code is part of rfqontrol.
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
//
// Modified from tergite_twin/sequencer/timeline.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! What running a program does in real time.

/// The phase of an NCO is counted in these: a turn is this many, so that a frequency in quarter
/// hertz over a time in nanoseconds is a whole number of them.
pub(crate) const PHASE_UNITS_PER_TURN: i64 = 4_000_000_000;
/// The phase a program sets is in billionths of a turn.
pub(crate) const PHASE_UNITS_PER_STEP: i64 = 4;

/// The parameters the real-time pipeline plays with from `time` on, in ns.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Update {
    pub(crate) time: i64,
    /// Of each path, as a fraction of full scale.
    pub(crate) gains: [f64; 2],
    pub(crate) offsets: [f64; 2],
    /// In quarter hertz.
    pub(crate) nco_frequency: i64,
    /// What the NCO accumulated by `time`, in phase units within a turn.
    pub(crate) nco_phase: i64,
    /// What the program set on the NCO apart from that, in phase units within a turn.
    pub(crate) nco_offset: i64,
    pub(crate) markers: u32,
}

/// A pair of waveforms the sequencer starts playing at `time`: their indices, path 0 then 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Play {
    pub(crate) time: i64,
    pub(crate) waveforms: [u32; 2],
}

/// An acquisition the sequencer starts at `time` into a bin, with weights if it is weighed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Acquisition {
    pub(crate) time: i64,
    pub(crate) acquisition: u32,
    pub(crate) bin: u32,
    pub(crate) weights: Option<[u32; 2]>,
}

/// The counting of triggers on an input switched on or off at `time`, with the bin it counts
/// into.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TriggerSwitch {
    pub(crate) time: i64,
    pub(crate) acquisition: u32,
    pub(crate) bin: u32,
    pub(crate) is_enabled: bool,
}

/// What a run of a program did in real time, each list in the order of time, and when it
/// stopped.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct Timeline {
    pub(crate) updates: Vec<Update>,
    pub(crate) plays: Vec<Play>,
    pub(crate) acquisitions: Vec<Acquisition>,
    pub(crate) trigger_switches: Vec<TriggerSwitch>,
    pub(crate) duration: i64,
}
