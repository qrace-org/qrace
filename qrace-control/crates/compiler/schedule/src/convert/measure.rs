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

//! Measurements, and what they measure into.

use qrace_control_error::{Detail, ErrorKind, Result};
use qrace_control_qasm::ast::{Expression, Measurement, Operand, Span};

use super::bits::BitState;
use super::{BIT_PROTOCOL, Converter, Measured, Place, add_new, get_count, get_error, tracks};
use crate::gate::{DeviceOverrides, GateOperation};

impl Converter<'_> {
    pub(super) fn add_measurement(
        &mut self,
        span: Span,
        measure: &Measurement,
        target: Option<&Operand>,
    ) -> Result<()> {
        let qubits = self.get_measured_qubits(span, measure)?;
        let bits = match target {
            Some(target) => Some(self.registers.get_bits(target, &self.variables)?),
            None => None,
        };
        self.add_measurement_into(span, qubits, bits)
    }

    /// The qubits that `measure <qubits>` is on.
    pub(super) fn get_measured_qubits(
        &mut self,
        span: Span,
        measure: &Measurement,
    ) -> Result<Vec<String>> {
        let Measurement::QuantumMeasurement(measure) = measure else {
            let message = "a measurement that is a call is not converted yet";
            return Err(get_error(ErrorKind::Unsupported, span, message));
        };
        self.registers.get_qubits(&measure.qubit, &self.variables)
    }

    /// Measures qubits into the bits of those labels, or into none.
    pub(super) fn add_measurement_into(
        &mut self,
        span: Span,
        qubits: Vec<String>,
        bits: Option<Vec<String>>,
    ) -> Result<()> {
        if self.add_measurement_by_rules(&qubits, bits.as_deref())? {
            return Ok(());
        }
        self.add_waiting_measurements();
        match bits {
            Some(bits) => self.add_measurement_into_bits(span, &qubits, &bits),
            None => self.add_discarded_measurement(span, &qubits),
        }
    }

    /// Leaves a measurement to the device's rules, and says whether they took it: not if the
    /// program has a `defcal measure`, or the bits are not as many as the qubits.
    fn add_measurement_by_rules(
        &mut self,
        qubits: &[String],
        bits: Option<&[String]>,
    ) -> Result<bool> {
        let is_mismatched = bits.is_some_and(|bits| bits.len() != qubits.len());
        if is_mismatched || self.has_calibrated_measurement() {
            return Ok(false);
        }
        self.add_ruled_measurement(qubits, bits)
    }

    /// Measures qubits and keeps the result in no bit.
    fn add_discarded_measurement(&mut self, span: Span, qubits: &[String]) -> Result<()> {
        self.set_measured(qubits, &[], false);
        if self.has_calibrated_measurement() {
            return self.add_calibrated_measurement(span, qubits, None);
        }
        let measurement = GateOperation::Measure {
            qubits: qubits.to_vec(),
            acq_label: None,
            acq_protocol: None,
            average_segment_repetitions: true,
            feedback_trigger_label: None,
            device_overrides: DeviceOverrides::new(),
        };
        self.tracks
            .add(&mut self.schedule, Some(qubits), measurement);
        Ok(())
    }

    /// Measures each qubit into the bit at its place.
    fn add_measurement_into_bits(
        &mut self,
        span: Span,
        qubits: &[String],
        bits: &[String],
    ) -> Result<()> {
        check_has_bit_per_qubit(span, qubits.len(), bits.len())?;
        if self.has_calibrated_measurement() {
            self.set_measured(qubits, bits, false);
            return self.add_calibrated_measurement(span, qubits, Some(bits));
        }
        // A bit is busy as a qubit is, so that what is measured into it comes in order.
        let mut busy = qubits.to_vec();
        busy.extend(bits.iter().map(|bit| tracks::get_bit_name(bit)));
        let mut measurements = Vec::with_capacity(qubits.len());
        for (qubit, bit) in qubits.iter().zip(bits) {
            measurements.push(GateOperation::Measure {
                qubits: vec![qubit.clone()],
                acq_label: Some(bit.clone()),
                acq_protocol: Some(BIT_PROTOCOL.to_owned()),
                average_segment_repetitions: false,
                feedback_trigger_label: None,
                device_overrides: DeviceOverrides::new(),
            });
        }
        self.add_together(span, &busy, measurements);
        self.set_measured(qubits, bits, true);
        Ok(())
    }

    /// Notes that qubits were measured into bits, each into the one at its place; `has_place`
    /// says that their `Measure` operations are what was last added to the schedule.
    pub(super) fn set_measured(&mut self, qubits: &[String], bits: &[String], has_place: bool) {
        let position = self.schedule.operations.len().saturating_sub(1);
        for (index, qubit) in qubits.iter().enumerate() {
            self.measurements += 1;
            self.last_measurements
                .insert(qubit.clone(), self.measurements);
            let Some(bit) = bits.get(index) else {
                continue;
            };
            let acquisition = self.computation.count_acquisition(bit);
            let place = has_place.then_some(Place {
                schedule_id: self.schedule_id,
                position,
                inner: (qubits.len() > 1).then_some(index),
            });
            let measured = Measured {
                number: self.measurements,
                qubit: qubit.clone(),
                label: bit.clone(),
                place,
                is_conditional: self.conditional_frames.is_some(),
                index: acquisition,
                is_captured: has_place,
            };
            self.bit_values.remove(bit);
            self.computation.bits.remove(bit);
            self.measured.insert(bit.clone(), measured);
        }
    }

    /// `bits = name(arguments);`: a call of a subroutine that returns bits. A measurement it
    /// returns is kept in the bits, and bits it returns are given to them.
    pub(super) fn add_measuring_call(&mut self, call: &Expression, target: &Operand) -> Result<()> {
        let Some((name, arguments)) = self.get_call(call) else {
            return Ok(());
        };
        let bits = self.registers.get_bits(target, &self.variables)?;
        let returned = self.call(call.span, name, arguments, Some(bits.clone()))?;
        // What the subroutine measured is in the bits already.
        if self.has_ended || returned.has_measured {
            return Ok(());
        }
        let states = get_returned_states(call.span, &name.name, returned.bits, bits.len())?;
        let target_name = match target {
            Operand::Identifier(identifier) => &identifier.name,
            Operand::IndexedIdentifier(indexed) => &indexed.name.name,
        };
        self.check_is_unconditional(call.span, &format!("a value given to '{target_name}'"))?;
        self.set_bit_states(&bits, states);
        add_new(&mut self.assigned_bits, bits);
        Ok(())
    }
}

/// Refuses a measurement of qubits into another number of bits.
fn check_has_bit_per_qubit(span: Span, qubit_count: usize, bit_count: usize) -> Result<()> {
    if bit_count == qubit_count {
        return Ok(());
    }
    let message = format!(
        "{} measured into {}",
        get_count(qubit_count, "qubit is", "qubits are"),
        get_count(bit_count, "bit", "bits")
    );
    let detail = Detail::MeasurementSize {
        qubits: qubit_count as u64,
        bits: bit_count as u64,
    };
    Err(get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail))
}

/// What each of the bits that a call of a subroutine returned is, if it returned as many as
/// are given them.
fn get_returned_states(
    span: Span,
    subroutine: &str,
    returned: Option<Vec<BitState>>,
    bit_count: usize,
) -> Result<Vec<BitState>> {
    let invalid = |message: &str| get_error(ErrorKind::InvalidInput, span, message);
    let Some(states) = returned else {
        let message = format!("the subroutine '{subroutine}' ended without the bits it returns");
        return Err(invalid(&message));
    };
    if states.len() != bit_count {
        let message = format!(
            "'{subroutine}' returns {}, and {} given them",
            get_count(states.len(), "bit", "bits"),
            get_count(bit_count, "bit is", "bits are")
        );
        return Err(invalid(&message));
    }
    Ok(states)
}
