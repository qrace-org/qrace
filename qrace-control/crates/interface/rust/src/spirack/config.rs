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

//! The file that says which DAC of an SPI rack biases which coupler.

use std::collections::BTreeMap;
use std::ops::RangeInclusive;

use serde::de::IgnoredAny;
use serde::{Deserialize, Serialize};

use crate::error::{Error, ErrorKind, Result};

/// The ramp and the limit of a coupler's current, in a file that gives none.
const RAMP_RATE: f64 = 40e-6;
const RAMP_MAX_STEP: f64 = 1e-6;
const MAX_CURRENT: f64 = 3.1e-3;
/// The DACs of an S4g, and the most current its widest span gives.
const DAC_NAMES: [&str; 4] = ["dac0", "dac1", "dac2", "dac3"];
const S4G_MAX_CURRENT: f64 = 50e-3;
/// The addresses of a rack's modules.
const MODULE_ADDRESSES: RangeInclusive<u8> = 1..=15;

/// What an `spi_config.toml` says: where each coupler's current comes from, by coupler. A field that it does
/// not know is refused, so that a misspelt one is found.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(
    try_from = "BTreeMap<String, SpiDacFile>",
    into = "BTreeMap<String, SpiDacFile>"
)]
pub struct SpiConfig {
    pub dacs: BTreeMap<String, SpiDac>,
}

impl SpiConfig {
    /// Reads a configuration from TOML, and checks it.
    pub fn from_toml(text: &str) -> Result<Self> {
        toml::from_str(text).map_err(|error| {
            Error::new(
                ErrorKind::InvalidInput,
                format!("the SPI configuration is not valid: {error}"),
            )
        })
    }
}

/// The DAC of an S4g that biases a coupler, and how its current may change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpiDac {
    /// The module's address on the rack, `spi_module_number` in the file.
    pub module: u8,
    /// The DAC's number in the module, 0 to 3: `dac_name` in the file is `dac0` to `dac3`.
    pub dac: u8,
    /// How fast the current ramps, in amperes a second: 40 µA/s unless `ramp_rate` says.
    pub ramp_rate: f64,
    /// The most a ramp's step changes it, in amperes: 1 µA unless `ramp_max_step` says.
    pub ramp_max_step: f64,
    /// The most current, either way, that the coupler may be given, in amperes: 3.1 mA unless `max_current`
    /// says.
    pub max_current: f64,
}

/// A coupler's section of `spi_config.toml`, as written.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpiDacFile {
    spi_module_number: u8,
    dac_name: String,
    #[serde(default, rename = "edge_group", skip_serializing)]
    _edge_group: Option<IgnoredAny>,
    ramp_rate: Option<f64>,
    ramp_max_step: Option<f64>,
    max_current: Option<f64>,
}

impl TryFrom<BTreeMap<String, SpiDacFile>> for SpiConfig {
    type Error = Error;

    /// Each section's DAC, checked.
    fn try_from(sections: BTreeMap<String, SpiDacFile>) -> Result<Self> {
        let mut dacs = BTreeMap::new();
        for (coupler, section) in sections {
            let dac = get_dac(&coupler, section)?;
            dacs.insert(coupler, dac);
        }
        Ok(Self { dacs })
    }
}

/// A coupler's DAC from its section, with the usual ramp and limit where it gives none.
fn get_dac(coupler: &str, section: SpiDacFile) -> Result<SpiDac> {
    let module = section.spi_module_number;
    check_module(coupler, module)?;
    let number = get_dac_number(coupler, &section.dac_name)?;
    let ramp_rate = get_positive(coupler, section.ramp_rate, "ramp_rate", RAMP_RATE)?;
    let ramp_max_step = get_positive(
        coupler,
        section.ramp_max_step,
        "ramp_max_step",
        RAMP_MAX_STEP,
    )?;
    let max_current = get_positive(coupler, section.max_current, "max_current", MAX_CURRENT)?;
    let dac = SpiDac {
        module,
        dac: number,
        ramp_rate,
        ramp_max_step,
        max_current,
    };
    check_limits(coupler, &dac)?;
    Ok(dac)
}

/// That `module` is an address of a rack.
fn check_module(coupler: &str, module: u8) -> Result<()> {
    if !MODULE_ADDRESSES.contains(&module) {
        return Err(invalid_dac(
            coupler,
            format!("spi_module_number is {module}, not an address from 1 to 15"),
        ));
    }
    Ok(())
}

/// The number of the DAC a section's `dac_name` names.
fn get_dac_number(coupler: &str, dac_name: &str) -> Result<u8> {
    let Some(number) = DAC_NAMES.iter().position(|name| *name == dac_name) else {
        return Err(invalid_dac(
            coupler,
            format!("dac_name is {dac_name:?}, not dac0, dac1, dac2 or dac3"),
        ));
    };
    Ok(number as u8)
}

/// What is wrong with a coupler's section of the SPI configuration.
fn invalid_dac(coupler: &str, what: String) -> Error {
    Error::new(ErrorKind::InvalidInput, format!("{coupler}: {what}"))
}

/// The `value` the section gives for `name`, or `default`: above 0.
fn get_positive(coupler: &str, value: Option<f64>, name: &str, default: f64) -> Result<f64> {
    let value = value.unwrap_or(default);
    if value.is_finite() && value > 0.0 {
        Ok(value)
    } else {
        Err(invalid_dac(
            coupler,
            format!("{name} is {value}: give a number above 0"),
        ))
    }
}

/// That the DAC's limit is one an S4g gives, and that a ramp's step keeps within it.
fn check_limits(coupler: &str, dac: &SpiDac) -> Result<()> {
    if dac.max_current > S4G_MAX_CURRENT {
        return Err(invalid_dac(
            coupler,
            format!(
                "max_current is {} A: give at most an S4g's {S4G_MAX_CURRENT} A",
                dac.max_current
            ),
        ));
    }
    if dac.ramp_max_step > dac.max_current {
        return Err(invalid_dac(
            coupler,
            format!(
                "ramp_max_step is {} A, more than max_current, {} A: give at most it",
                dac.ramp_max_step, dac.max_current
            ),
        ));
    }
    Ok(())
}

impl From<SpiConfig> for BTreeMap<String, SpiDacFile> {
    /// The sections a configuration is written as, with every ramp and limit.
    fn from(config: SpiConfig) -> Self {
        let mut sections = BTreeMap::new();
        for (coupler, dac) in config.dacs {
            let section = SpiDacFile {
                spi_module_number: dac.module,
                dac_name: DAC_NAMES[usize::from(dac.dac)].to_string(),
                _edge_group: None,
                ramp_rate: Some(dac.ramp_rate),
                ramp_max_step: Some(dac.ramp_max_step),
                max_current: Some(dac.max_current),
            };
            sections.insert(coupler, section);
        }
        sections
    }
}
