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

//! The true parameters of a simulated chip, which its calibration does not see

use indexmap::IndexMap;
use serde::Serialize;
use serde_json::Value;

use super::config::{
    PhaseDirection, list_repr, not_negative, number, to_phase_direction, validated,
};
use crate::lax::{Fields, coerce_at, to_float, to_int};
use crate::{ErrorDetail, Loc, ValidationError};

/// A simulated chip's transmon
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChipQubit {
    /// of the transition from |0> to |1>, in hertz
    pub frequency: f64,
    pub anharmonicity: f64,
    pub rabi_frequency: f64,
    pub t1: f64,
    pub t2: f64,
    pub phase_direction: Option<PhaseDirection>,
}

/// A simulated chip's readout resonator
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChipResonator {
    pub frequency: f64,
    pub dispersive_shift: f64,
    pub bare_frequency: f64,
    pub critical_amplitude: f64,
    pub internal_quality: f64,
    pub coupling_quality: f64,
}

/// A simulated chip's coupler, a flux-tunable transmon between two qubits
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChipCoupler {
    pub max_frequency: f64,
    pub anharmonicity: f64,
    pub asymmetry: f64,
    pub t1: Option<f64>,
    pub t2: Option<f64>,
    pub couplings: IndexMap<String, f64>,
    pub flux_offset: f64,
    pub flux_per_current: f64,
    pub flux_per_amplitude: f64,
}

/// A simulated chip: a resonator by its qubit's id, a coupler by its qubits', e.g. q12_q13
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ChipConfig {
    pub qubits: IndexMap<String, ChipQubit>,
    pub resonators: IndexMap<String, ChipResonator>,
    pub couplers: IndexMap<String, ChipCoupler>,
    pub readout_noise: f64,
    pub should_simulate_static_zz: bool,
    pub noise_seed: Option<i64>,
    pub flux_phase_bins: i64,
}

/// A simulated device's section of the backend config
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SimulatorConfig {
    pub chip: ChipConfig,
}

impl ChipConfig {
    pub fn from_value(value: &Value) -> Result<Self, ValidationError> {
        validated("ChipConfig", |errors| Self::read(value, Vec::new(), errors))?.ok_or_else(|| {
            ValidationError::value("ChipConfig", "Input should be a valid dictionary")
        })
    }

    /// Reads the chip; none where anything in it is invalid
    fn read(value: &Value, loc: Vec<Loc>, errors: &mut Vec<ErrorDetail>) -> Option<Self> {
        let before = errors.len();
        let chip = Self::read_fields(&mut Fields::at(value, loc.clone(), errors));
        if errors.len() > before {
            return None;
        }
        match chip.check_elements() {
            Ok(()) => Some(chip),
            Err(message) => {
                errors.push(ErrorDetail {
                    kind: "value_error",
                    loc,
                    msg: format!("Value error, {message}"),
                    input: None,
                });
                None
            }
        }
    }

    /// Reads each field, standing in a default for one that is invalid, which is noted
    fn read_fields(fields: &mut Fields) -> Self {
        fields.required::<()>("qubits", |_| Ok(()));
        let qubits = fields
            .optional_map("qubits", |value, loc, errors, _| {
                read_qubit(value, loc, errors)
            })
            .unwrap_or_default();
        fields.required::<()>("resonators", |_| Ok(()));
        let resonators = fields
            .optional_map("resonators", |value, loc, errors, _| {
                read_resonator(value, loc, errors)
            })
            .unwrap_or_default();
        let couplers = fields
            .optional_map("couplers", |value, loc, errors, _| {
                read_coupler(value, loc, errors)
            })
            .unwrap_or_default();
        let readout_noise = fields
            .required("readout_noise", to_float)
            .unwrap_or_default();
        if readout_noise < 0.0 || readout_noise.is_nan() {
            fields.fail("readout_noise", "greater_than_equal", not_negative());
        }
        let should_simulate_static_zz = fields.bool_or("should_simulate_static_zz", true);
        let noise_seed = match fields.get("noise_seed") {
            Some(Value::Null) | None => None,
            Some(_) => fields.optional("noise_seed", to_int),
        };
        let flux_phase_bins = read_flux_phase_bins(fields);
        fields.forbid_extra(&[
            "qubits",
            "resonators",
            "couplers",
            "readout_noise",
            "should_simulate_static_zz",
            "noise_seed",
            "flux_phase_bins",
        ]);
        Self {
            qubits,
            resonators,
            couplers,
            readout_noise,
            should_simulate_static_zz,
            noise_seed,
            flux_phase_bins,
        }
    }

    /// Requires a resonator for each qubit, and the qubits of each coupler
    fn check_elements(&self) -> Result<(), String> {
        let mut unread: Vec<&String> = self
            .qubits
            .keys()
            .filter(|qubit| !self.resonators.contains_key(*qubit))
            .collect();
        unread.sort();
        if !unread.is_empty() {
            return Err(format!(
                "the qubits {} have no resonator",
                list_repr(&unread)
            ));
        }
        for (name, coupler) in &self.couplers {
            self.check_coupler(name, coupler)?;
        }
        Ok(())
    }

    /// Requires the coupler to be named for the two of the chip's qubits that it couples
    fn check_coupler(&self, name: &str, coupler: &ChipCoupler) -> Result<(), String> {
        let mut named: Vec<&str> = name.split('_').collect();
        named.sort_unstable();
        let mut coupled: Vec<&str> = coupler.couplings.keys().map(String::as_str).collect();
        coupled.sort_unstable();
        if named != coupled {
            return Err(format!(
                "the coupler {name} is not named for the qubits it couples, {}",
                list_repr(&coupler.couplings.keys().collect::<Vec<_>>())
            ));
        }
        let mut missing: Vec<&String> = coupler
            .couplings
            .keys()
            .filter(|qubit| !self.qubits.contains_key(*qubit))
            .collect();
        missing.sort();
        if !missing.is_empty() {
            return Err(format!(
                "the coupler {name} couples qubits {} the chip lacks",
                list_repr(&missing)
            ));
        }
        Ok(())
    }
}

impl SimulatorConfig {
    pub fn from_value(value: &Value) -> Result<Self, ValidationError> {
        validated("SimulatorConfig", |errors| {
            Self::read(value, Vec::new(), errors)
        })?
        .ok_or_else(|| {
            ValidationError::value("SimulatorConfig", "Input should be a valid dictionary")
        })
    }

    pub(crate) fn read(
        value: &Value,
        loc: Vec<Loc>,
        errors: &mut Vec<ErrorDetail>,
    ) -> Option<Self> {
        if let Some(message) = retired_key_message(value) {
            errors.push(ErrorDetail {
                kind: "value_error",
                loc,
                msg: format!("Value error, {message}"),
                input: None,
            });
            return None;
        }
        let before = errors.len();
        let chip = {
            let mut fields = Fields::at(value, loc.clone(), errors);
            fields.required::<()>("chip", |_| Ok(()));
            fields.forbid_extra(&["chip"]);
            fields.get("chip")
        };
        let mut chip_loc = loc;
        chip_loc.push("chip".into());
        let chip = ChipConfig::read(chip?, chip_loc, errors)?;
        if errors.len() != before {
            return None;
        }
        Some(Self { chip })
    }
}

/// What to say of a simulator section with a key of the simulators that are gone
fn retired_key_message(section: &Value) -> Option<&'static str> {
    let table = section.as_object()?;
    if table.contains_key("seed") {
        Some(
            "a simulator section's seed is its chip's noise_seed, under \
             [simulator.chip]; see docs/configuration.md",
        )
    } else if table.contains_key("readout_iq") || table.contains_key("readout_noise") {
        Some(
            "a simulator section takes a chip, its readout_iq and readout_noise \
             going with the QuTiP simulators; see docs/configuration.md",
        )
    } else {
        None
    }
}

/// The number of bins of the flux's phase: 0, or 4 to 2^20
fn read_flux_phase_bins(fields: &mut Fields) -> i64 {
    let flux_phase_bins = fields.optional("flux_phase_bins", to_int).unwrap_or(64);
    if flux_phase_bins < 0 {
        fields.fail("flux_phase_bins", "greater_than_equal", not_negative());
    } else if flux_phase_bins > 1 << 20 {
        fields.fail(
            "flux_phase_bins",
            "less_than_equal",
            "Input should be less than or equal to 1048576".to_owned(),
        );
    } else if (1..4).contains(&flux_phase_bins) {
        fields.value_error(
            "flux_phase_bins",
            format!("flux_phase_bins {flux_phase_bins} is neither 0 nor at least 4"),
        );
    }
    flux_phase_bins
}

/// A float above 0
fn positive(fields: &mut Fields, name: &str) -> f64 {
    let value = fields.required(name, to_float);
    check_positive(fields, name, value)
}

fn check_positive(fields: &mut Fields, name: &str, value: Option<f64>) -> f64 {
    if let Some(value) = value
        && (value.is_nan() || value <= 0.0)
    {
        fields.fail(
            name,
            "greater_than",
            "Input should be greater than 0".to_owned(),
        );
    }
    value.unwrap_or_default()
}

fn optional_float(fields: &mut Fields, name: &str) -> Option<f64> {
    match fields.get(name) {
        Some(Value::Null) | None => None,
        Some(_) => fields.optional(name, to_float),
    }
}

fn read_qubit(value: &Value, loc: Vec<Loc>, errors: &mut Vec<ErrorDetail>) -> Option<ChipQubit> {
    let before = errors.len();
    let qubit = {
        let mut fields = Fields::at(value, loc.clone(), errors);
        let frequency = positive(&mut fields, "frequency");
        let anharmonicity = fields
            .required("anharmonicity", to_float)
            .unwrap_or_default();
        let rabi_frequency = positive(&mut fields, "rabi_frequency");
        let t1 = positive(&mut fields, "t1");
        let t2 = positive(&mut fields, "t2");
        let phase_direction = match fields.get("phase_direction") {
            Some(Value::Null) | None => None,
            Some(_) => fields.optional("phase_direction", to_phase_direction),
        };
        fields.forbid_extra(&[
            "frequency",
            "anharmonicity",
            "rabi_frequency",
            "t1",
            "t2",
            "phase_direction",
        ]);
        ChipQubit {
            frequency,
            anharmonicity,
            rabi_frequency,
            t1,
            t2,
            phase_direction,
        }
    };
    if errors.len() > before {
        return None;
    }
    if qubit.t2 > 2.0 * qubit.t1 {
        errors.push(ErrorDetail {
            kind: "value_error",
            loc,
            msg: format!(
                "Value error, t2 {} is longer than twice t1 {}",
                number(qubit.t2),
                number(qubit.t1)
            ),
            input: None,
        });
        return None;
    }
    Some(qubit)
}

fn read_resonator(
    value: &Value,
    loc: Vec<Loc>,
    errors: &mut Vec<ErrorDetail>,
) -> Option<ChipResonator> {
    if let Some(table) = value.as_object()
        && (table.contains_key("amplitude") || table.contains_key("phase"))
    {
        errors.push(ErrorDetail {
            kind: "value_error",
            loc,
            msg: "Value error, a resonator takes no amplitude or phase since its chip is \
                  tergite-twin's; see docs/configuration.md"
                .to_owned(),
            input: None,
        });
        return None;
    }
    let before = errors.len();
    let resonator = {
        let mut fields = Fields::at(value, loc, errors);
        let resonator = ChipResonator {
            frequency: positive(&mut fields, "frequency"),
            dispersive_shift: fields
                .required("dispersive_shift", to_float)
                .unwrap_or_default(),
            bare_frequency: positive(&mut fields, "bare_frequency"),
            critical_amplitude: positive(&mut fields, "critical_amplitude"),
            internal_quality: positive(&mut fields, "internal_quality"),
            coupling_quality: positive(&mut fields, "coupling_quality"),
        };
        fields.forbid_extra(&[
            "frequency",
            "dispersive_shift",
            "bare_frequency",
            "critical_amplitude",
            "internal_quality",
            "coupling_quality",
        ]);
        resonator
    };
    (errors.len() == before).then_some(resonator)
}

/// A coupler's asymmetry, from 0 to 1
fn read_asymmetry(fields: &mut Fields) -> f64 {
    let asymmetry = fields.float_or("asymmetry", 0.0);
    if !(0.0..=1.0).contains(&asymmetry) {
        let (kind, msg) = if asymmetry > 1.0 {
            (
                "less_than_equal",
                "Input should be less than or equal to 1".to_owned(),
            )
        } else {
            ("greater_than_equal", not_negative())
        };
        fields.fail("asymmetry", kind, msg);
    }
    asymmetry
}

/// How strongly a coupler couples each of its two qubits
fn read_couplings(fields: &mut Fields) -> IndexMap<String, f64> {
    fields.required::<()>("couplings", |_| Ok(()));
    let couplings = fields.optional_map("couplings", |value, loc, errors, _| {
        coerce_at(value, loc, errors, |value| {
            let coupling = to_float(value)?;
            if coupling > 0.0 {
                Ok(coupling)
            } else {
                Err(("greater_than", "Input should be greater than 0".to_owned()))
            }
        })
    });
    if let Some(couplings) = &couplings
        && couplings.len() != 2
    {
        let message = format!(
            "a coupler couples two qubits, not {}",
            list_repr(&couplings.keys().collect::<Vec<_>>())
        );
        fields.value_error("couplings", message);
    }
    couplings.unwrap_or_default()
}

fn read_coupler(
    value: &Value,
    loc: Vec<Loc>,
    errors: &mut Vec<ErrorDetail>,
) -> Option<ChipCoupler> {
    let before = errors.len();
    let coupler = {
        let mut fields = Fields::at(value, loc, errors);
        let max_frequency = positive(&mut fields, "max_frequency");
        let anharmonicity = fields
            .required("anharmonicity", to_float)
            .unwrap_or_default();
        let asymmetry = read_asymmetry(&mut fields);
        let mut time = |name: &str| {
            let value = optional_float(&mut fields, name);
            check_positive(&mut fields, name, value);
            value
        };
        let t1 = time("t1");
        let t2 = time("t2");
        let couplings = read_couplings(&mut fields);
        let flux_offset = fields.float_or("flux_offset", 0.0);
        let flux_per_current = fields.float_or("flux_per_current", 0.0);
        let flux_per_amplitude = fields
            .required("flux_per_amplitude", to_float)
            .unwrap_or_default();
        fields.forbid_extra(&[
            "max_frequency",
            "anharmonicity",
            "asymmetry",
            "t1",
            "t2",
            "couplings",
            "flux_offset",
            "flux_per_current",
            "flux_per_amplitude",
        ]);
        ChipCoupler {
            max_frequency,
            anharmonicity,
            asymmetry,
            t1,
            t2,
            couplings,
            flux_offset,
            flux_per_current,
            flux_per_amplitude,
        }
    };
    (errors.len() == before).then_some(coupler)
}
