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

//! Reads a sequence file, so that a sequencer never runs other than what the file says.

use std::collections::BTreeMap;
use std::fmt;

use qrace_control_error::{Error, ErrorKind, Result};
use serde::de::{Deserialize, DeserializeOwned, Deserializer, MapAccess, Visitor};
// The JSON of one value, not yet read.
use serde_json::value::RawValue;

use super::sequence::{AcquisitionSpec, Sequence, Waveform};

/// What is wrong with a file, and where in it.
type Read<T> = std::result::Result<T, String>;

/// The entries of an object that are not read yet, by name.
type Fields<'a> = BTreeMap<String, &'a RawValue>;

impl Sequence {
    /// Reads a sequence file of JSON, in the layout of qblox-instruments, and checks it.
    ///
    /// `program` is required; `waveforms`, `weights` and `acquisitions` may be left out. An
    /// attribute a sequence lacks and a name that is given twice are refused.
    pub fn from_json(text: &str) -> Result<Self> {
        let sequence = read_sequence(text).map_err(|fault| {
            let message = format!("the sequence cannot be read: {fault}");
            Error::new(ErrorKind::InvalidInput, message)
        })?;
        sequence.check()?;
        Ok(sequence)
    }
}

/// The sequence that the text of a file describes.
fn read_sequence(text: &str) -> Read<Sequence> {
    let file: &RawValue = serde_json::from_str(text).map_err(|error| error.to_string())?;
    let mut fields = read_object(file, "")?;
    let sequence = Sequence {
        program: read_required(&mut fields, "", "program")?,
        waveforms: read_named(&mut fields, "waveforms", read_waveform)?,
        weights: read_named(&mut fields, "weights", read_waveform)?,
        acquisitions: read_named(&mut fields, "acquisitions", read_acquisition)?,
    };
    refuse_rest(&fields, "")?;
    Ok(sequence)
}

fn read_waveform(value: &RawValue, place: &str) -> Read<Waveform> {
    let mut fields = read_object(value, place)?;
    let waveform = Waveform {
        data: read_required(&mut fields, place, "data")?,
        index: read_optional(&mut fields, place, "index")?,
    };
    refuse_rest(&fields, place)?;
    Ok(waveform)
}

fn read_acquisition(value: &RawValue, place: &str) -> Read<AcquisitionSpec> {
    let mut fields = read_object(value, place)?;
    let acquisition = AcquisitionSpec {
        num_bins: read_required(&mut fields, place, "num_bins")?,
        index: read_optional(&mut fields, place, "index")?,
    };
    refuse_rest(&fields, place)?;
    Ok(acquisition)
}

/// Takes the object of names out of `fields` and reads each with `read`; none if it is left out
/// or null.
fn read_named<T>(
    fields: &mut Fields,
    key: &str,
    read: fn(&RawValue, &str) -> Read<T>,
) -> Read<BTreeMap<String, T>> {
    let Some(value) = fields.remove(key).filter(|value| value.get() != "null") else {
        return Ok(BTreeMap::new());
    };
    (read_object(value, key)?.into_iter())
        .map(|(name, value)| {
            let entry = read(value, &join(key, &name))?;
            Ok((name, entry))
        })
        .collect()
}

/// The entries of an object by name, refusing a name that is given twice.
fn read_object<'a>(value: &'a RawValue, place: &str) -> Read<Fields<'a>> {
    let Entries(entries) = read_value(value, place)?;
    let mut fields = Fields::new();
    for (name, value) in entries {
        if fields.insert(name.clone(), value).is_some() {
            return Err(locate(place, &format!("'{name}' is given twice")));
        }
    }
    Ok(fields)
}

/// Takes a field that has to be there out of `fields` and reads it.
fn read_required<T: DeserializeOwned>(fields: &mut Fields, place: &str, key: &str) -> Read<T> {
    match fields.remove(key) {
        Some(value) => read_value(value, &join(place, key)),
        None => Err(locate(&join(place, key), "it is missing")),
    }
}

/// As `read_required`, for a field that may be left out or null.
fn read_optional<T: DeserializeOwned>(
    fields: &mut Fields,
    place: &str,
    key: &str,
) -> Read<Option<T>> {
    match fields.remove(key) {
        Some(value) => read_value(value, &join(place, key)),
        None => Ok(None),
    }
}

// `'a` says that what is read may point into the text of `value`.
fn read_value<'a, T: Deserialize<'a>>(value: &'a RawValue, place: &str) -> Read<T> {
    serde_json::from_str(value.get()).map_err(|error| {
        // The line and column count from the start of this value, not of the file.
        let message = error.to_string();
        // A text of the file that the message quotes may have these words too: the last are serde's.
        let fault = message
            .rsplit_once(" at line ")
            .map_or(&*message, |(fault, _)| fault);
        locate(place, fault)
    })
}

/// Refuses what is left of an object once every field a sequence has was taken.
fn refuse_rest(fields: &Fields, place: &str) -> Read<()> {
    match fields.keys().next() {
        Some(name) => Err(locate(place, &format!("there is no attribute '{name}'"))),
        None => Ok(()),
    }
}

/// The place of a field or an entry inside `place`.
fn join(place: &str, name: &str) -> String {
    if place.is_empty() {
        name.to_owned()
    } else {
        format!("{place}/{name}")
    }
}

/// A fault with the place it is at, which the file as a whole has none of.
fn locate(place: &str, fault: &str) -> String {
    if place.is_empty() {
        fault.to_owned()
    } else {
        format!("{place}: {fault}")
    }
}

/// The entries of an object as they are written, a name given twice included.
struct Entries<'a>(Vec<(String, &'a RawValue)>);

// What `#[derive(Deserialize)]` would write, but a map would keep the last of two entries.
impl<'de> Deserialize<'de> for Entries<'de> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> std::result::Result<Self, D::Error> {
        deserializer.deserialize_map(EntriesVisitor)
    }
}

struct EntriesVisitor;

impl<'de> Visitor<'de> for EntriesVisitor {
    type Value = Entries<'de>;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("an object")
    }

    fn visit_map<A: MapAccess<'de>>(
        self,
        mut map: A,
    ) -> std::result::Result<Self::Value, A::Error> {
        let mut entries = Vec::new();
        while let Some(entry) = map.next_entry()? {
            entries.push(entry);
        }
        Ok(Entries(entries))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_is_read_as_it_is_written() {
        let text = r#"{
            "program": "stop",
            "waveforms": {"i": {"data": [0.5, -0.5], "index": 0}, "q": {"data": [1], "index": null}},
            "weights": {"w": {"data": [0.25]}},
            "acquisitions": {"m": {"num_bins": 3, "index": 2}}
        }"#;

        let sequence = Sequence::from_json(text).unwrap();

        let make = |data: &[f64], index| Waveform {
            data: data.to_vec(),
            index,
        };
        let expected = Sequence {
            program: "stop".to_owned(),
            waveforms: BTreeMap::from([
                ("i".to_owned(), make(&[0.5, -0.5], Some(0))),
                ("q".to_owned(), make(&[1.0], None)),
            ]),
            weights: BTreeMap::from([("w".to_owned(), make(&[0.25], None))]),
            acquisitions: BTreeMap::from([(
                "m".to_owned(),
                AcquisitionSpec {
                    num_bins: 3,
                    index: Some(2),
                },
            )]),
        };
        assert_eq!(sequence, expected);
        let bare = Sequence::from_json(r#"{"program": "stop", "weights": null}"#).unwrap();
        assert_eq!(bare.program, "stop");
    }

    #[test]
    fn what_is_wrong_is_refused_with_its_place() {
        let cases = [
            (
                r#"{"program": "stop", "program": "stop"}"#,
                "'program' is given twice",
            ),
            (
                r#"{"program": "stop", "waveforms": {"a": {"data": []}, "a": {"data": []}}}"#,
                "waveforms: 'a' is given twice",
            ),
            (
                r#"{"program": "stop", "weights": {"b": {"data": [], "data": []}}}"#,
                "weights/b: 'data' is given twice",
            ),
            (r#"["stop"]"#, "expected an object"),
            (
                r#"{"program": "stop", "acquisitions": {"a": [3]}}"#,
                "acquisitions/a: invalid type: sequence, expected an object",
            ),
            (r#"{"waveforms": {}}"#, "program: it is missing"),
            (
                r#"{"program": "stop", "waveforms": {"b": {}}}"#,
                "waveforms/b/data: it is missing",
            ),
            (
                r#"{"program": "stop", "waveforms": {"b": {"data": "x"}}}"#,
                "waveforms/b/data: invalid type: string",
            ),
            (
                r#"{"program": "stop", "waveforms": {"b": {"data": "at line 2"}}}"#,
                r#"invalid type: string "at line 2", expected a sequence"#,
            ),
            (
                r#"{"program": "stop", "wavefroms": null}"#,
                "there is no attribute 'wavefroms'",
            ),
            (
                r#"{"program": "stop", "waveforms": {"b": {"data": [], "indx": 0}}}"#,
                "waveforms/b: there is no attribute 'indx'",
            ),
            (r#"{"program": "stop""#, "line 1"),
            (
                r#"{"program": "stop", "weights": {"w": {"data": [2]}}}"#,
                "outside -1 to 1",
            ),
        ];
        for (text, expected) in cases {
            let error = Sequence::from_json(text).unwrap_err();

            assert_eq!(error.kind, ErrorKind::InvalidInput, "{text}");
            assert!(error.to_string().contains(expected), "{error}");
        }
    }
}
