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

//! What a sequencer acquired, decoded from the cluster's binary layout.

use rfqontrol_error::{Error, ErrorKind, Result};
use serde::Serialize;

/// Inputs are sampled as 12-bit signed numbers, so a full-scale sample is this large.
const MAX_SAMPLE_VALUE: f64 = 2048.0;
/// A bin is sent as: valid (u64), path 0 and path 1 sums (i64 each), threshold sum and
/// average count (u32 each), least significant byte first.
const BIN_RECORD_LENGTH: usize = 32;
const SCOPE_SAMPLE_LENGTH: usize = 4;

/// One named acquisition of a sequencer, in the layout qblox-instruments returns.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Acquisition {
    pub index: u32,
    pub acquisition: AcquisitionData,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AcquisitionData {
    pub scope: Scope,
    pub bins: Bins,
}

/// The raw input traces.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Scope {
    pub path0: ScopePath,
    pub path1: ScopePath,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ScopePath {
    /// Each sample between -1 and 1, averaged over `avg_cnt` traces.
    pub data: Vec<f64>,
    #[serde(rename = "out-of-range")]
    pub is_out_of_range: bool,
    pub avg_cnt: u32,
}

/// One entry per bin. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Bins {
    pub integration: Integration,
    pub threshold: Vec<f64>,
    pub avg_cnt: Vec<u32>,
}

/// The integrated input of each path, averaged over the bin's acquisitions. Of a QTM, `path0`
/// is how many triggers a window counted and `path1` the time of its time tag, in 1/2048 ns.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Integration {
    pub path0: Vec<f64>,
    pub path1: Vec<f64>,
}

pub(crate) fn decode_scope_path(
    samples: &[u8],
    out_of_range: &[u8],
    avg_cnt: &[u8],
) -> Result<ScopePath> {
    let (samples, rest) = samples.as_chunks::<SCOPE_SAMPLE_LENGTH>();
    if !rest.is_empty() {
        return Err(get_length_error("a scope trace", rest.len()));
    }
    let avg_cnt = decode_u32(avg_cnt)?;
    let divisor = MAX_SAMPLE_VALUE * f64::from(avg_cnt.max(1));
    let data = samples
        .iter()
        .map(|sample| f64::from(i32::from_le_bytes(*sample)) / divisor)
        .collect();

    Ok(ScopePath {
        data,
        is_out_of_range: out_of_range.first().is_some_and(|flag| *flag != 0),
        avg_cnt,
    })
}

/// `is_integration` is whether the bins hold integrations, which are scaled to full scale: a
/// QTM's hold counts and times, which are not.
pub(crate) fn decode_bins(records: &[u8], is_integration: bool) -> Result<Bins> {
    let (records, rest) = records.as_chunks::<BIN_RECORD_LENGTH>();
    if !rest.is_empty() {
        return Err(get_length_error("the bins", rest.len()));
    }
    let mut bins = Bins {
        integration: Integration {
            path0: Vec::new(),
            path1: Vec::new(),
        },
        threshold: Vec::new(),
        avg_cnt: Vec::new(),
    };
    for record in records {
        add_bin(&mut bins, record, is_integration);
    }
    Ok(bins)
}

pub(crate) fn decode_u32(block: &[u8]) -> Result<u32> {
    // `try_into` gives an array of exactly four bytes, if the block has four.
    let Ok(bytes) = block.try_into() else {
        return Err(Error::new(
            ErrorKind::Protocol,
            format!("expected 4 bytes for a number, got {}", block.len()),
        ));
    };
    Ok(u32::from_le_bytes(bytes))
}

/// Decodes one bin, laid out as [`BIN_RECORD_LENGTH`] says, onto the end of the bins.
fn add_bin(bins: &mut Bins, record: &[u8; BIN_RECORD_LENGTH], is_integration: bool) {
    let is_valid = u64::from_le_bytes(to_array(&record[0..8])) != 0;
    let path0_sum = i64::from_le_bytes(to_array(&record[8..16]));
    let path1_sum = i64::from_le_bytes(to_array(&record[16..24]));
    let threshold_sum = u32::from_le_bytes(to_array(&record[24..28]));
    let avg_cnt = u32::from_le_bytes(to_array(&record[28..32]));

    let path0 = get_path_value(is_valid, path0_sum, avg_cnt, is_integration);
    let path1 = get_path_value(is_valid, path1_sum, avg_cnt, is_integration);
    bins.integration.path0.push(path0);
    bins.integration.path1.push(path1);
    bins.threshold
        .push(get_average(is_valid, f64::from(threshold_sum), avg_cnt));
    bins.avg_cnt.push(if is_valid { avg_cnt } else { 0 });
}

/// What a bin has on one path: the mean, scaled to full scale if an integration.
fn get_path_value(is_valid: bool, sum: i64, avg_cnt: u32, is_integration: bool) -> f64 {
    if is_integration {
        get_integration(is_valid, sum, avg_cnt)
    } else {
        // A sum that large would have overflowed the cluster's own registers first.
        get_average(is_valid, sum as f64, avg_cnt)
    }
}

/// An integration is a sum of products of two samples, hence the square.
fn get_integration(is_valid: bool, sum: i64, avg_cnt: u32) -> f64 {
    // A sum that large would have overflowed the cluster's own registers first.
    get_average(is_valid, sum as f64, avg_cnt) / (MAX_SAMPLE_VALUE * MAX_SAMPLE_VALUE)
}

fn get_average(is_valid: bool, sum: f64, avg_cnt: u32) -> f64 {
    if !is_valid {
        return f64::NAN;
    }
    sum / f64::from(avg_cnt.max(1))
}

// `N`, the length of the array, is whatever the caller's is.
fn to_array<const N: usize>(bytes: &[u8]) -> [u8; N] {
    let mut array = [0; N];
    array.copy_from_slice(bytes);
    array
}

fn get_length_error(what: &str, length: usize) -> Error {
    Error::new(
        ErrorKind::Protocol,
        format!("{length} byte(s) too many to hold {what}"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_bin_record(
        is_valid: bool,
        path0: i64,
        path1: i64,
        threshold: u32,
        avg_cnt: u32,
    ) -> Vec<u8> {
        [
            u64::from(is_valid).to_le_bytes().as_slice(),
            &path0.to_le_bytes(),
            &path1.to_le_bytes(),
            &threshold.to_le_bytes(),
            &avg_cnt.to_le_bytes(),
        ]
        .concat()
    }

    #[test]
    fn a_bin_is_averaged_and_scaled_to_full_scale() {
        // Two acquisitions, each a full-scale integration on path 0 and half that, negative, on path 1.
        let record = get_bin_record(true, 2 * 2048 * 2048, -2048 * 2048, 1, 2);

        let bins = decode_bins(&record, true).unwrap();

        assert_eq!(bins.integration.path0, [1.0]);
        assert_eq!(bins.integration.path1, [-0.5]);
        assert_eq!(bins.threshold, [0.5]);
        assert_eq!(bins.avg_cnt, [2]);
    }

    #[test]
    fn a_bin_of_counts_and_times_is_averaged_and_not_scaled() {
        // Three windows that counted 7 triggers together, whose times add up to -6144.
        let record = get_bin_record(true, 7, -6144, 3, 3);

        let bins = decode_bins(&record, false).unwrap();

        assert_eq!(bins.integration.path0, [7.0 / 3.0]);
        assert_eq!(bins.integration.path1, [-2048.0]);
        assert_eq!(bins.threshold, [1.0]);
    }

    #[test]
    fn a_bin_nothing_was_acquired_into_is_not_a_number() {
        let records = [
            get_bin_record(false, 7, 7, 7, 7),
            get_bin_record(true, 0, 0, 0, 1),
        ]
        .concat();

        let bins = decode_bins(&records, true).unwrap();

        assert!(bins.integration.path0[0].is_nan() && bins.integration.path1[0].is_nan());
        assert!(bins.threshold[0].is_nan());
        assert_eq!(bins.avg_cnt, [0, 1]);
        assert_eq!(bins.integration.path0[1], 0.0);
    }

    #[test]
    fn bins_of_a_wrong_length_are_a_protocol_error() {
        assert_eq!(
            decode_bins(&[0; 31], true).unwrap_err().kind,
            ErrorKind::Protocol
        );
    }

    #[test]
    fn a_scope_trace_is_scaled_and_averaged() {
        let samples = [2048_i32.to_le_bytes(), (-4096_i32).to_le_bytes()].concat();

        let single = decode_scope_path(&samples, &[0], &1_u32.to_le_bytes()).unwrap();
        let averaged = decode_scope_path(&samples, &[1], &2_u32.to_le_bytes()).unwrap();

        assert_eq!(single.data, [1.0, -2.0]);
        assert!(!single.is_out_of_range);
        assert_eq!(averaged.data, [0.5, -1.0]);
        assert!(averaged.is_out_of_range);
        assert_eq!(averaged.avg_cnt, 2);
    }

    #[test]
    fn an_empty_scope_trace_with_no_average_is_empty() {
        let path = decode_scope_path(&[], &[0], &0_u32.to_le_bytes()).unwrap();

        assert!(path.data.is_empty());
        assert_eq!(path.avg_cnt, 0);
    }

    #[test]
    fn an_acquisition_serializes_with_the_drivers_key_names() {
        let acquisition = Acquisition {
            index: 0,
            acquisition: AcquisitionData {
                scope: Scope {
                    path0: decode_scope_path(&[], &[0], &0_u32.to_le_bytes()).unwrap(),
                    path1: decode_scope_path(&[], &[1], &0_u32.to_le_bytes()).unwrap(),
                },
                bins: decode_bins(&get_bin_record(true, 0, 0, 0, 1), true).unwrap(),
            },
        };

        let json = serde_json::to_value(&acquisition).unwrap();

        assert_eq!(json["acquisition"]["scope"]["path1"]["out-of-range"], true);
        assert_eq!(json["acquisition"]["bins"]["integration"]["path0"][0], 0.0);
        assert_eq!(json["acquisition"]["bins"]["avg_cnt"][0], 1);
    }
}
