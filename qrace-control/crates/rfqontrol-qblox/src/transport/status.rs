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

//! What a sequencer reports about itself.

use rfqontrol_error::{Error, ErrorKind, Result};
use serde::Serialize;

const FIELD_SEPARATOR: char = ';';
const FLAG_SEPARATOR: char = ',';
/// Status and state, then the three flag lists and the log.
const FIELD_COUNT_WITH_FLAGS: usize = 6;

/// A sequencer's answer to `STATE?`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SequencerStatus {
    pub status: SequencerStatuses,
    pub state: SequencerStates,
    /// Zero on firmware that reports none.
    pub exit_code: i32,
    pub info_flags: Vec<String>,
    pub warn_flags: Vec<String>,
    pub err_flags: Vec<String>,
    pub log: String,
}

/// How bad a sequencer's flags are, as qblox-instruments names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SequencerStatuses {
    Okay,
    Warning,
    Error,
}

/// Where a sequencer is in a run, as qblox-instruments names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum SequencerStates {
    Idle,
    Armed,
    Running,
    /// The program has ended; the real-time part is still finishing.
    Q1Stopped,
    Stopped,
}

/// Whether a sequencer in `state` is still running its program.
pub fn is_running(state: SequencerStates) -> bool {
    matches!(state, SequencerStates::Running | SequencerStates::Q1Stopped)
}

/// Reads `STATUS;STATE[;exit code];info,;warnings,;errors,;log`.
pub(crate) fn parse_sequencer_status(text: &str) -> Result<SequencerStatus> {
    let fields: Vec<&str> = text.trim().split(FIELD_SEPARATOR).collect();
    if fields.len() < 2 {
        return Err(get_parse_error(text));
    }
    let has_exit_code = fields.len() > FIELD_COUNT_WITH_FLAGS;
    let flags_start = if has_exit_code { 3 } else { 2 };
    let exit_code = if has_exit_code {
        fields[2]
            .trim()
            .parse()
            .map_err(|_| get_parse_error(text))?
    } else {
        0
    };

    Ok(SequencerStatus {
        status: parse_status(fields[0]).ok_or_else(|| get_parse_error(text))?,
        state: parse_state(fields[1]).ok_or_else(|| get_parse_error(text))?,
        exit_code,
        info_flags: get_flags(&fields, flags_start),
        warn_flags: get_flags(&fields, flags_start + 1),
        err_flags: get_flags(&fields, flags_start + 2),
        log: fields
            .get(flags_start + 3)
            .map(|log| log.trim().to_owned())
            .unwrap_or_default(),
    })
}

fn parse_status(field: &str) -> Option<SequencerStatuses> {
    match get_name(field).as_str() {
        "OKAY" => Some(SequencerStatuses::Okay),
        "WARNING" => Some(SequencerStatuses::Warning),
        "ERROR" => Some(SequencerStatuses::Error),
        _ => None,
    }
}

fn parse_state(field: &str) -> Option<SequencerStates> {
    match get_name(field).as_str() {
        "IDLE" => Some(SequencerStates::Idle),
        "ARMED" => Some(SequencerStates::Armed),
        "RUNNING" => Some(SequencerStates::Running),
        "Q1_STOPPED" => Some(SequencerStates::Q1Stopped),
        "STOPPED" => Some(SequencerStates::Stopped),
        _ => None,
    }
}

fn get_flags(fields: &[&str], index: usize) -> Vec<String> {
    fields
        .get(index)
        .map(|flags| {
            flags
                .split(FLAG_SEPARATOR)
                .map(get_name)
                .filter(|flag| !flag.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Firmware versions differ in whether a name's words are joined by spaces, dashes or underscores.
fn get_name(field: &str) -> String {
    field.trim().replace([' ', '-'], "_").to_ascii_uppercase()
}

fn get_parse_error(text: &str) -> Error {
    Error::new(
        ErrorKind::Protocol,
        format!("'{text}' is not a sequencer status"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_idle_sequencer_has_no_flags() {
        let status = parse_sequencer_status("OKAY;IDLE;;;;").unwrap();

        assert_eq!(status.status, SequencerStatuses::Okay);
        assert_eq!(status.state, SequencerStates::Idle);
        assert_eq!(status.exit_code, 0);
        assert!(status.info_flags.is_empty() && status.warn_flags.is_empty());
        assert!(status.err_flags.is_empty() && status.log.is_empty());
    }

    #[test]
    fn flags_are_read_from_their_own_lists() {
        let status = parse_sequencer_status(
            "ERROR;STOPPED;ACQ_BINNING_DONE,ACQ SCOPE DONE PATH 0,;FORCED-STOP,;SEQUENCE PROCESSOR Q1 ILLEGAL INSTRUCTION,;",
        )
        .unwrap();

        assert_eq!(status.status, SequencerStatuses::Error);
        assert_eq!(status.state, SequencerStates::Stopped);
        assert_eq!(
            status.info_flags,
            ["ACQ_BINNING_DONE", "ACQ_SCOPE_DONE_PATH_0"]
        );
        assert_eq!(status.warn_flags, ["FORCED_STOP"]);
        assert_eq!(
            status.err_flags,
            ["SEQUENCE_PROCESSOR_Q1_ILLEGAL_INSTRUCTION"]
        );
    }

    #[test]
    fn an_exit_code_comes_before_the_flags() {
        let status = parse_sequencer_status("OKAY;STOPPED;3;ACQ_BINNING_DONE,;;;done").unwrap();

        assert_eq!(status.exit_code, 3);
        assert_eq!(status.info_flags, ["ACQ_BINNING_DONE"]);
        assert_eq!(status.log, "done");
    }

    #[test]
    fn q1_stopped_is_still_running() {
        let status = parse_sequencer_status("OKAY;Q1 STOPPED;;;;").unwrap();

        assert_eq!(status.state, SequencerStates::Q1Stopped);
        assert!(is_running(status.state));
        assert!(!is_running(SequencerStates::Stopped));
    }

    #[test]
    fn a_status_serializes_with_the_names_a_cluster_uses() {
        let status = parse_sequencer_status("OKAY;Q1 STOPPED;;;;").unwrap();

        let json = serde_json::to_value(&status).unwrap();

        assert_eq!(json["status"], "OKAY");
        assert_eq!(json["state"], "Q1_STOPPED");
        assert_eq!(json["info_flags"], serde_json::json!([]));
    }

    #[test]
    fn an_unknown_state_is_a_protocol_error() {
        for text in ["OKAY;FLYING;;;;", "0", ""] {
            assert_eq!(
                parse_sequencer_status(text).unwrap_err().kind,
                ErrorKind::Protocol
            );
        }
    }
}
