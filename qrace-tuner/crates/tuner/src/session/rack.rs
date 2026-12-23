// This code is part of rfqontrol-tuner.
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

//! The SPI rack that biases the couplers, and each coupler's DAC.

use rfqontrol::spirack::{ModuleType, Ramp, SpiRack};

use crate::Error;
use crate::config::{SessionConfig, SpiDac};
use crate::state::{DeviceState, get_number, get_value};

use super::{PARKING_CURRENT, Session};

/// The SPI rack of the couplers, each DAC ramping as the SPI configuration says, and each coupler with a
/// `parking_current` parked at it, as tergite-tuner parks them for the session.
pub(super) fn connect_rack(
    spi: &crate::config::SpiConfig,
    config: &SessionConfig,
    state: &DeviceState,
) -> Result<SpiRack, Error> {
    let mut parked = Vec::new();
    for coupler in &config.couplers {
        let dac = spi.dacs[coupler];
        let Some(record) = state.couplers.get(coupler) else {
            continue;
        };
        if get_value(record, PARKING_CURRENT).is_some() {
            let current = get_number(record, coupler, PARKING_CURRENT)?;
            if current.abs() > dac.max_current {
                return Err(Error::invalid_input(format!(
                    "{coupler} {PARKING_CURRENT} is {current} A, beyond its DAC's max_current, ±{} A",
                    dac.max_current
                )));
            }
            parked.push((dac, current));
        }
    }
    let port = config.spi_port.as_deref().unwrap_or_default();
    let mut rack = SpiRack::connect(port, config.timeout)?;
    let dacs: Vec<&SpiDac> = (config.couplers.iter())
        .filter_map(|coupler| spi.dacs.get(coupler))
        .collect();
    let mut modules: Vec<u8> = dacs.iter().map(|dac| dac.module).collect();
    modules.sort_unstable();
    modules.dedup();
    for module in modules {
        rack.add_spi_module(module, ModuleType::S4g)?;
    }
    for dac in dacs {
        let ramp = Ramp {
            rate: dac.ramp_rate,
            max_step: dac.ramp_max_step,
        };
        rack.set_ramp(dac.module, dac.dac, Some(ramp))?;
    }
    for (dac, current) in parked {
        rack.set_current(dac.module, dac.dac, current)?;
    }
    Ok(rack)
}

impl Session {
    pub(super) fn get_rack(&mut self) -> Result<&mut SpiRack, Error> {
        self.rack
            .as_mut()
            .ok_or_else(|| Error::invalid_input("the session has no SPI rack: give it couplers"))
    }

    /// The DAC that biases `coupler`.
    pub(super) fn get_dac(&self, coupler: &str) -> Result<SpiDac, Error> {
        (self.config.spi.as_ref())
            .and_then(|spi| spi.dacs.get(coupler))
            .copied()
            .ok_or_else(|| Error::invalid_input(format!("the SPI configuration has no {coupler}")))
    }
}
