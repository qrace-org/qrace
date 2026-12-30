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

//! The modules of an SPI rack, and the spans of their DACs.

use crate::error::{Error, ErrorKind, Result};

use crate::spirack::dac::{CODE_COUNT, DacLocation};

/// The most an S4g outputs, in amperes.
const S4G_MAX_CURRENT: f64 = 50e-3;
/// The DAC chips of an S4g, by DAC: its four current sources are on two of the chip selects.
const S4G_DAC_MAPPING: [u8; 4] = [7, 6, 3, 2];
const D5A_DAC_COUNT: u8 = 16;

const S4G_SPANS: [Span; 3] = [Span::RangeMaxUni, Span::RangeMaxBi, Span::RangeMinBi];
const D5A_SPANS: [Span; 5] = [
    Span::Range4VUni,
    Span::Range4VBi,
    Span::Range8VUni,
    Span::Range8VBi,
    Span::Range2VBi,
];

/// The kind of a module in an SPI rack.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleType {
    /// Four current sources.
    S4g,
    /// Sixteen voltage sources.
    D5a,
}

impl ModuleType {
    /// Reads `S4g` or `D5a`, in any case.
    pub fn from_name(name: &str) -> Result<Self> {
        for module_type in [Self::S4g, Self::D5a] {
            if module_type.get_name().eq_ignore_ascii_case(name) {
                return Ok(module_type);
            }
        }
        Err(Error::new(
            ErrorKind::InvalidInput,
            format!("'{name}' is not a module type; there are S4g and D5a"),
        ))
    }

    pub fn get_name(self) -> &'static str {
        match self {
            Self::S4g => "S4g",
            Self::D5a => "D5a",
        }
    }

    pub fn get_dac_count(self) -> u8 {
        match self {
            Self::S4g => S4G_DAC_MAPPING.len() as u8,
            Self::D5a => D5A_DAC_COUNT,
        }
    }

    /// The unit of what its DACs output: `A` or `V`.
    pub fn get_unit(self) -> &'static str {
        match self {
            Self::S4g => "A",
            Self::D5a => "V",
        }
    }

    /// The spans its DACs can have.
    // `'static`: the list is part of the program, so it can be lent out for as long as wanted.
    pub fn get_spans(self) -> &'static [Span] {
        match self {
            Self::S4g => &S4G_SPANS,
            Self::D5a => &D5A_SPANS,
        }
    }

    /// `dac` is below [`ModuleType::get_dac_count`].
    pub(crate) fn get_location(self, module: u8, dac: u8) -> DacLocation {
        let position = match self {
            Self::S4g => S4G_DAC_MAPPING[usize::from(dac)],
            Self::D5a => dac,
        };
        DacLocation {
            module,
            chip: position / 2,
            index: position % 2,
        }
    }
}

/// The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
/// steps. The names are those of `qblox-instruments`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Span {
    /// `range_max_uni`, of an S4g: 0 to 50 mA.
    RangeMaxUni,
    /// `range_max_bi`, of an S4g: -50 to 50 mA.
    RangeMaxBi,
    /// `range_min_bi`, of an S4g: -25 to 25 mA.
    RangeMinBi,
    /// `range_4V_uni`, of a D5a: 0 to 4 V.
    Range4VUni,
    /// `range_4V_bi`, of a D5a: -4 to 4 V.
    Range4VBi,
    /// `range_8V_uni`, of a D5a: 0 to 8 V.
    Range8VUni,
    /// `range_8V_bi`, of a D5a: -8 to 8 V.
    Range8VBi,
    /// `range_2V_bi`, of a D5a: -2 to 2 V.
    Range2VBi,
}

impl Span {
    /// Reads a name such as `range_max_bi`, in any case.
    pub fn from_name(name: &str) -> Result<Self> {
        for span in S4G_SPANS.into_iter().chain(D5A_SPANS) {
            if span.get_name().eq_ignore_ascii_case(name) {
                return Ok(span);
            }
        }
        Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "'{name}' is not a span; an S4g has {} and a D5a has {}",
                get_names(&S4G_SPANS),
                get_names(&D5A_SPANS)
            ),
        ))
    }

    pub fn get_name(self) -> &'static str {
        match self {
            Self::RangeMaxUni => "range_max_uni",
            Self::RangeMaxBi => "range_max_bi",
            Self::RangeMinBi => "range_min_bi",
            Self::Range4VUni => "range_4V_uni",
            Self::Range4VBi => "range_4V_bi",
            Self::Range8VUni => "range_8V_uni",
            Self::Range8VBi => "range_8V_bi",
            Self::Range2VBi => "range_2V_bi",
        }
    }

    /// The kind of module that has this span.
    pub fn get_module_type(self) -> ModuleType {
        match self {
            Self::RangeMaxUni | Self::RangeMaxBi | Self::RangeMinBi => ModuleType::S4g,
            _ => ModuleType::D5a,
        }
    }

    /// The least and the most a DAC with this span outputs, in amperes or volts.
    pub fn get_range(self) -> (f64, f64) {
        match self {
            Self::RangeMaxUni => (0.0, S4G_MAX_CURRENT),
            Self::RangeMaxBi => (-S4G_MAX_CURRENT, S4G_MAX_CURRENT),
            Self::RangeMinBi => (-S4G_MAX_CURRENT / 2.0, S4G_MAX_CURRENT / 2.0),
            Self::Range4VUni => (0.0, 4.0),
            Self::Range4VBi => (-4.0, 4.0),
            Self::Range8VUni => (0.0, 8.0),
            Self::Range8VBi => (-8.0, 8.0),
            Self::Range2VBi => (-2.0, 2.0),
        }
    }

    /// The smallest change a DAC with this span makes, in amperes or volts.
    pub fn get_stepsize(self) -> f64 {
        let (min, max) = self.get_range();
        (max - min) / f64::from(CODE_COUNT)
    }

    /// The number the DAC chip has for this span.
    pub(crate) fn get_number(self) -> u8 {
        match self {
            Self::RangeMaxUni | Self::Range4VUni => 0,
            Self::Range8VUni => 1,
            Self::RangeMaxBi | Self::Range4VBi => 2,
            Self::Range8VBi => 3,
            Self::RangeMinBi | Self::Range2VBi => 4,
        }
    }

    pub(crate) fn from_number(module_type: ModuleType, number: u8) -> Option<Self> {
        module_type
            .get_spans()
            .iter()
            .copied()
            .find(|span| span.get_number() == number)
    }

    /// The code that outputs a value that is asked for; `None` for a value outside the span.
    ///
    /// The top of a span is its last code, one step below. As in `spirack`, a current is
    /// rounded towards the bottom of the span and a voltage to the nearest step.
    pub(crate) fn get_code(self, value: f64) -> Option<u32> {
        let steps = self.get_steps(value)?;
        let steps = match self.get_module_type() {
            ModuleType::S4g => steps.trunc(),
            ModuleType::D5a => steps.round_ties_even(),
        };
        Some((steps as u32).min(CODE_COUNT - 1))
    }

    /// The code that outputs the nearest to a value; `None` for a value outside the span.
    pub(crate) fn get_nearest_code(self, value: f64) -> Option<u32> {
        let steps = self.get_steps(value)?.round_ties_even();
        Some((steps as u32).min(CODE_COUNT - 1))
    }

    /// How many steps a value is above the bottom of the span.
    fn get_steps(self, value: f64) -> Option<f64> {
        let (min, max) = self.get_range();
        if !(min..=max).contains(&value) {
            return None;
        }
        Some((value - min) / self.get_stepsize())
    }

    /// What a code outputs, in amperes or volts.
    pub(crate) fn get_value(self, code: u32) -> f64 {
        let (min, max) = self.get_range();
        f64::from(code) * (max - min) / f64::from(CODE_COUNT) + min
    }
}

fn get_names(spans: &[Span]) -> String {
    let names: Vec<&str> = spans.iter().map(|span| span.get_name()).collect();
    names.join(", ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Far below a step: a value is as the reference computes it, to the last bit or so.
    const TOLERANCE: f64 = 1e-15;

    #[test]
    fn a_code_and_its_value_follow_the_span() {
        let cases = [
            (Span::RangeMaxUni, 0.0, 0, 0.0),
            (Span::RangeMaxUni, 25e-3, 1 << 17, 25e-3),
            (Span::RangeMaxBi, 0.0, 1 << 17, 0.0),
            (Span::RangeMaxBi, -50e-3, 0, -50e-3),
            (Span::RangeMinBi, 12.5e-3, 3 << 16, 12.5e-3),
            (Span::Range4VUni, 1.0, 1 << 16, 1.0),
            (Span::Range4VBi, -2.0, 1 << 16, -2.0),
            (Span::Range8VUni, 4.0, 1 << 17, 4.0),
            (Span::Range8VBi, 4.0, 3 << 16, 4.0),
            (Span::Range2VBi, 0.0, 1 << 17, 0.0),
        ];

        for (span, value, code, value_of_code) in cases {
            assert_eq!(span.get_code(value), Some(code), "{span:?} at {value}");
            let difference = (span.get_value(code) - value_of_code).abs();
            assert!(difference < TOLERANCE, "{span:?} at code {code}");
        }
    }

    #[test]
    fn the_top_of_a_span_is_its_last_code() {
        for span in S4G_SPANS.into_iter().chain(D5A_SPANS) {
            let (min, max) = span.get_range();

            assert_eq!(span.get_code(max), Some(CODE_COUNT - 1), "{span:?}");
            assert_eq!(span.get_code(min), Some(0), "{span:?}");
            assert_eq!(span.get_code(max + span.get_stepsize()), None, "{span:?}");
            assert_eq!(span.get_code(min - span.get_stepsize()), None, "{span:?}");
            assert_eq!(span.get_code(f64::NAN), None, "{span:?}");
            let difference = span.get_value(CODE_COUNT - 1) - (max - span.get_stepsize());
            assert!(difference.abs() < TOLERANCE, "{span:?}");
        }
    }

    #[test]
    fn a_current_is_rounded_down_and_a_voltage_to_the_nearest_step() {
        let current_step = Span::RangeMaxUni.get_stepsize();
        let voltage_step = Span::Range4VUni.get_stepsize();

        assert_eq!(Span::RangeMaxUni.get_code(10.9 * current_step), Some(10));
        assert_eq!(Span::Range4VUni.get_code(10.4 * voltage_step), Some(10));
        assert_eq!(Span::Range4VUni.get_code(10.6 * voltage_step), Some(11));
        // A voltage half way between two steps goes to the even one.
        assert_eq!(Span::Range4VUni.get_code(10.5 * voltage_step), Some(10));
        assert_eq!(Span::Range4VUni.get_code(11.5 * voltage_step), Some(12));
    }

    #[test]
    fn names_are_read_back() {
        for span in S4G_SPANS.into_iter().chain(D5A_SPANS) {
            assert_eq!(Span::from_name(span.get_name()), Ok(span));
            assert_eq!(
                Span::from_number(span.get_module_type(), span.get_number()),
                Some(span)
            );
        }
        assert_eq!(ModuleType::from_name("s4g"), Ok(ModuleType::S4g));
        assert_eq!(ModuleType::from_name("D5a"), Ok(ModuleType::D5a));
        assert_eq!(Span::from_number(ModuleType::S4g, 1), None);

        let error = Span::from_name("range_9V").unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains("range_max_bi"), "{error}");
        let error = ModuleType::from_name("S5k").unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
}
