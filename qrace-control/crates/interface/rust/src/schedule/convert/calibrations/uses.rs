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

//! What a `defcal` is used for: a gate, a `measure` or a `reset` on the qubits it is for.

use crate::error::{Detail, Error, ErrorKind, Result};
use crate::qasm::ast::{Operand, Span};

use super::captures::BIT_CAPTURE;
use super::get_list;
use crate::schedule::convert::values::Value;
use crate::schedule::convert::{
    BIT_PROTOCOL, Converter, Place, expand, gates, get_arity_error, get_error, get_repeated, tracks,
};
use crate::schedule::gate::{DeviceOverrides, GateOperation, QubitsGate};

const MEASURE: &str = "measure";

const RESET: &str = "reset";

/// The angles of a gate, and for each set of qubits it is on, the qubits and the number of
/// its `defcal`.
type Calibrated = (Vec<f64>, Vec<(Vec<String>, Option<usize>)>);

impl Converter<'_> {
    /// Adds a gate by its `defcal`s, on each qubit of a register that one is for and as it
    /// is added without where none is. Says whether it did: it does not if no `defcal` is
    /// for any of the qubits.
    pub(in crate::schedule::convert) fn add_calibrated_gate(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        operands: &[Operand],
    ) -> Result<bool> {
        let Some(found) = self.find_calibrations(span, gate, values, operands)? else {
            return Ok(false);
        };
        let (angles, places) = &*found;
        for (qubits, found) in places {
            self.add_on_qubits(span, gate, values, angles, qubits, *found)?;
        }
        Ok(true)
    }

    /// Adds a gate on one set of qubits: by the `defcal` of that number, if there is one.
    fn add_on_qubits(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        angles: &[f64],
        qubits: &[String],
        found: Option<usize>,
    ) -> Result<()> {
        check_are_distinct(span, gate, qubits)?;
        match found {
            Some(index) => self
                .run_calibration(span, index, values, qubits, None, None)
                .map(|_| ()),
            None => self.add_without_calibration(span, gate, angles, qubits),
        }
    }

    /// Adds a gate on qubits that none of its `defcal`s is for.
    #[inline(never)]
    fn add_without_calibration(
        &mut self,
        span: Span,
        gate: &str,
        angles: &[f64],
        qubits: &[String],
    ) -> Result<()> {
        if angles.iter().any(|angle| !angle.to_degrees().is_finite()) {
            let message = format!(
                "'{gate}' has no 'defcal' for {}, and without one its arguments are angles",
                get_list(qubits)
            );
            return Err(get_error(ErrorKind::InvalidInput, span, &message));
        }
        self.add_uncalibrated_gate(span, gate, angles, qubits)
    }

    /// The angles of a gate, and for each set of qubits it is on the number of its `defcal`;
    /// none if the gate is not to be added by its `defcal`s.
    #[inline(never)]
    fn find_calibrations(
        &mut self,
        span: Span,
        gate: &str,
        values: &[Value],
        operands: &[Operand],
    ) -> Result<Option<Box<Calibrated>>> {
        let angles: Vec<f64> = values.iter().map(get_angle).collect();
        let mut registers = Vec::new();
        for operand in operands {
            registers.push(self.registers.get_qubits(operand, &self.variables)?);
        }
        let count = registers.iter().map(Vec::len).max().unwrap_or(0);
        let is_uneven = registers
            .iter()
            .any(|qubits| qubits.len() != 1 && qubits.len() != count);
        if count == 0 || is_uneven {
            // The gate has no `defcal` for qubits written like this; what is wrong with
            // them is said where the gate is added without one.
            return Ok(None);
        }
        let mut places = Vec::with_capacity(count);
        for index in 0..count {
            // One qubit goes with each qubit of the registers beside it.
            let qubits: Vec<String> = registers
                .iter()
                .map(|qubits| qubits[index % qubits.len()].clone())
                .collect();
            let found = self.pulses.find_calibration(gate, &angles, &qubits);
            places.push((qubits, found));
        }
        if places.iter().all(|(_, found)| found.is_none()) {
            if expand::get_counts(gate).is_some() || self.definitions.contains_key(gate) {
                return Ok(None);
            }
            let given = (angles.len(), operands.len());
            return Err(self.get_no_calibration(span, gate, given, &places[0].0));
        }
        Ok(Some(Box::new((angles, places))))
    }

    /// The error of a gate that only a `defcal` defines, which none of them is for. `given`
    /// is how many angles and operands it has.
    fn get_no_calibration(
        &self,
        span: Span,
        gate: &str,
        given: (usize, usize),
        qubits: &[String],
    ) -> Error {
        let message = format!(
            "no 'defcal' of '{gate}' is for {} with {}",
            get_list(qubits),
            match given.0 {
                1 => "1 angle".to_owned(),
                count => format!("{count} angles"),
            }
        );
        // As many as the last `defcal` of the gate takes, unless one takes what is given.
        let takes = self.pulses.get_arity(gate, given);
        match takes.filter(|takes| *takes != given) {
            Some(takes) => get_arity_error(span, gate, takes, given, &message),
            None => {
                let detail = Detail::NoCalibration {
                    gate: gate.to_owned(),
                    qubits: qubits.to_vec(),
                };
                get_error(ErrorKind::InvalidInput, span, &message).with_detail(detail)
            }
        }
    }

    /// Adds a gate that has a `defcal` for other qubits than these.
    fn add_uncalibrated_gate(
        &mut self,
        span: Span,
        gate: &str,
        angles: &[f64],
        qubits: &[String],
    ) -> Result<()> {
        match qubits {
            [qubit] if gates::get_angle_count(gate) == Some(angles.len()) => {
                self.add_one_qubit_gate(gate, angles, qubit);
                Ok(())
            }
            [control, target] if gates::is_on_two_qubits(gate) && angles.is_empty() => {
                let operation = gates::get_two_qubit_gate(gate, control, target);
                self.tracks.add(&mut self.schedule, Some(qubits), operation);
                Ok(())
            }
            _ => {
                let message = format!(
                    "'{gate}' has a 'defcal' for some of the qubits it is on here and not for \
                     {}; apply it to those in a statement of their own",
                    get_list(qubits)
                );
                Err(get_error(ErrorKind::Unsupported, span, &message))
            }
        }
    }

    /// Whether the program has a `defcal measure`.
    pub(in crate::schedule::convert) fn has_calibrated_measurement(&self) -> bool {
        self.pulses.has_calibration(MEASURE)
    }

    /// Measures each qubit by its `defcal measure`, or as it is measured without where it
    /// has none. What is measured is kept under the bit's name, or the qubit's with no bit.
    ///
    /// The qubits of a register are one unit: they start together, and are held until the
    /// last of them is done.
    pub(in crate::schedule::convert) fn add_calibrated_measurement(
        &mut self,
        span: Span,
        qubits: &[String],
        bits: Option<&[String]>,
    ) -> Result<()> {
        let mut unit = qubits.to_vec();
        if let Some(bits) = bits {
            unit.extend(bits.iter().map(|bit| tracks::get_bit_name(bit)));
        }
        self.tracks.align(Some(&unit));
        for (index, qubit) in qubits.iter().enumerate() {
            let bit = bits.map(|bits| bits[index].as_str());
            let on_qubit = std::slice::from_ref(qubit);
            match self.pulses.find_calibration(MEASURE, &[], on_qubit) {
                Some(found) => self.measure_by_calibration(span, found, qubit, bit)?,
                None => self.measure_without_calibration(qubit, bit),
            }
        }
        self.tracks.align(Some(&unit));
        Ok(())
    }

    /// Measures a qubit by the `defcal measure` of that number.
    fn measure_by_calibration(
        &mut self,
        span: Span,
        found: usize,
        qubit: &String,
        bit: Option<&str>,
    ) -> Result<()> {
        let on_qubit = std::slice::from_ref(qubit);
        let label = bit.unwrap_or(qubit).to_owned();
        let outer = std::mem::replace(&mut self.pulses.is_averaged, bit.is_none());
        let is_returned = self.run_calibration(span, found, &[], on_qubit, Some(&label), bit);
        self.pulses.is_averaged = outer;
        if is_returned? {
            return Ok(());
        }
        let message = format!(
            "the 'defcal measure' that '{qubit}' is measured by returns no capture, so nothing \
             is measured: it ends with 'return {BIT_CAPTURE}(...);'"
        );
        Err(get_error(ErrorKind::InvalidInput, span, &message))
    }

    /// Measures a qubit that has no `defcal measure`, as the device does it.
    fn measure_without_calibration(&mut self, qubit: &str, bit: Option<&str>) {
        let mut busy = vec![qubit.to_owned()];
        busy.extend(bit.map(tracks::get_bit_name));
        let measurement = GateOperation::Measure {
            qubits: vec![qubit.to_owned()],
            acq_label: bit.map(str::to_owned),
            acq_protocol: bit.map(|_| BIT_PROTOCOL.to_owned()),
            average_segment_repetitions: bit.is_none(),
            feedback_trigger_label: None,
            device_overrides: DeviceOverrides::new(),
        };
        self.tracks
            .add(&mut self.schedule, Some(&busy), measurement);
        // What is measured by the device is played on from here.
        let place = Place {
            schedule_id: self.schedule_id,
            position: self.schedule.operations.len().saturating_sub(1),
            inner: None,
        };
        if let Some(measured) = bit.and_then(|bit| self.measured.get_mut(bit)) {
            measured.place = Some(place);
            measured.is_captured = true;
        }
    }

    /// Whether the program has a `defcal reset`.
    pub(in crate::schedule::convert) fn has_calibrated_reset(&self) -> bool {
        self.pulses.has_calibration(RESET)
    }

    /// Resets each qubit by its `defcal reset`, or as it is reset without where it has none.
    /// The qubits of a register are one unit, as they are when they are measured.
    pub(in crate::schedule::convert) fn add_calibrated_reset(
        &mut self,
        span: Span,
        qubits: &[String],
    ) -> Result<()> {
        self.tracks.align(Some(qubits));
        for qubit in qubits {
            let on_qubit = std::slice::from_ref(qubit);
            if let Some(found) = self.pulses.find_calibration(RESET, &[], on_qubit) {
                self.run_calibration(span, found, &[], on_qubit, None, None)?;
                continue;
            }
            let reset = GateOperation::Reset(QubitsGate {
                qubits: on_qubit.to_vec(),
                device_overrides: DeviceOverrides::new(),
            });
            self.tracks.add(&mut self.schedule, Some(on_qubit), reset);
        }
        self.tracks.align(Some(qubits));
        Ok(())
    }
}

/// Refuses a gate that is on one qubit twice.
#[inline(never)]
fn check_are_distinct(span: Span, gate: &str, qubits: &[String]) -> Result<()> {
    let is_twice = |qubit: &&String| qubits.iter().filter(|other| other == qubit).count() > 1;
    let Some(twice) = qubits.iter().find(is_twice) else {
        return Ok(());
    };
    let message = format!("'{gate}' is on one qubit twice: '{twice}'");
    let error = get_error(ErrorKind::InvalidInput, span, &message);
    Err(error.with_detail(get_repeated(gate, twice)))
}

/// The angle an argument of a gate is; an argument of a `defcal` may be of any type, and one
/// that is no number is no angle.
fn get_angle(value: &Value) -> f64 {
    match value {
        Value::Integer(number) => *number as f64,
        Value::Float(number) => *number,
        Value::Duration(_) | Value::Bool(_) | Value::Bit(_) => f64::NAN,
    }
}
