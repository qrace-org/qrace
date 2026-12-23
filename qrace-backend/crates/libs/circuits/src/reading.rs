// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! Reads a job's circuit with rfqontrol before it is compiled: whether the device takes it, where
//! its acquisitions go and what its cal blocks and defcals do on the device's frames
//!
//! The circuit is converted and timed as it was written, on a device configuration of the
//! device's qubits and couplers with a stand-in for every calibrated pulse, so that what is
//! refused here does not change with the calibration.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use bcc_config::device_parameters::BackendConfig;
use indexmap::{IndexMap, IndexSet};
use rfqontrol::schedule::{
    self, Complex64, ConversionOptions, LoopStrategy, ProgramSummary, PulseOperation as Op,
    QuantumDevice, Schedule,
};
use rfqontrol::{Detail, qasm};
use serde::{Deserialize, Serialize};

use crate::circuit::{CircuitReadout, Measurement, QasmCircuit};
use crate::configuration::get_reading_config;
use crate::device::parse_qubit_name;
use crate::frame::Frame;
use crate::limits::get_calibrated_frame_frequencies;
use crate::pulses::{PulseOperation, PulseUse};
use crate::refusal::{
    CircuitError, NOT_A_NUMBER, NOT_CAPTURE_V1, Refusal, get_generic_refusal, get_refusal,
};
use crate::waveforms::python_sum;

/// The most operations a circuit may write out, its loops and subroutines counted each time they
/// are run: a Q1 sequencer holds 16384 instructions, and 100000 operations take a few hundred MB
/// to compile
pub const MAX_OPERATIONS: u64 = 100_000;
const UNKEPT_MEASUREMENT: &str = "a measurement that keeps no result is not supported";

/// The line a calibrated pulse is needed on
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum NeedKind {
    Drive,
    Read,
    Coupler,
}

/// A calibrated pulse that a circuit's gates need
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct GateNeed {
    pub kind: NeedKind,
    /// the numbers in the ids of the qubit, or of the coupler's two
    pub qubit_ids: Vec<i64>,
}

/// A circuit as read for a device
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ReadCircuit {
    pub readout: CircuitReadout,
    /// the label of each acquisition channel's results, in the channels' order
    pub labels: Vec<String>,
    /// what its cal blocks and defcals do on the frames; none if it has neither
    pub pulses: Option<PulseUse>,
    /// the calibrated pulses its gates need, in the order they first need them
    pub needs: Vec<GateNeed>,
    /// the published frames it uses, in the order it first uses them
    pub frames: Vec<String>,
    /// why it cannot run although it was read, for the device's limits to refuse in their words
    /// first; none if it can
    pub refusal: Option<String>,
}

/// What a circuit is read with: what of a device's backend config its reading depends on
#[derive(Debug, Clone)]
pub struct ReadingContext {
    qubit_ids: Vec<i64>,
    couplings: Vec<(i64, i64)>,
    calibrated: Result<IndexMap<String, f64>, String>,
    max_clbits: i64,
    dt: f64,
}

/// Reads a circuit of a gate-level job for the device, each circuit qubit i being the device's
/// i-th qubit; see [`ReadingContext::read`]
pub fn read_circuit(
    circuit: &QasmCircuit,
    config: &BackendConfig,
) -> Result<ReadCircuit, CircuitError> {
    ReadingContext::new(config).read(circuit)
}

impl ReadingContext {
    pub fn new(config: &BackendConfig) -> Self {
        let device = &config.device_config;
        Self {
            qubit_ids: device.qubit_numbers(),
            couplings: device
                .qubit_ids_coupler_map()
                .into_iter()
                .map(|(pair, _)| pair)
                .collect(),
            calibrated: get_calibrated_frame_frequencies(config).map_err(|e| e.to_string()),
            max_clbits: config.general_config.max_clbits,
            dt: config.general_config.dt,
        }
    }

    /// Reads a circuit of a gate-level job for the device, each circuit qubit i being the
    /// device's i-th qubit
    ///
    /// What the device's calibration holds, as which qubits are calibrated, is not checked: it
    /// may change before the circuit runs. A circuit that moves a frame below 0 Hz has only that
    /// among its pulses, and a refusal.
    ///
    /// This needs the stack of a [`CircuitPool`](crate::CircuitPool) thread.
    pub fn read(&self, circuit: &QasmCircuit) -> Result<ReadCircuit, CircuitError> {
        let summary = get_summary(circuit)?;
        let num_clbits = self.check_size(circuit, &summary)?;
        check_declarations(&summary)?;

        let (schedule, device_config, missing_frame) = match self.convert(circuit, &summary)? {
            Ok(converted) => converted,
            Err(error) => {
                if let Some(Detail::NegativeFrequency { frame, hertz }) = error.detail.as_deref() {
                    check_num_clbits(circuit, num_clbits)?;
                    return Ok(refused_setting(
                        circuit,
                        num_clbits,
                        frame,
                        *hertz,
                        &error.message,
                    ));
                }
                return Err(raise_refusal(&error, &summary));
            }
        };
        let bits = bit_indices(&summary);
        // a label of a later acquisition takes the place of the earlier, where it was first
        let acquired: IndexMap<&str, Option<&str>> = schedule
            .acquisitions
            .iter()
            .map(|acquisition| (acquisition.label.as_str(), acquisition.bit.as_deref()))
            .collect();
        if acquired
            .values()
            .any(|bit| !bit.is_some_and(|bit| bits.contains_key(bit)))
        {
            return Err(CircuitError::unsupported(UNKEPT_MEASUREMENT));
        }
        check_assignments(&schedule.assigned_bits, &summary)?;
        check_num_clbits(circuit, num_clbits)?;
        let timed = schedule::compile_to_device(&schedule, &device_config)
            .map_err(|error| raise_refusal(&error, &summary))?;

        let dt = self.dt;
        let mut acquisitions: BTreeMap<&str, i64> = BTreeMap::new();
        let mut needs: IndexSet<GateNeed> = IndexSet::new();
        let mut frames: IndexSet<String> = IndexSet::new();
        let mut operations: Vec<PulseOperation> = Vec::new();
        for timed_operation in timed.get_leaf_operations() {
            let op = &timed_operation.operation;
            let duration = schedule::get_duration(op);
            match op {
                Op::ShiftClockPhase { clock, .. } => {
                    let (kind, name) = clock.split_once('.').unwrap_or((clock, ""));
                    if kind == "frame" || kind == "placeholder" {
                        frames.insert(name.to_owned());
                        operations.push(PulseOperation::FrameUse {
                            frame: name.to_owned(),
                        });
                    } else {
                        // a gate's phase shift, on the clock of a qubit's drive
                        needs.insert(GateNeed {
                            kind: NeedKind::Drive,
                            qubit_ids: vec![qubit_id(kind)?],
                        });
                    }
                }
                Op::SetClockFrequency { clock, frequency } => {
                    let name = clock.split_once('.').map_or("", |(_, name)| name);
                    frames.insert(name.to_owned());
                    if let Some(frequency) = frequency {
                        operations.push(PulseOperation::FrequencySetting {
                            frame: name.to_owned(),
                            frequency: *frequency,
                        });
                    }
                }
                Op::SquarePulse { port, .. } | Op::NumericalPulse { port, .. } => {
                    let (kind, name, line) = split_port(port);
                    if kind == "gate" {
                        needs.insert(need(name, line)?);
                    } else {
                        frames.insert(name.to_owned());
                        operations.push(play(name, op, duration, dt)?);
                    }
                }
                Op::IqIntegration {
                    port, acq_label, ..
                }
                | Op::ThresholdedIqIntegration {
                    port, acq_label, ..
                }
                | Op::Trace {
                    port, acq_label, ..
                } => {
                    let (kind, name, line) = split_port(port);
                    if kind == "gate" {
                        needs.insert(need(name, line)?);
                        acquisitions.insert(acq_label, qubit_id(name)?);
                    } else {
                        frames.insert(name.to_owned());
                        let qubit = check_capture(name, op)?;
                        operations.push(PulseOperation::Capture {
                            frame: name.to_owned(),
                            duration,
                        });
                        acquisitions.insert(acq_label, qubit);
                    }
                }
                _ => {}
            }
        }

        if let Some(missing) = missing_frame
            && !frames.contains(&missing)
        {
            // only delayed or barred, which leaves no operation to show it
            frames.insert(missing.clone());
            operations.push(PulseOperation::FrameUse { frame: missing });
        }

        let measurements = acquired
            .iter()
            .map(|(label, bit)| {
                let qubit_id = *acquisitions
                    .get(label)
                    .ok_or_else(|| CircuitError::Internal(format!("'{label}'")))?;
                let clbit = bit
                    .and_then(|bit| bits.get(bit))
                    .copied()
                    .ok_or_else(|| CircuitError::Internal(format!("'{label}'")))?;
                Ok(Measurement { qubit_id, clbit })
            })
            .collect::<Result<Vec<_>, CircuitError>>()?;
        let blocks = &schedule.calibration_blocks;
        Ok(ReadCircuit {
            readout: CircuitReadout {
                name: circuit.name.clone(),
                num_clbits,
                measurements,
            },
            labels: acquired.keys().map(|label| (*label).to_owned()).collect(),
            pulses: (!blocks.is_empty()).then(|| PulseUse {
                operations,
                duration: python_sum(blocks.iter().map(|block| block.duration)),
            }),
            needs: needs.into_iter().collect(),
            frames: frames.into_iter().collect(),
            refusal: None,
        })
    }

    /// Checks the circuit's qubits and classical bits are within the device's, counted without
    /// making its registers, and gets the number of its classical bits
    fn check_size(
        &self,
        circuit: &QasmCircuit,
        summary: &ProgramSummary,
    ) -> Result<u64, CircuitError> {
        let sum = |registers: &[schedule::RegisterSummary]| {
            registers
                .iter()
                .filter(|register| register.is_global)
                .map(|register| u128::from(register.size))
                .sum::<u128>()
        };
        let highest = summary
            .highest_hardware_qubit
            .map_or(0, |highest| u128::from(highest) + 1);
        let num_qubits = sum(&summary.qubit_registers).max(highest);
        let max_qubits = self.qubit_ids.len() as u128;
        let name = &circuit.name;
        if num_qubits > max_qubits {
            return Err(CircuitError::unsupported(format!(
                "circuit {name} has {num_qubits} qubits, but the device has {max_qubits}"
            )));
        }
        let num_clbits = sum(&summary.bit_registers);
        let max_clbits = self.max_clbits;
        if num_clbits > max_clbits.max(0) as u128 {
            return Err(CircuitError::unsupported(format!(
                "circuit {name} has {num_clbits} classical bits, but the device takes at most \
                 {max_clbits}"
            )));
        }
        Ok(num_clbits as u64)
    }

    /// Converts the circuit for the device's calibrated frames; if it uses a frame of the
    /// device's that is not calibrated, converts it again with a stand-in for each, for the
    /// device's limits to refuse. The inner error is rfqontrol's.
    #[expect(clippy::type_complexity)]
    fn convert(
        &self,
        circuit: &QasmCircuit,
        summary: &ProgramSummary,
    ) -> Result<
        Result<(Schedule, Arc<QuantumDevice>, Option<String>), rfqontrol::Error>,
        CircuitError,
    > {
        let calibrated = self
            .calibrated
            .as_ref()
            .map_err(|message| CircuitError::Internal(message.clone()))?;
        let mut frames: Vec<(String, String, f64)> = calibrated
            .iter()
            .map(|(name, frequency)| (name.clone(), format!("frame:{name}"), *frequency))
            .collect();
        let attempt = |frames: &[(String, String, f64)]| {
            let device = get_reading_config(&self.qubit_ids, &self.couplings, frames)?;
            let schedule = self.schedule(circuit, &device)?;
            Ok::<_, rfqontrol::Error>((schedule, device))
        };
        match attempt(&frames) {
            Ok((schedule, device)) => Ok(Ok((schedule, device, None))),
            Err(error) => {
                let missing =
                    unknown_frame(&error, summary).filter(|name| Frame::is_canonical(name));
                let Some(missing) = missing else {
                    return Ok(Err(error));
                };
                frames.extend(
                    summary
                        .frames
                        .iter()
                        .filter(|name| !calibrated.contains_key(*name) && Frame::is_canonical(name))
                        .map(|name| (name.clone(), format!("placeholder:{name}"), 1e9)),
                );
                Ok(attempt(&frames).map(|(schedule, device)| (schedule, device, Some(missing))))
            }
        }
    }

    fn schedule(
        &self,
        circuit: &QasmCircuit,
        device: &QuantumDevice,
    ) -> Result<Schedule, rfqontrol::Error> {
        let program = qasm::parse(&circuit.qasm)?;
        let mut options = ConversionOptions::default();
        options.time_step = Some(self.dt);
        options.loop_strategy = Some(LoopStrategy::Unrolled);
        options.device = Some(device.clone());
        options.max_operations = Some(MAX_OPERATIONS);
        schedule::convert_to_schedule_with(&program, &options)
    }
}

/// A circuit that moves a frame below 0 Hz, which rfqontrol does not convert, as the setting of
/// the frame's frequency alone: the device's limits are on how far a frame moves, and say that it
/// is too far
fn refused_setting(
    circuit: &QasmCircuit,
    num_clbits: u64,
    frame: &str,
    hertz: f64,
    reason: &str,
) -> ReadCircuit {
    ReadCircuit {
        readout: CircuitReadout {
            name: circuit.name.clone(),
            num_clbits,
            measurements: Vec::new(),
        },
        labels: Vec::new(),
        pulses: Some(PulseUse {
            operations: vec![PulseOperation::FrequencySetting {
                frame: frame.to_owned(),
                frequency: hertz,
            }],
            duration: 0.0,
        }),
        needs: Vec::new(),
        frames: vec![frame.to_owned()],
        refusal: Some(format!("rfqontrol refuses the circuit: {reason}")),
    }
}

fn check_num_clbits(circuit: &QasmCircuit, num_clbits: u64) -> Result<(), CircuitError> {
    match circuit.num_clbits {
        Some(declared) if declared != num_clbits => Err(CircuitError::unsupported(format!(
            "circuit {} declares {declared} classical bits, but its OpenQASM has {num_clbits}",
            circuit.name
        ))),
        _ => Ok(()),
    }
}

/// What the circuit declares
fn get_summary(circuit: &QasmCircuit) -> Result<ProgramSummary, CircuitError> {
    schedule::inspect_program(&circuit.qasm, &BTreeMap::new()).map_err(|error| {
        match error.detail.as_deref() {
            Some(
                detail @ (Detail::MissingInclude { .. }
                | Detail::RegisterSize { .. }
                | Detail::Computation { .. }),
            ) => {
                return get_refusal(detail).map_or_else(
                    || CircuitError::unsupported(get_generic_refusal(&error)),
                    CircuitError::unsupported,
                );
            }
            // what is evaluated here is a register's size
            Some(Detail::UnknownValue { .. }) => return CircuitError::unsupported(NOT_A_NUMBER),
            _ => {}
        }
        let prefix = format!("circuit {} is not valid OpenQASM 3", circuit.name);
        let reason = &error.message;
        match error.position {
            None => CircuitError::unsupported(format!("{prefix}: {reason}")),
            Some(position) => {
                // rfqontrol counts columns from 1, the job's errors from 0
                let column = position.column.saturating_sub(1);
                CircuitError::Unsupported(Refusal {
                    message: format!(
                        "{prefix}: line {}, column {column}: {reason}",
                        position.line
                    ),
                    line: Some(position.line),
                    column: Some(column),
                })
            }
        }
    })
}

/// Refuses the defcals and externs the device takes none of
fn check_declarations(summary: &ProgramSummary) -> Result<(), CircuitError> {
    for calibration in &summary.calibrations {
        if !calibration
            .qubits
            .iter()
            .all(|qubit| qubit.starts_with('$'))
        {
            return Err(CircuitError::unsupported(
                "a defcal of other than physical qubits, as $0, is not supported",
            ));
        }
        if calibration.has_result || calibration.name == "measure" {
            return Err(CircuitError::unsupported(
                "a defcal with a result, as of measure, is not supported",
            ));
        }
        if calibration.name == "reset" {
            return Err(CircuitError::unsupported(
                "a defcal of reset is not supported",
            ));
        }
    }
    for external in &summary.externs {
        if ["capture_v0", "capture_v2", "capture_v3"].contains(&external.name.as_str()) {
            return Err(CircuitError::unsupported(format!(
                "extern {} is not supported",
                external.name
            )));
        }
    }
    Ok(())
}

/// Refuses an assignment to a classical bit of other than what is measured into it, which
/// rfqontrol leaves out of the results
fn check_assignments(assigned: &[String], summary: &ProgramSummary) -> Result<(), CircuitError> {
    let names: BTreeSet<&str> = summary
        .bit_registers
        .iter()
        .filter(|register| register.is_global)
        .map(|register| register.name.as_str())
        .collect();
    if assigned
        .iter()
        .any(|bit| names.contains(bit.split('[').next().unwrap_or(bit)))
    {
        return Err(CircuitError::unsupported(
            "an assignment to a classical bit is not supported: a job's results are what is \
             measured into its bits",
        ));
    }
    Ok(())
}

/// The name rfqontrol takes for no frame of the device, if that is why it refuses the circuit: a
/// delay or barrier of such a name it takes for one of a qubit
fn unknown_frame(error: &rfqontrol::Error, summary: &ProgramSummary) -> Option<String> {
    match error.detail.as_deref()? {
        Detail::UnknownFrame { name } => Some(name.clone()),
        Detail::UndeclaredQubit { name } if summary.frames.contains(name) => Some(name.clone()),
        _ => None,
    }
}

/// A circuit that rfqontrol refuses, in the backend's words where the device's users have been
/// told the reason in them
fn raise_refusal(error: &rfqontrol::Error, summary: &ProgramSummary) -> CircuitError {
    let message = match unknown_frame(error, summary) {
        Some(name) => get_refusal(&Detail::UnknownFrame { name }),
        None => error.detail.as_deref().and_then(get_refusal),
    };
    CircuitError::unsupported(message.unwrap_or_else(|| get_generic_refusal(error)))
}

/// The index of each classical bit of the program's global registers, by the names rfqontrol
/// gives it, as c or c[1]; a name a local register shares is left out
fn bit_indices(summary: &ProgramSummary) -> BTreeMap<String, u64> {
    let local: BTreeSet<&str> = summary
        .bit_registers
        .iter()
        .filter(|register| !register.is_global)
        .map(|register| register.name.as_str())
        .collect();
    let mut indices = BTreeMap::new();
    let mut first = 0;
    for register in summary.bit_registers.iter().filter(|r| r.is_global) {
        if !local.contains(register.name.as_str()) {
            if register.size == 1 {
                indices.insert(register.name.clone(), first);
            }
            for index in 0..register.size {
                indices.insert(format!("{}[{index}]", register.name), first + index);
            }
        }
        first += register.size;
    }
    indices
}

/// The number in the qubit's element name, e.g. 6 of q06
fn qubit_id(element: &str) -> Result<i64, CircuitError> {
    parse_qubit_name(element).ok_or_else(|| {
        CircuitError::Internal(format!(
            "invalid literal for int() with base 10: '{}'",
            element.trim_start_matches('q')
        ))
    })
}

/// The kind, name and line of a port `kind:name:line`
fn split_port(port: &str) -> (&str, &str, &str) {
    let mut parts = port.split(':');
    let kind = parts.next().unwrap_or_default();
    let name = parts.next().unwrap_or_default();
    (kind, name, parts.next().unwrap_or_default())
}

/// The calibrated pulse a gate's pulse on the element's line needs
fn need(name: &str, line: &str) -> Result<GateNeed, CircuitError> {
    if line == "fl" {
        let qubit_ids = name.split('_').map(qubit_id).collect::<Result<_, _>>()?;
        return Ok(GateNeed {
            kind: NeedKind::Coupler,
            qubit_ids,
        });
    }
    Ok(GateNeed {
        kind: if line == "mw" {
            NeedKind::Drive
        } else {
            NeedKind::Read
        },
        qubit_ids: vec![qubit_id(name)?],
    })
}

/// The play of a pulse on a frame
fn play(name: &str, pulse: &Op, duration: f64, dt: f64) -> Result<PulseOperation, CircuitError> {
    let (num_samples, peak, total) = match pulse {
        Op::SquarePulse { amplitude, .. } => {
            let samples = (duration / dt).round_ties_even();
            let peak = amplitude.re.hypot(amplitude.im);
            (samples.max(0.0) as u64, peak, samples * (peak * peak))
        }
        Op::NumericalPulse {
            samples, amplitude, ..
        } => {
            // its last sample is there for the last one's time to end at
            let kept = samples.len().saturating_sub(1);
            let magnitudes: Vec<f64> = samples[..kept]
                .iter()
                .map(|sample| magnitude(sample * amplitude))
                .collect();
            if magnitudes.is_empty() {
                return Err(CircuitError::Internal(
                    "zero-size array to reduction operation maximum which has no identity"
                        .to_owned(),
                ));
            }
            let peak = magnitudes
                .iter()
                .copied()
                .fold(f64::NEG_INFINITY, |max, x| {
                    if x > max || x.is_nan() { x } else { max }
                });
            let squares: Vec<f64> = magnitudes.iter().map(|x| x * x).collect();
            (kept as u64, peak, pairwise_sum(&squares))
        }
        _ => return Err(CircuitError::Internal("not a pulse".to_owned())),
    };
    if peak > 1.0 + 1e-9 {
        return Err(CircuitError::unsupported(
            "a waveform has samples of a magnitude beyond 1",
        ));
    }
    Ok(PulseOperation::Play {
        frame: name.to_owned(),
        num_samples,
        peak,
        energy: total * dt,
    })
}

/// numpy's absolute value of a complex number, which the energies and peaks are got with; it
/// differs from `hypot` in the last bit of many
fn magnitude(value: Complex64) -> f64 {
    let (re, im) = (value.re.abs(), value.im.abs());
    let (larger, smaller) = (re.max(im), re.min(im));
    if larger == 0.0 || !larger.is_finite() {
        return value.re.hypot(value.im);
    }
    let ratio = smaller / larger;
    ratio.mul_add(ratio, 1.0).sqrt() * larger
}

/// numpy's sum of floats, which adds in pairs
fn pairwise_sum(values: &[f64]) -> f64 {
    let count = values.len();
    if count < 8 {
        return values.iter().fold(0.0, |total, value| total + value);
    }
    if count <= 128 {
        let mut parts = [0.0; 8];
        parts.copy_from_slice(&values[..8]);
        let mut index = 8;
        while index < count - count % 8 {
            for (part, value) in parts.iter_mut().zip(&values[index..index + 8]) {
                *part += value;
            }
            index += 8;
        }
        let total = ((parts[0] + parts[1]) + (parts[2] + parts[3]))
            + ((parts[4] + parts[5]) + (parts[6] + parts[7]));
        return values[index..]
            .iter()
            .fold(total, |total, value| total + value);
    }
    let half = count / 2;
    let half = half - half % 8;
    pairwise_sum(&values[..half]) + pairwise_sum(&values[half..])
}

/// Refuses a capture on a frame that is not capture_v1's of a readout frame, and gets the
/// frame's qubit
fn check_capture(name: &str, capture: &Op) -> Result<i64, CircuitError> {
    if !matches!(capture, Op::IqIntegration { .. }) {
        return Err(CircuitError::unsupported(NOT_CAPTURE_V1));
    }
    let frame = Frame::from_name(name)
        .ok_or_else(|| CircuitError::Internal(format!("{name} is not a frame's name")))?;
    if frame.kind != bcc_config::device_parameters::FrameKind::Readout {
        return Err(CircuitError::unsupported(
            "capture_v1 takes a readout frame and a duration, as capture_v1(q12_readout, 2us)",
        ));
    }
    Ok(frame.qubit_ids[0])
}
