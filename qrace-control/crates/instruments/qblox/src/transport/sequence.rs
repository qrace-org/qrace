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

//! A sequencer's sequence: its Q1ASM program and the data the program refers to.

use std::collections::BTreeMap;

use qrace_control_error::{Error, ErrorKind, Result};
use serde::{Deserialize, Serialize};

/// The longest program, in bytes, a cluster accepts.
const MAX_PROGRAM_LENGTH: usize = 10 * (128 * 1024 * 8 + 1024);
const COMMENT_START: char = '#';
/// A name is sent inside double quotes, as one of several comma-separated arguments.
const CHARACTERS_NOT_IN_NAMES: [char; 2] = ['"', ','];

/// What one sequencer runs, in the layout of qblox-instruments' sequence files.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Sequence {
    /// Q1ASM source.
    pub program: String,
    #[serde(default)]
    pub waveforms: BTreeMap<String, Waveform>,
    #[serde(default)]
    pub weights: BTreeMap<String, Waveform>,
    #[serde(default)]
    pub acquisitions: BTreeMap<String, AcquisitionSpec>,
}

impl Sequence {
    /// Refuses a sequence that no module could take: a program that is not ASCII or too long, a
    /// name a cluster cannot hold, a sample that is not a number from -1 to 1.
    pub fn check(&self) -> Result<()> {
        get_clean_program(&self.program)?;
        check_waveforms("waveform", &self.waveforms)?;
        check_waveforms("weight", &self.weights)?;
        for name in self.acquisitions.keys() {
            check_name(name)?;
        }
        Ok(())
    }
}

/// Samples a program plays, or integrates an input against.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Waveform {
    /// Each between -1 and 1.
    pub data: Vec<f64>,
    /// The number the program refers to it by; the cluster picks one if there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
}

impl Waveform {
    /// Refuses a sample that is not a number from -1 to 1. `owner` names the waveform.
    pub fn check(&self, owner: &str) -> Result<()> {
        let outside = (self.data.iter()).find(|sample| !(-1.0..=1.0).contains(*sample));
        if let Some(sample) = outside {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!("{owner} has a sample of {sample}, outside -1 to 1"),
            ));
        }
        Ok(())
    }
}

/// Room for what a program acquires.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct AcquisitionSpec {
    pub num_bins: u32,
    /// The number the program refers to it by; the cluster picks one if there is none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index: Option<u32>,
}

/// The program as it is sent: no comments, no blank lines, single spaces.
pub(crate) fn get_clean_program(program: &str) -> Result<String> {
    if !program.is_ascii() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            "a Q1ASM program holds ASCII characters only",
        ));
    }
    let lines: Vec<String> = program
        .lines()
        .map(get_clean_line)
        .filter(|line| !line.is_empty())
        .collect();
    let clean_program = lines.join("\n");
    if clean_program.len() > MAX_PROGRAM_LENGTH {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the program is {} bytes long; a cluster accepts at most {MAX_PROGRAM_LENGTH}",
                clean_program.len()
            ),
        ));
    }
    Ok(clean_program)
}

/// The samples as a cluster stores them: 32-bit floats, least significant byte first.
pub(crate) fn get_sample_bytes(data: &[f64]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(data.len() * size_of::<f32>());
    for sample in data {
        // The cluster's samples are 32-bit, so the precision lost here is lost anyway.
        let sample = *sample as f32;
        bytes.extend_from_slice(&sample.to_le_bytes());
    }
    bytes
}

pub(crate) fn check_name(name: &str) -> Result<()> {
    let is_named = !name.is_empty()
        && name.is_ascii()
        && !name.contains(CHARACTERS_NOT_IN_NAMES)
        && !name.contains(|character: char| character.is_ascii_control());
    if !is_named {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "{name:?} cannot name a waveform, weight or acquisition: a name is ASCII, not empty, and has no quote, comma or control character"
            ),
        ));
    }
    Ok(())
}

/// Checks the names and samples of waveforms or weights; `what` says which.
fn check_waveforms(what: &str, waveforms: &BTreeMap<String, Waveform>) -> Result<()> {
    for (name, waveform) in waveforms {
        check_name(name)?;
        waveform.check(&format!("the {what} '{name}'"))?;
    }
    Ok(())
}

fn get_clean_line(line: &str) -> String {
    let code = line.split(COMMENT_START).next().unwrap_or_default();
    code.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clean_program_drops_comments_blank_lines_and_extra_spaces() {
        let program =
            "  # set up\n\n      move   10, R0   # ten shots\nloop:\tplay 0,1,4\n\n      stop\n";

        assert_eq!(
            get_clean_program(program).unwrap(),
            "move 10, R0\nloop: play 0,1,4\nstop"
        );
    }

    #[test]
    fn a_program_that_is_not_ascii_is_invalid() {
        let error = get_clean_program("stop # fin ✓").unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }

    #[test]
    fn a_program_that_is_too_long_is_invalid() {
        let program = "nop\n".repeat(MAX_PROGRAM_LENGTH / 4 + 1);

        assert_eq!(
            get_clean_program(&program).unwrap_err().kind,
            ErrorKind::InvalidInput
        );
    }

    #[test]
    fn sample_bytes_are_little_endian_32_bit_floats() {
        assert_eq!(
            get_sample_bytes(&[0.5, -1.0]),
            [0x00, 0x00, 0x00, 0x3f, 0x00, 0x00, 0x80, 0xbf]
        );
    }

    #[test]
    fn a_name_with_a_quote_comma_or_control_character_or_nothing_is_invalid() {
        for name in ["a\"b", "a,b", "", "é", "a\nb", "a\0b", "a\tb"] {
            assert_eq!(check_name(name).unwrap_err().kind, ErrorKind::InvalidInput);
        }
        assert_eq!(check_name("gauss_0"), Ok(()));
    }

    #[test]
    fn a_sequence_is_read_from_a_qblox_sequence_file() {
        let file = r#"{
            "program": "stop",
            "waveforms": {"gauss": {"data": [0.0, 0.5], "index": 0}},
            "weights": {},
            "acquisitions": {"single": {"num_bins": 1, "index": 0}}
        }"#;

        let sequence: Sequence = serde_json::from_str(file).unwrap();

        assert_eq!(sequence.program, "stop");
        assert_eq!(sequence.waveforms["gauss"].data, [0.0, 0.5]);
        assert_eq!(sequence.waveforms["gauss"].index, Some(0));
        assert_eq!(sequence.acquisitions["single"].num_bins, 1);
    }

    #[test]
    fn a_sequence_that_no_module_could_take_is_refused_by_check() {
        let waveform = |sample: f64| Waveform {
            data: vec![0.5, sample],
            index: None,
        };
        let sequence = |change: &dyn Fn(&mut Sequence)| {
            let mut sequence = Sequence {
                program: "stop".to_owned(),
                ..Sequence::default()
            };
            change(&mut sequence);
            sequence.check()
        };

        assert!(sequence(&|_| ()).is_ok());
        assert!(sequence(&|s| s.program = "stop\u{e9}".to_owned()).is_err());
        assert!(
            sequence(&|s| {
                s.waveforms.insert("a".into(), waveform(1.0));
            })
            .is_ok()
        );
        let error = sequence(&|s| {
            s.weights.insert("w".into(), waveform(1.5));
        })
        .unwrap_err();
        assert!(
            error
                .to_string()
                .contains("the weight 'w' has a sample of 1.5")
        );
        assert!(
            sequence(&|s| {
                s.waveforms.insert("a".into(), waveform(f64::NAN));
            })
            .is_err()
        );
        assert!(
            sequence(&|s| {
                s.acquisitions
                    .insert("a,b".into(), AcquisitionSpec::default());
            })
            .is_err()
        );
    }

    #[test]
    fn a_sequence_needs_only_a_program() {
        let sequence: Sequence = serde_json::from_str(r#"{"program": "stop"}"#).unwrap();

        assert!(sequence.waveforms.is_empty() && sequence.acquisitions.is_empty());
    }
}
