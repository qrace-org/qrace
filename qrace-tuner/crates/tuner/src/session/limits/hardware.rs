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

//! Refusing, for a session with limits, the corrections of the hardware configuration that change what a program
//! plays. They are made as it is turned into instructions, which is after it is checked.

use std::collections::BTreeMap;

use qrace_control::qblox::{HardwareOptions, SequencerOptions};

use crate::Error;
use crate::config::SessionConfig;
use crate::limits::Limits;

/// That what a program plays is what was checked, where the session has limits.
pub(in crate::session) fn check_hardware(config: &SessionConfig) -> Result<(), Error> {
    let Some(limits) = &config.limits else {
        return Ok(());
    };
    let options = &config.hardware.hardware_options;
    let refused = [
        ("crosstalk", !options.crosstalk.is_empty()),
        (
            "distortion_corrections",
            !options.distortion_corrections.is_empty(),
        ),
        (
            "init_offset_awg_path_I or init_offset_awg_path_Q",
            options.sequencer_options.values().any(has_offset),
        ),
        (
            "latency_corrections that differ on one port",
            has_shifted_port(limits, options),
        ),
    ];
    for (name, is_set) in refused {
        if is_set {
            return Err(Error::invalid_input(format!(
                "the hardware configuration has {name}, which a session with limits may not have: it changes what a \
                 program plays after that is checked"
            )));
        }
    }
    Ok(())
}

/// Whether the sequencer plays something while no pulse does.
fn has_offset(options: &SequencerOptions) -> bool {
    let offsets = [
        options.init_offset_awg_path_i,
        options.init_offset_awg_path_q,
    ];
    offsets.into_iter().flatten().any(|offset| offset != 0.0)
}

/// Whether two frames of a port are delayed by different times, so that pulses one after the other could overlap.
fn has_shifted_port(limits: &Limits, options: &HardwareOptions) -> bool {
    let mut delays: BTreeMap<&str, f64> = BTreeMap::new();
    // No other frame may be used.
    for frame in limits.frequencies.keys() {
        let port = frame.split('-').next().unwrap_or_default();
        let delay = options
            .latency_corrections
            .get(frame)
            .copied()
            .unwrap_or(0.0);
        if *delays.entry(port).or_insert(delay) != delay {
            return true;
        }
    }
    false
}
