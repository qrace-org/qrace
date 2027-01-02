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

//! The SPI rack that biases the couplers, and each coupler's DAC.

use qrace_control::spirack::{SpiConfig, SpiDac, SpiRack};

use crate::Error;
use crate::config::SessionConfig;
use crate::state::{DeviceState, get_number, get_value};

use super::limits::check_current;
use super::{PARKING_CURRENT, Session};

/// The SPI rack of the couplers, each DAC ramping as the SPI configuration says, and each coupler with a
/// `parking_current` parked at it, as tergite-tuner parks them for the session. None without couplers.
pub(super) fn connect_rack(
    config: &SessionConfig,
    state: &DeviceState,
) -> Result<Option<SpiRack>, Error> {
    let Some(spi) = &config.spi else {
        return Ok(None);
    };
    if config.couplers.is_empty() {
        return Ok(None);
    }
    let parked = get_parked(spi, config, state)?;
    let port = config.spi_port.as_deref().unwrap_or_default();
    let mut rack = SpiRack::connect(port, config.timeout)?;
    rack.add_couplers(&choose_couplers(spi, &config.couplers))?;
    for (dac, current) in parked {
        rack.set_current(dac.module, dac.dac, current)?;
    }
    Ok(Some(rack))
}

impl Session {
    /// The session's SPI rack, or an error where it has no couplers.
    pub(super) fn get_rack(&mut self) -> Result<&mut SpiRack, Error> {
        self.rack
            .as_mut()
            .ok_or_else(|| Error::invalid_input("the session has no SPI rack: give it couplers"))
    }

    /// The DAC that biases `coupler`.
    pub(super) fn get_dac(&self, coupler: &str) -> Result<SpiDac, Error> {
        if let Some(spi) = &self.config.spi
            && let Some(dac) = spi.dacs.get(coupler)
        {
            return Ok(*dac);
        }
        Err(Error::invalid_input(format!(
            "the SPI configuration has no {coupler}"
        )))
    }
}

/// The DAC and current of each coupler that has a parking current, each within its DAC's limit: checked before
/// the rack is connected to.
fn get_parked(
    spi: &SpiConfig,
    config: &SessionConfig,
    state: &DeviceState,
) -> Result<Vec<(SpiDac, f64)>, Error> {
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
            check_current(config.limits.as_ref(), coupler, current)?;
            parked.push((dac, current));
        }
    }
    Ok(parked)
}

/// The part of an SPI configuration that is about the `couplers`.
fn choose_couplers(spi: &SpiConfig, couplers: &[String]) -> SpiConfig {
    let mut chosen = spi.clone();
    chosen.dacs.retain(|coupler, _| couplers.contains(coupler));
    chosen
}
