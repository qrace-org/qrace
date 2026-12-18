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

//! What a run measured, by acquisition label: raw bins and traces turned into values, as
//! qblox-scheduler's instrument coordinator turns them.

use std::collections::BTreeMap;

use rfqontrol_error::{Error, ErrorKind, Result};
use rfqontrol_schedule::Complex64;
use serde::{Serialize, Serializer};

use crate::compile::{
    AcquisitionMapping, AcquisitionProtocol, BinMode, ClusterInstructions, SequencerInstructions,
};
use crate::transport::{Acquisition, Cluster};

/// What the acquisitions of one label measured.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct AcquisitionResult {
    pub protocol: AcquisitionProtocol,
    pub bin_mode: BinMode,
    /// How many repetitions `values` holds: 1 if they were averaged into one.
    pub repetitions: u32,
    /// Repetition by repetition; within one, the label's acquisitions in the order they come
    /// in the schedule. A trace is one value per nanosecond instead.
    pub values: AcquisitionValues,
}

/// A value nothing was acquired for is NaN.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum AcquisitionValues {
    /// Points in the IQ plane. In JSON each is `[I, Q]`.
    Iq(#[serde(serialize_with = "serialize_points")] Vec<Complex64>),
    /// 0 or 1 per acquisition; averaged over repetitions, the fraction that were 1.
    Thresholded(Vec<f64>),
}

impl Cluster {
    /// Fetches what a run of the instructions measured, by acquisition label. Call it after
    /// [`Cluster::wait_done`].
    pub fn get_results(
        &mut self,
        instructions: &ClusterInstructions,
    ) -> Result<BTreeMap<String, AcquisitionResult>> {
        let mut results = BTreeMap::new();
        for (slot, module) in &instructions.modules {
            for (index, sequencer) in &module.sequencers {
                if sequencer.acq_hardware_mapping.is_empty() {
                    continue;
                }
                let acquired = self.get_acquisitions(*slot, *index)?;
                add_results(&mut results, sequencer, &acquired, instructions.repetitions)?;
            }
        }
        Ok(results)
    }
}

/// Adds the results of one sequencer's labels, from what the sequencer acquired.
fn add_results(
    results: &mut BTreeMap<String, AcquisitionResult>,
    sequencer: &SequencerInstructions,
    acquired: &BTreeMap<String, Acquisition>,
    repetitions: u32,
) -> Result<()> {
    let mut labels: Vec<&str> = Vec::new();
    for mapping in &sequencer.acq_hardware_mapping {
        if !labels.contains(&mapping.acq_label.as_str()) {
            labels.push(&mapping.acq_label);
        }
    }
    // A sequencer integrates over one length, and records a trace of that length.
    let length = sequencer.settings.integration_length_acq.unwrap_or(0);
    for label in labels {
        let mappings: Vec<&AcquisitionMapping> = sequencer
            .acq_hardware_mapping
            .iter()
            .filter(|mapping| mapping.acq_label == label)
            .collect();
        let first = mappings[0];
        let stored_repetitions = match first.bin_mode {
            BinMode::Append => repetitions,
            BinMode::Average => 1,
        };
        let values = if first.protocol == AcquisitionProtocol::Trace {
            get_trace(get_acquisition(acquired, first)?, length)
        } else {
            get_binned_values(acquired, &mappings, stored_repetitions, length)?
        };
        results.insert(
            label.to_owned(),
            AcquisitionResult {
                protocol: first.protocol,
                bin_mode: first.bin_mode,
                repetitions: stored_repetitions,
                values,
            },
        );
    }
    Ok(())
}

fn get_binned_values(
    acquired: &BTreeMap<String, Acquisition>,
    mappings: &[&AcquisitionMapping],
    repetitions: u32,
    integration_length: u32,
) -> Result<AcquisitionValues> {
    let is_thresholded = mappings[0].protocol == AcquisitionProtocol::ThresholdedIqIntegration;
    let mut points = Vec::new();
    let mut thresholded = Vec::new();
    for repetition in 0..repetitions {
        for mapping in mappings {
            let bins = &get_acquisition(acquired, mapping)?.acquisition.bins;
            let bin = (mapping.qblox_acq_bin + repetition * mapping.bins_per_repetition) as usize;
            let get_bin = |values: &[f64]| values.get(bin).copied().unwrap_or(f64::NAN);
            if is_thresholded {
                thresholded.push(get_bin(&bins.threshold));
                continue;
            }
            let point = Complex64::new(
                get_bin(&bins.integration.path0),
                get_bin(&bins.integration.path1),
            );
            // An integration against weights is already scaled by them.
            let divisor = match mapping.protocol {
                AcquisitionProtocol::SsbIntegrationComplex => f64::from(integration_length),
                _ => 1.0,
            };
            points.push(point / divisor);
        }
    }
    Ok(if is_thresholded {
        AcquisitionValues::Thresholded(thresholded)
    } else {
        AcquisitionValues::Iq(points)
    })
}

/// The first `length` samples of the scope, one per nanosecond.
fn get_trace(acquisition: &Acquisition, length: u32) -> AcquisitionValues {
    let scope = &acquisition.acquisition.scope;
    AcquisitionValues::Iq(
        scope
            .path0
            .data
            .iter()
            .zip(&scope.path1.data)
            .take(length as usize)
            .map(|(path0, path1)| Complex64::new(*path0, *path1))
            .collect(),
    )
}

fn get_acquisition<'a>(
    acquired: &'a BTreeMap<String, Acquisition>,
    mapping: &AcquisitionMapping,
) -> Result<&'a Acquisition> {
    let name = mapping.qblox_acq_index.to_string();
    acquired.get(&name).ok_or_else(|| {
        Error::new(
            ErrorKind::Protocol,
            format!(
                "the sequencer has no acquisition '{name}', which holds '{}'; were the \
                 instructions prepared?",
                mapping.acq_label
            ),
        )
    })
}

fn serialize_points<S: Serializer>(
    points: &[Complex64],
    serializer: S,
) -> std::result::Result<S::Ok, S::Error> {
    serializer.collect_seq(points.iter().map(|point| [point.re, point.im]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::compile::compile;
    use crate::config::HardwareConfig;
    use crate::transport::{AcquisitionData, Bins, Integration, Scope, ScopePath};
    use rfqontrol_schedule::TimedSchedule;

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

    fn get_results(
        sequencer: &SequencerInstructions,
        acquired: &BTreeMap<String, Acquisition>,
        repetitions: u32,
    ) -> BTreeMap<String, AcquisitionResult> {
        let mut results = BTreeMap::new();
        add_results(&mut results, sequencer, acquired, repetitions).unwrap();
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

        let error = add_results(&mut BTreeMap::new(), &sequencer, &BTreeMap::new(), 1).unwrap_err();

        assert_eq!(error.kind, ErrorKind::Protocol);
        assert!(error.message.contains("'a'"), "{error}");
    }
}
