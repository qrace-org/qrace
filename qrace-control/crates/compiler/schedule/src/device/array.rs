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

//! An array of numbers: a list, or a numpy array as qblox-scheduler writes it.

use serde::de::Error as _;
use serde::{Deserialize, Deserializer};

const SUPPORTED_TYPE: &str = "float64";
const BYTES_OF_A_NUMBER: usize = 8;

#[derive(Deserialize)]
#[serde(
    untagged,
    expecting = "an array that is a list of numbers, or 'data', 'shape' and 'dtype'"
)]
enum Array {
    List(Vec<f64>),
    Numpy {
        data: Data,
        shape: Vec<usize>,
        dtype: String,
    },
}

/// A YAML file has the numbers; a JSON file has their bytes, little end first, in base64.
#[derive(Deserialize)]
#[serde(untagged)]
enum Data {
    Numbers(Vec<f64>),
    Base64(String),
}

pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Vec<f64>, D::Error> {
    match Option::<Array>::deserialize(deserializer)? {
        // An array that is null is one that is not set, as a number is.
        None => Ok(Vec::new()),
        Some(Array::List(numbers)) => Ok(numbers),
        Some(Array::Numpy { data, shape, dtype }) => {
            get_numpy_numbers(data, &shape, &dtype).map_err(D::Error::custom)
        }
    }
}

/// The numbers of a numpy array, which must be a list of 64-bit ones.
fn get_numpy_numbers(data: Data, shape: &[usize], dtype: &str) -> Result<Vec<f64>, String> {
    if dtype != SUPPORTED_TYPE {
        return Err(format!(
            "an array of '{dtype}'; only '{SUPPORTED_TYPE}' is supported"
        ));
    }
    let numbers = match data {
        Data::Numbers(numbers) => numbers,
        Data::Base64(text) => get_numbers(&text)?,
    };
    if shape != [numbers.len()] {
        return Err(format!(
            "an array of {} numbers with the shape {shape:?}; only a list is supported",
            numbers.len()
        ));
    }
    Ok(numbers)
}

fn get_numbers(base64: &str) -> Result<Vec<f64>, String> {
    let bytes = get_bytes(base64)?;
    if bytes.len() % BYTES_OF_A_NUMBER != 0 {
        return Err(format!(
            "an array of {} bytes, which is not a whole number of 64-bit numbers",
            bytes.len()
        ));
    }
    let (chunks, _) = bytes.as_chunks::<BYTES_OF_A_NUMBER>();
    Ok(chunks
        .iter()
        .map(|chunk| f64::from_le_bytes(*chunk))
        .collect())
}

fn get_bytes(base64: &str) -> Result<Vec<u8>, String> {
    let text = base64.trim_end_matches('=');
    let mut bytes = Vec::with_capacity(text.len() * 3 / 4);
    // Each character is 6 bits; a byte is taken out of `bits` whenever 8 are waiting.
    let mut bits = 0u32;
    let mut count = 0;
    for character in text.bytes() {
        let value = match character {
            b'A'..=b'Z' => character - b'A',
            b'a'..=b'z' => character - b'a' + 26,
            b'0'..=b'9' => character - b'0' + 52,
            b'+' => 62,
            b'/' => 63,
            _ => {
                return Err(format!(
                    "an array with '{}', which is not base64",
                    char::from(character)
                ));
            }
        };
        bits = (bits << 6) | u32::from(value);
        count += 6;
        if count >= 8 {
            count -= 8;
            bytes.push(u8::try_from((bits >> count) & 0xff).expect("masked to a byte"));
        }
    }
    Ok(bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_is_read_as_numbers_little_end_first() {
        // numpy.array([0.0, 1.5, -2.0]).tobytes(), in base64.
        let numbers = get_numbers("AAAAAAAAAAAAAAAAAAD4PwAAAAAAAADA").unwrap();

        assert_eq!(numbers, [0.0, 1.5, -2.0]);
    }

    #[test]
    fn padded_base64_is_read() {
        assert_eq!(get_bytes("TWE=").unwrap(), b"Ma");
        assert_eq!(get_bytes("TQ==").unwrap(), b"M");
        assert_eq!(get_bytes("").unwrap(), b"");
    }

    #[test]
    fn what_is_not_base64_or_not_whole_numbers_is_refused() {
        assert!(get_bytes("A*==").is_err());
        assert!(get_numbers("TWE=").is_err());
    }
}
