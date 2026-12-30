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

use super::*;

fn get_bit(values: &[f64], repetitions: u32) -> AcquisitionResult {
    AcquisitionResult {
        protocol: AcquisitionProtocol::ThresholdedIqIntegration,
        bin_mode: BinMode::Append,
        repetitions,
        values: AcquisitionValues::Thresholded(values.to_vec()),
    }
}

fn get_bits(bits: &[(&str, &[f64])], repetitions: u32) -> BTreeMap<String, AcquisitionResult> {
    let get =
        |(label, values): &(&str, &[f64])| ((*label).to_owned(), get_bit(values, repetitions));
    bits.iter().map(get).collect()
}

#[test]
fn the_bits_of_a_register_are_one_number_for_each_repetition() {
    let results = get_bits(
        &[
            ("c[0]", &[1.0, 0.0, 1.0, 0.0]),
            ("c[1]", &[0.0, 1.0, 1.0, 0.0]),
            // Bit 2 is not measured into, and bit 10 comes after bit 3 by name.
            ("c[3]", &[0.0, 0.0, 1.0, 0.0]),
            ("c[10]", &[1.0, 0.0, 0.0, 0.0]),
            // Of other registers.
            ("cc[0]", &[1.0, 1.0, 1.0, 1.0]),
            ("d", &[0.0, 1.0, 1.0, 1.0]),
        ],
        4,
    );

    assert_eq!(join_bits(&results, "c").unwrap(), [1025, 2, 11, 0]);
    assert_eq!(join_bits(&results, "cc").unwrap(), [1, 1, 1, 1]);
}

#[test]
fn a_bit_alone_is_a_register_of_one_bit() {
    let results = get_bits(&[("flag", &[0.0, 1.0, 1.0])], 3);

    assert_eq!(join_bits(&results, "flag").unwrap(), [0, 1, 1]);
}

#[test]
fn a_bit_that_is_measured_into_twice_is_what_it_was_last_measured_as() {
    let results = get_bits(
        &[
            ("c[0]", &[1.0, 0.0, 0.0, 1.0, 1.0, 1.0]),
            ("c[1]", &[1.0, 0.0, 1.0]),
        ],
        3,
    );

    assert_eq!(join_bits(&results, "c").unwrap(), [2, 1, 3]);
}

#[test]
fn the_last_bit_that_is_joined_is_the_64th() {
    let results = get_bits(&[("c[63]", &[1.0]), ("c[0]", &[1.0])], 1);
    assert_eq!(join_bits(&results, "c").unwrap(), [(1 << 63) + 1]);

    for label in ["c[64]", "c[99999999999999999999]"] {
        let results = get_bits(&[(label, &[1.0])], 1);
        let error = join_bits(&results, "c").unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert_eq!(
            error.message,
            format!("'{label}' is past bit 63 of 'c': at most 64 bits are joined into one number")
        );
    }
}

#[test]
fn what_is_not_the_bits_of_a_register_is_not_joined() {
    let mut results = get_bits(&[("c[0]", &[1.0, 0.0]), ("c[1]", &[0.0, 1.0])], 2);
    let get_message = |results: &BTreeMap<String, AcquisitionResult>, register: &str| {
        let error = join_bits(results, register).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput);
        error.message.clone()
    };

    // Labels that are not a bit of the register by name: no leading zero, sign or space.
    for register in ["d", "c[0", "", "c[", "C"] {
        assert!(
            get_message(&results, register)
                .starts_with(&format!("the results have no bit of '{register}'")),
            "{register}"
        );
    }
    for label in ["c[01]", "c[+1]", "c[ 1]", "c[]", "c[1]x", "c[1][2]", "c.1"] {
        let mut results = results.clone();
        results.insert(label.to_owned(), get_bit(&[1.0, 1.0], 2));
        assert_eq!(join_bits(&results, "c").unwrap(), [1, 2], "{label}");
    }

    results.insert("c[2]".to_owned(), get_bit(&[1.0, f64::NAN], 2));
    assert_eq!(
        get_message(&results, "c"),
        "'c[2]' is NaN in repetition 1, not 0 or 1: was it acquired?"
    );
    results.insert("c[2]".to_owned(), get_bit(&[1.0, 0.0, 1.0], 3));
    assert_eq!(
        get_message(&results, "c"),
        "'c[2]' has 3 repetitions and 'c[0]' has 2"
    );
    results.insert("c[2]".to_owned(), get_bit(&[1.0, 0.0, 1.0], 2));
    assert_eq!(
        get_message(&results, "c"),
        "'c[2]' has 3 values for 2 repetitions"
    );
    let mut averaged = get_bit(&[0.5], 1);
    averaged.bin_mode = BinMode::Average;
    results.insert("c[2]".to_owned(), averaged);
    assert_eq!(
        get_message(&results, "c"),
        "'c[2]' is averaged over the repetitions: a bit is kept for every repetition"
    );
    results.insert(
        "c[2]".to_owned(),
        AcquisitionResult {
            protocol: AcquisitionProtocol::SsbIntegrationComplex,
            bin_mode: BinMode::Append,
            repetitions: 2,
            values: AcquisitionValues::Iq(vec![Complex64::new(1.0, 0.0); 2]),
        },
    );
    assert_eq!(
        get_message(&results, "c"),
        "'c[2]' is not a bit: it is measured with the protocol SSBIntegrationComplex, not \
         with ThresholdedIQIntegration"
    );
}

#[test]
fn times_are_read_back_from_their_json_by_their_protocol() {
    let get_result = |protocol, values| AcquisitionResult {
        protocol,
        bin_mode: BinMode::Append,
        repetitions: 2,
        values,
    };
    let results = BTreeMap::from([
        (
            "none",
            get_result(
                AcquisitionProtocol::SsbIntegrationComplex,
                AcquisitionValues::Iq(Vec::new()),
            ),
        ),
        (
            "no traces",
            get_result(
                AcquisitionProtocol::TimetagTrace,
                AcquisitionValues::TimeTraces(Vec::new()),
            ),
        ),
        (
            "times",
            get_result(
                AcquisitionProtocol::Timetag,
                AcquisitionValues::Times(vec![12.5, -1.0]),
            ),
        ),
        (
            "traces",
            get_result(
                AcquisitionProtocol::TimetagTrace,
                AcquisitionValues::TimeTraces(vec![vec![1.0, 2.5, 4.0], vec![]]),
            ),
        ),
    ]);

    let json = serde_json::to_string(&results).unwrap();
    let read: BTreeMap<&str, AcquisitionResult> = serde_json::from_str(&json).unwrap();

    assert_eq!(read, results);
    assert!(json.contains(r#""values":[[1.0,2.5,4.0],[]]"#), "{json}");

    // A point in the IQ plane is two numbers.
    let error = serde_json::from_str::<AcquisitionResult>(
        r#"{"protocol": "Trace", "bin_mode": "average", "repetitions": 1, "values": [[1, 2, 3]]}"#,
    )
    .unwrap_err();
    assert!(error.to_string().contains("[I, Q]"), "{error}");
}

#[test]
fn results_are_read_back_from_their_json() {
    let mut results = get_bits(&[("c[0]", &[1.0, f64::NAN]), ("c[1]", &[])], 2);
    results.insert(
        "iq".to_owned(),
        AcquisitionResult {
            protocol: AcquisitionProtocol::Trace,
            bin_mode: BinMode::Average,
            repetitions: 1,
            values: AcquisitionValues::Iq(vec![
                Complex64::new(0.25, -0.5),
                Complex64::new(f64::NAN, 1.0),
            ]),
        },
    );

    let json = serde_json::to_string(&results).unwrap();
    let read: BTreeMap<String, AcquisitionResult> = serde_json::from_str(&json).unwrap();

    assert_eq!(serde_json::to_string(&read).unwrap(), json);
    assert!(json.contains(r#""values":[1.0,null]"#), "{json}");
    assert!(
        json.contains(r#""values":[[0.25,-0.5],[null,1.0]]"#),
        "{json}"
    );
}
use crate::qblox::compile::compile;
use crate::qblox::config::HardwareConfig;
use crate::qblox::transport::{AcquisitionData, Bins, Integration, Scope, ScopePath};
use crate::schedule::TimedSchedule;

const SLOT: u32 = 4;

/// Compiles acquisitions on one readout sequencer, and returns its instructions.
fn compile_readout(operations: &str, repetitions: u32) -> SequencerInstructions {
    let schedule = TimedSchedule::from_json(&format!(
        r#"{{"repetitions": {repetitions}, "clocks": {{"q0.ro": 3e7}}, "operations": [{operations}]}}"#
    ))
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal",
                "modules": {{"{SLOT}": {{"instrument_type": "QRM"}}}}}}}},
            "hardware_options": {{}},
            "connectivity": {{"graph": [
                ["cluster0.module{SLOT}.complex_output_0", "q0:res"],
                ["cluster0.module{SLOT}.complex_input_0", "q0:res"]]}}
        }}"#
    ))
    .unwrap();
    let mut compiled = compile(&schedule, &config).unwrap();
    let cluster = compiled.clusters.remove("cluster0").unwrap();
    assert_eq!(cluster.repetitions, repetitions);
    cluster.modules[&SLOT].sequencers[&0].clone()
}

fn get_integration(label: &str, time: f64, extra: &str) -> String {
    format!(
        r#"{{"time": {time}, "name": "IQIntegration", "duration": 1e-6, "acq_label": "{label}",
            "port": "q0:res", "clock": "q0.ro"{extra}}}"#
    )
}

/// An acquisition whose bin `n` integrated to `n + 1` on path 0 and `-(n + 1)` on path 1,
/// with a threshold of `n` modulo 2, and whose scope recorded a ramp.
fn get_acquired(bin_count: u32) -> BTreeMap<String, Acquisition> {
    let numbers: Vec<f64> = (1..=bin_count).map(f64::from).collect();
    let get_path = |sign: f64| ScopePath {
        data: (0..2000)
            .map(|sample| sign * f64::from(sample) / 2000.0)
            .collect(),
        is_out_of_range: false,
        avg_cnt: 1,
    };
    let get_acquisition = |index| Acquisition {
        index,
        acquisition: AcquisitionData {
            scope: Scope {
                path0: get_path(1.0),
                path1: get_path(-1.0),
            },
            bins: Bins {
                integration: Integration {
                    path0: numbers.clone(),
                    path1: numbers.iter().map(|number| -number).collect(),
                },
                threshold: (0..bin_count).map(|bin| f64::from(bin % 2)).collect(),
                avg_cnt: vec![1; bin_count as usize],
            },
        },
    };
    BTreeMap::from([
        ("0".to_owned(), get_acquisition(0)),
        ("1".to_owned(), get_acquisition(1)),
    ])
}

/// Compiles counts of triggers on a real input, and returns the sequencer's instructions.
fn compile_counts(operations: &str, repetitions: u32) -> SequencerInstructions {
    let schedule = TimedSchedule::from_json(&format!(
        r#"{{"repetitions": {repetitions}, "clocks": {{"q0.ro": 3e7}}, "operations": [{operations}]}}"#
    ))
    .unwrap();
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal",
                "modules": {{"{SLOT}": {{"instrument_type": "QRM"}}}}}}}},
            "hardware_options": {{}},
            "connectivity": {{"graph": [["cluster0.module{SLOT}.real_input_0", "q0:res"]]}}
        }}"#
    ))
    .unwrap();
    let mut compiled = compile(&schedule, &config).unwrap();
    let cluster = compiled.clusters.remove("cluster0").unwrap();
    cluster.modules[&SLOT].sequencers[&0].clone()
}

fn get_count(name: &str, label: &str, time: f64, extra: &str) -> String {
    format!(
        r#"{{"time": {time}, "name": "{name}", "duration": 1e-6, "acq_label": "{label}",
            "port": "q0:res", "clock": "q0.ro"{extra}}}"#
    )
}

/// What a sequencer acquired into acquisition `index` if its bins counted `counts`.
fn get_counted(index: u32, counts: &[u32]) -> BTreeMap<String, Acquisition> {
    let mut acquired = get_acquired(counts.len() as u32);
    let mut acquisition = acquired.remove("0").unwrap();
    acquisition.index = index;
    acquisition.acquisition.bins.avg_cnt = counts.to_vec();
    BTreeMap::from([(index.to_string(), acquisition)])
}

#[test]
fn a_count_of_triggers_is_what_its_bin_counted() {
    let shots = r#", "average_segment_repetitions": false"#;
    let operations = [
        get_count("TriggerCount", "mean", 0.0, ""),
        get_count("TriggerCount", "shots", 2e-6, shots),
        get_count("TriggerCount", "mean", 4e-6, ""),
    ]
    .join(",");
    let sequencer = compile_counts(&operations, 3);

    // Two averaged bins, then one for each of three repetitions.
    let results = get_results(&sequencer, &get_counted(0, &[12, 0, 5, 6, 7]), 3);

    assert_eq!(
        results["mean"],
        AcquisitionResult {
            protocol: AcquisitionProtocol::TriggerCount,
            bin_mode: BinMode::Average,
            repetitions: 1,
            values: AcquisitionValues::Counts(vec![12.0, 0.0]),
        }
    );
    assert_eq!(results["shots"].repetitions, 3);
    assert_eq!(
        results["shots"].values,
        AcquisitionValues::Counts(vec![5.0, 6.0, 7.0])
    );
}

#[test]
fn a_thresholded_count_is_1_on_the_side_of_its_threshold_its_condition_names() {
    let shots = r#", "threshold": 3, "average_segment_repetitions": false"#;
    let fewer = format!(r#"{shots}, "feedback_trigger_condition": "less_than""#);
    let operations = [
        get_count("ThresholdedTriggerCount", "many", 0.0, shots),
        get_count("ThresholdedTriggerCount", "few", 2e-6, &fewer),
    ]
    .join(",");
    let sequencer = compile_counts(&operations, 3);

    // In each repetition, "many" then "few".
    let results = get_results(&sequencer, &get_counted(0, &[2, 2, 3, 3, 9, 0]), 3);

    assert_eq!(
        results["many"],
        AcquisitionResult {
            protocol: AcquisitionProtocol::ThresholdedTriggerCount,
            bin_mode: BinMode::Append,
            repetitions: 3,
            values: AcquisitionValues::Thresholded(vec![0.0, 1.0, 1.0]),
        }
    );
    assert_eq!(
        results["few"].values,
        AcquisitionValues::Thresholded(vec![1.0, 0.0, 1.0])
    );
}

#[test]
fn a_distribution_is_how_many_repetitions_counted_each_number_of_triggers() {
    let sequencer = compile_counts(&get_count("TriggerCountDistribution", "d", 0.0, ""), 10);
    // Bin k has how many repetitions counted more than k triggers: of 10 that counted
    // any, 3 stopped at one, 5 at three and 2 at four.
    let mut counted = vec![10, 7, 7, 2];
    counted.resize(4096, 0);

    let results = get_results(&sequencer, &get_counted(0, &counted), 10);

    assert_eq!(
        results["d"],
        AcquisitionResult {
            protocol: AcquisitionProtocol::TriggerCount,
            bin_mode: BinMode::Distribution,
            repetitions: 1,
            values: AcquisitionValues::Distribution {
                counts: vec![1, 3, 4],
                occurrences: vec![3, 5, 2],
            },
        }
    );
}

#[test]
fn counts_and_distributions_are_read_back_from_their_json() {
    let get = |protocol, bin_mode, values| AcquisitionResult {
        protocol,
        bin_mode,
        repetitions: 1,
        values,
    };
    let results = BTreeMap::from([
        (
            "count",
            get(
                AcquisitionProtocol::TriggerCount,
                BinMode::Average,
                AcquisitionValues::Counts(vec![4.0, 0.0]),
            ),
        ),
        (
            "distribution",
            get(
                AcquisitionProtocol::TriggerCount,
                BinMode::Distribution,
                AcquisitionValues::Distribution {
                    counts: vec![1, 3],
                    occurrences: vec![6, 2],
                },
            ),
        ),
        (
            "thresholded",
            get(
                AcquisitionProtocol::ThresholdedTriggerCount,
                BinMode::Average,
                AcquisitionValues::Thresholded(vec![1.0]),
            ),
        ),
    ]);

    let json = serde_json::to_string(&results).unwrap();
    let read: BTreeMap<&str, AcquisitionResult> = serde_json::from_str(&json).unwrap();

    assert_eq!(read, results);
    assert!(json.contains(r#""values":[4.0,0.0]"#), "{json}");
    assert!(
        json.contains(r#""values":{"counts":[1,3],"occurrences":[6,2]}"#),
        "{json}"
    );
}

fn get_results(
    sequencer: &SequencerInstructions,
    acquired: &BTreeMap<String, Acquisition>,
    repetitions: u32,
) -> BTreeMap<String, AcquisitionResult> {
    let mut results = BTreeMap::new();
    let source = Source {
        acquired,
        is_timetag: false,
        scope: None,
    };
    add_results(&mut results, sequencer, &source, repetitions).unwrap();
    results
}

#[test]
fn averaged_integrations_are_scaled_by_the_integration_length() {
    let operations = [
        get_integration("a", 0.0, ""),
        get_integration("b", 2e-6, ""),
        get_integration("a", 4e-6, ""),
    ]
    .join(",");
    let sequencer = compile_readout(&operations, 10);

    let results = get_results(&sequencer, &get_acquired(3), 10);

    // The bins are in the order of the schedule: a, b, a.
    let get_point = |number: f64| Complex64::new(number / 1000.0, -number / 1000.0);
    assert_eq!(
        results["a"],
        AcquisitionResult {
            protocol: AcquisitionProtocol::SsbIntegrationComplex,
            bin_mode: BinMode::Average,
            repetitions: 1,
            values: AcquisitionValues::Iq(vec![get_point(1.0), get_point(3.0)]),
        }
    );
    assert_eq!(
        results["b"].values,
        AcquisitionValues::Iq(vec![get_point(2.0)])
    );
}

#[test]
fn appended_integrations_come_repetition_by_repetition() {
    let extra = r#", "average_segment_repetitions": false"#;
    let operations = [
        get_integration("a", 0.0, extra),
        get_integration("a", 2e-6, extra),
    ]
    .join(",");
    let sequencer = compile_readout(&operations, 3);

    let results = get_results(&sequencer, &get_acquired(6), 3);

    let AcquisitionValues::Iq(points) = &results["a"].values else {
        panic!("{:?}", results["a"]);
    };
    let numbers: Vec<f64> = points
        .iter()
        .map(|point| (point.re * 1000.0).round())
        .collect();
    assert_eq!(numbers, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0]);
    assert_eq!(results["a"].repetitions, 3);
    assert_eq!(results["a"].bin_mode, BinMode::Append);
}

#[test]
fn weighted_integrations_are_not_scaled() {
    let extra = r#", "weights_a": [1.0, 1.0], "weights_b": [0.5, 0.5]"#;
    let sequencer = compile_readout(&get_integration("w", 0.0, extra), 1);

    let results = get_results(&sequencer, &get_acquired(1), 1);

    assert_eq!(
        results["w"].protocol,
        AcquisitionProtocol::NumericalSeparatedWeightedIntegration
    );
    assert_eq!(
        results["w"].values,
        AcquisitionValues::Iq(vec![Complex64::new(1.0, -1.0)])
    );
}

#[test]
fn thresholded_acquisitions_are_the_thresholds() {
    let get_thresholded = |time: f64| {
        format!(
            r#"{{"time": {time}, "name": "ThresholdedIQIntegration", "duration": 1e-6,
                "acq_label": "state", "port": "q0:res", "clock": "q0.ro"}}"#
        )
    };
    let operations = [get_thresholded(0.0), get_thresholded(2e-6)].join(",");
    let sequencer = compile_readout(&operations, 4);

    let results = get_results(&sequencer, &get_acquired(2), 4);

    assert_eq!(
        results["state"].values,
        AcquisitionValues::Thresholded(vec![0.0, 1.0])
    );
}

#[test]
fn a_trace_is_the_scope_for_as_long_as_was_recorded() {
    let operations = format!(
        r#"{}, {{"time": 2e-6, "name": "Trace", "duration": 1e-6, "acq_label": "raw",
            "port": "q0:res", "clock": "q0.ro"}}"#,
        get_integration("a", 0.0, "")
    );
    let sequencer = compile_readout(&operations, 2);

    let results = get_results(&sequencer, &get_acquired(1), 2);

    let AcquisitionValues::Iq(samples) = &results["raw"].values else {
        panic!("{:?}", results["raw"]);
    };
    assert_eq!(results["raw"].protocol, AcquisitionProtocol::Trace);
    assert_eq!(samples.len(), 1000);
    assert_eq!(samples[500], Complex64::new(0.25, -0.25));
    assert!(matches!(&results["a"].values, AcquisitionValues::Iq(points) if points.len() == 1));
}

#[test]
fn a_bin_nothing_was_acquired_into_is_nan() {
    let sequencer = compile_readout(&get_integration("a", 0.0, ""), 1);
    let mut acquired = get_acquired(1);
    acquired
        .get_mut("0")
        .unwrap()
        .acquisition
        .bins
        .integration
        .path0[0] = f64::NAN;

    let results = get_results(&sequencer, &acquired, 1);

    let AcquisitionValues::Iq(points) = &results["a"].values else {
        panic!("{:?}", results["a"]);
    };
    assert!(points[0].re.is_nan());
    assert_eq!(
        serde_json::to_string(&results["a"].values).unwrap(),
        "[[null,-0.001]]"
    );
}

#[test]
fn an_acquisition_the_sequencer_does_not_have_is_a_protocol_error() {
    let sequencer = compile_readout(&get_integration("a", 0.0, ""), 1);

    let source = Source {
        acquired: &BTreeMap::new(),
        is_timetag: false,
        scope: None,
    };
    let error = add_results(&mut BTreeMap::new(), &sequencer, &source, 1).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Protocol);
    assert!(error.message.contains("'a'"), "{error}");
}
