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

//! Measurements, and the acquisitions their protocols take.

use crate::error::{Error, ErrorKind, Result};
use num_complex::Complex64;

use super::{Target, get_block_of, get_error};
use crate::schedule::compile::{Item, Node};
use crate::schedule::pulse::PulseOperation;
use crate::schedule::untimed::ReferencePoint;

pub(super) const MEASURE_OVERRIDES: &[&str] = &[
    "pulse_amp",
    "pulse_duration",
    "acq_delay",
    "acq_duration",
    "acq_rotation",
    "acq_threshold",
    "reset_clock_phase",
    "port",
    "clock",
];

pub(super) const SUPPORTED_PULSE_TYPE: &str = "SquarePulse";

pub(super) const DEFAULT_PROTOCOL: &str = "IQIntegration";

pub(super) const THRESHOLDED_PROTOCOL: &str = "ThresholdedIQIntegration";

/// Protocols of qblox-scheduler that a `Measure` cannot ask for here.
pub(super) const UNSUPPORTED_PROTOCOLS: &[&str] = &[
    "IQIntegrationMixed",
    "ThresholdedIQIntegrationMixed",
    "LongTimeTrace",
];

/// Protocols that are acquisitions of their own and never those of a `Measure`, in
/// qblox-scheduler too.
pub(super) const PROTOCOLS_OF_AN_OPERATION: &[&str] = &[
    "Timetag",
    "TimetagTrace",
    "TriggerCount",
    "TriggerCountDistribution",
    "ThresholdedTriggerCount",
];

/// What a `Measure` says besides its qubits.
///
/// `'a`: the texts are borrowed from the gate rather than copied.
pub(super) struct Acquisition<'a> {
    pub(super) label: Option<&'a str>,
    pub(super) protocol: &'a str,
    pub(super) is_averaged: bool,
    pub(super) feedback_trigger_label: Option<&'a str>,
}

/// A readout pulse, and an acquisition that starts `acq_delay` after the pulse does.
pub(super) fn get_measurement(target: &Target, acquisition: &Acquisition) -> Result<Node> {
    let measure = &target.element.measure;
    check_pulse_type(target)?;
    let readout = target.element.ports.readout.clone();
    let port = target.get_text(
        "port",
        readout.unwrap_or_else(|| format!("{}:res", target.qubit)),
    )?;
    let clock = target.get_text("clock", format!("{}.ro", target.qubit))?;
    let pulse = get_readout_pulse(target, port.clone(), clock.clone())?;

    let mut items = Vec::with_capacity(3);
    if target.get_flag("reset_clock_phase", measure.reset_clock_phase)? {
        let reset = PulseOperation::ResetClockPhase {
            clock: clock.clone(),
        };
        items.push(Item::new(Node::Operation(reset)));
    }
    items.push(Item {
        ref_pt: ReferencePoint::Start,
        ..Item::new(Node::Operation(pulse))
    });
    let acq_delay = target.get_number("acq_delay", measure.acq_delay, "measure.acq_delay")?;
    let acquiring = get_acquisition(target, acquisition, port, clock)?;
    items.push(Item {
        ref_pt: ReferencePoint::Start,
        rel_time: acq_delay,
        ..Item::new(Node::Operation(acquiring))
    });
    Ok(Node::Block(get_block_of("dispersive_measurement", items)))
}

/// Refuses a readout pulse of a type that is not supported.
fn check_pulse_type(target: &Target) -> Result<()> {
    let pulse_type = &target.element.measure.pulse_type;
    if pulse_type != SUPPORTED_PULSE_TYPE {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "'measure.pulse_type' of '{}' is '{pulse_type}'; only '{SUPPORTED_PULSE_TYPE}' \
                 is supported",
                target.qubit
            ),
        ));
    }
    Ok(())
}

/// The square pulse that reads the qubit out.
fn get_readout_pulse(target: &Target, port: String, clock: String) -> Result<PulseOperation> {
    let measure = &target.element.measure;
    let amplitude = target.get_number("pulse_amp", measure.pulse_amp, "measure.pulse_amp")?;
    let duration = target.get_number(
        "pulse_duration",
        measure.pulse_duration,
        "measure.pulse_duration",
    )?;
    Ok(PulseOperation::SquarePulse {
        amplitude: Complex64::new(amplitude, 0.0),
        duration,
        port,
        clock,
        phase: 0.0,
    })
}

pub(super) fn get_acquisition(
    target: &Target,
    acquisition: &Acquisition,
    port: String,
    clock: String,
) -> Result<PulseOperation> {
    let measure = &target.element.measure;
    let duration = target.get_number(
        "acq_duration",
        measure.integration_time,
        "measure.integration_time",
    )?;
    let acq_label = acquisition.label.unwrap_or(&measure.acq_label).to_owned();
    let average_segment_repetitions = acquisition.is_averaged;
    match acquisition.protocol {
        "IQIntegration" | "SSBIntegrationComplex" => Ok(PulseOperation::IqIntegration {
            port,
            clock,
            duration: Some(duration),
            acq_label,
            weights_a: None,
            weights_b: None,
            average_segment_repetitions,
        }),
        "NumericalSeparatedWeightedIntegration" => {
            if measure.acq_weights_a.is_empty() || measure.acq_weights_b.is_empty() {
                return Err(get_error(format!(
                    "Measure with the protocol '{}' needs 'measure.acq_weights_a' and \
                     'measure.acq_weights_b' of '{}', which the device configuration does not set",
                    acquisition.protocol, target.qubit
                )));
            }
            Ok(PulseOperation::IqIntegration {
                port,
                clock,
                duration: Some(duration),
                acq_label,
                weights_a: Some(measure.acq_weights_a.clone()),
                weights_b: Some(measure.acq_weights_b.clone()),
                average_segment_repetitions,
            })
        }
        THRESHOLDED_PROTOCOL => Ok(PulseOperation::ThresholdedIqIntegration {
            port,
            clock,
            duration,
            acq_label,
            acq_rotation: target.get_number(
                "acq_rotation",
                Some(measure.acq_rotation.unwrap_or(0.0)),
                "",
            )?,
            acq_threshold: target.get_number(
                "acq_threshold",
                Some(measure.acq_threshold.unwrap_or(0.0)),
                "",
            )?,
            average_segment_repetitions,
            feedback_trigger_label: acquisition.feedback_trigger_label.map(str::to_owned),
        }),
        "Trace" => Ok(PulseOperation::Trace {
            duration,
            port,
            clock,
            acq_label,
        }),
        protocol => Err(get_protocol_error(protocol)),
    }
}

/// Why a `Measure` cannot have a protocol.
fn get_protocol_error(protocol: &str) -> Error {
    if UNSUPPORTED_PROTOCOLS.contains(&protocol) {
        return Error::new(
            ErrorKind::Unsupported,
            format!("Measure with the protocol '{protocol}' is not supported"),
        );
    }
    if PROTOCOLS_OF_AN_OPERATION.contains(&protocol) {
        return get_error(format!(
            "Measure is not done with the protocol '{protocol}': add a '{protocol}' operation \
             to the schedule itself"
        ));
    }
    get_error(format!("Measure has no protocol named '{protocol}'"))
}
