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

//! A simulated device's chip behind rfqontrol's twin of its cluster: the chip of its
//! backend config's simulator section, wired as its hardware config connects the cluster to
//! it, as libs/quantum_executor/rfqontrol/twin.py

use std::collections::BTreeMap;
use std::path::Path;

use bcc_config::device_parameters::{ChipConfig, PhaseDirection};
use bcc_config::instruments::ModuleConfig;
use bcc_device::get_default_phase_direction;
use indexmap::IndexMap;
use regex::Regex;
use rfqontrol_twin::{
    BiasLine, Chip, Connector, Coupler, Feedline, FluxLine, PhaseDirection as TwinPhaseDirection,
    Resonator, Transmon, Wiring,
};
use serde_json::Value;

use crate::ExecutorError;

/// The frequency of the mixer that takes a coupler's flux line down to its modulation
pub const CZ_MIXER_FREQUENCY: f64 = 4.4e9;

fn refused(message: impl Into<String>) -> ExecutorError {
    ExecutorError::Refused(message.into())
}

/// The chip as rfqontrol's twin takes it, the hardware config's LOs saying where a phase
/// shift moves the carriers of the qubits that the chip does not say it of
pub fn get_chip(chip: &ChipConfig, hardware_config: &Value) -> Result<Chip, ExecutorError> {
    let transmons = chip
        .qubits
        .iter()
        .map(|(name, qubit)| {
            let phase_direction = qubit.phase_direction.unwrap_or_else(|| {
                get_default_phase_direction(name, Some(qubit.frequency), Some(hardware_config))
            });
            let phase_direction = match phase_direction {
                PhaseDirection::Ahead => TwinPhaseDirection::Ahead,
                PhaseDirection::Behind => TwinPhaseDirection::Behind,
            };
            let transmon = Transmon {
                frequency: qubit.frequency,
                anharmonicity: qubit.anharmonicity,
                rabi_frequency: qubit.rabi_frequency,
                t1: qubit.t1,
                t2: qubit.t2,
                phase_direction,
                residual_population: Default::default(),
                frequency_drift: Default::default(),
            };
            (name.clone(), transmon)
        })
        .collect();
    let resonators = chip
        .resonators
        .iter()
        .map(|(name, resonator)| {
            let resonator = Resonator {
                frequency: resonator.frequency,
                dispersive_shift: resonator.dispersive_shift,
                bare_frequency: resonator.bare_frequency,
                critical_amplitude: resonator.critical_amplitude,
                internal_quality: resonator.internal_quality,
                coupling_quality: resonator.coupling_quality,
            };
            (name.clone(), resonator)
        })
        .collect();
    let mut couplers = BTreeMap::new();
    for (name, coupler) in &chip.couplers {
        let qubits: Vec<&str> = name.split('_').collect();
        let [first, second] = qubits[..] else {
            return Err(refused(format!(
                "the chip's coupler {name} is not named after two qubits, as q12_q13"
            )));
        };
        let coupling = |qubit: &str| {
            coupler.couplings.get(qubit).copied().ok_or_else(|| {
                refused(format!(
                    "the chip's coupler {name} has no coupling to {qubit}"
                ))
            })
        };
        let coupler = Coupler {
            transmons: [first.to_owned(), second.to_owned()],
            max_frequency: coupler.max_frequency,
            anharmonicity: coupler.anharmonicity,
            couplings: [coupling(first)?, coupling(second)?],
            direct_coupling: Default::default(),
            asymmetry: coupler.asymmetry,
            t1: coupler.t1,
            t2: coupler.t2,
            flux_offset: coupler.flux_offset,
            flux_per_current: coupler.flux_per_current,
            // the chip's flux is per amplitude of the pulse the cluster plays; the twin's,
            // per amplitude at the chip, which the CZ mixer halves
            flux_per_amplitude: coupler.flux_per_amplitude * 2.0,
        };
        couplers.insert(name.clone(), coupler);
    }
    let noise_seed = chip
        .noise_seed
        .map(u64::try_from)
        .transpose()
        .map_err(|_| refused("the chip's noise_seed is below 0"))?;
    let flux_phase_bins = u32::try_from(chip.flux_phase_bins)
        .map_err(|_| refused("the chip's flux_phase_bins is not from 0 up"))?;
    Ok(Chip {
        transmons,
        resonators,
        couplers,
        static_zz: chip.should_simulate_static_zz,
        noise_seed,
        flux_phase_bins: (flux_phase_bins != 0).then_some(flux_phase_bins),
    })
}

/// The cluster's wiring to the chip: the outputs the hardware config connects to its
/// qubits' drive lines, its couplers' flux lines, through the CZ mixer, and its resonators'
/// feedlines, each read on its module's input
///
/// `biases` is the SPI rack's DAC that biases each coupler; those of couplers the chip
/// lacks are left out.
pub fn get_wiring(
    chip: &ChipConfig,
    hardware_config: &Value,
    cluster: &str,
    biases: &BTreeMap<String, BiasLine>,
) -> Result<Wiring, ExecutorError> {
    let output =
        Regex::new(r"^(?P<cluster>.+)\.module(?P<slot>[0-9]+)\.complex_output_(?P<index>[0-9]+)$")
            .map_err(|error| refused(error.to_string()))?;
    let connector = |slot, index| Connector {
        component: cluster.to_owned(),
        slot,
        index,
        gain: Default::default(),
    };
    let mut drives = BTreeMap::new();
    let mut fluxes = BTreeMap::new();
    let mut feedlines: BTreeMap<(u32, u32), Vec<String>> = BTreeMap::new();
    let graph = hardware_config
        .pointer("/connectivity/graph")
        .and_then(Value::as_array);
    for edge in graph.into_iter().flatten() {
        let Some([first, second]) = edge.as_array().map(Vec::as_slice) else {
            continue;
        };
        for (end, port) in [(first, second), (second, first)] {
            let (Some(end), Some(port)) = (end.as_str(), port.as_str()) else {
                continue;
            };
            let Some(matched) = output.captures(end) else {
                continue;
            };
            let Some((element, line)) = port.split_once(':') else {
                continue;
            };
            if &matched["cluster"] != cluster {
                continue;
            }
            let number = |name: &str| {
                matched[name]
                    .parse::<u32>()
                    .map_err(|error| refused(format!("{end}: {error}")))
            };
            let (slot, index) = (number("slot")?, number("index")?);
            if line == "mw" && chip.qubits.contains_key(element) {
                drives.insert(element.to_owned(), connector(slot, index));
            } else if line == "fl" && chip.couplers.contains_key(element) {
                let flux = FluxLine {
                    port: connector(slot, index),
                    mixer_frequency: Some(CZ_MIXER_FREQUENCY),
                };
                fluxes.insert(element.to_owned(), flux);
            } else if line == "res" && chip.qubits.contains_key(element) {
                feedlines
                    .entry((slot, index))
                    .or_default()
                    .push(element.to_owned());
            }
        }
    }
    let feedlines = feedlines
        .into_iter()
        .map(|((slot, index), transmons)| Feedline {
            transmons,
            source: connector(slot, index),
            sink: connector(slot, 0),
            delay: 0,
            noise: chip.readout_noise,
        })
        .collect();
    Ok(Wiring {
        drives,
        fluxes,
        feedlines,
        biases: biases
            .iter()
            .filter(|(name, _)| chip.couplers.contains_key(name.as_str()))
            .map(|(name, bias)| (name.clone(), bias.clone()))
            .collect(),
        crosstalk: Default::default(),
        synq: Default::default(),
    })
}

/// The DAC of the SPI rack that biases each coupler, as tergite-tuner's SPI config gives
/// them: each coupler's spi_module_number and dac_name, as dac0 to dac3
pub fn get_biases(
    spi_config: &toml::Table,
    rack: &str,
) -> Result<BTreeMap<String, BiasLine>, ExecutorError> {
    spi_config
        .iter()
        .map(|(coupler, section)| {
            let name = section
                .get("dac_name")
                .ok_or_else(|| refused(format!("{coupler} has no dac_name")))?;
            let name = name
                .as_str()
                .map_or_else(|| name.to_string(), str::to_owned);
            let dac = ["dac0", "dac1", "dac2", "dac3"]
                .iter()
                .position(|dac| *dac == name)
                .and_then(|dac| u8::try_from(dac).ok())
                .ok_or_else(|| {
                    refused(format!("{coupler}'s dac_name {name} is not dac0 to dac3"))
                })?;
            let module = section
                .get("spi_module_number")
                .and_then(toml::Value::as_integer)
                .and_then(|module| u8::try_from(module).ok())
                .ok_or_else(|| {
                    refused(format!("{coupler}'s spi_module_number is not a module's"))
                })?;
            let bias = BiasLine {
                component: rack.to_owned(),
                module,
                dac,
                resistance: Default::default(),
            };
            Ok((coupler.clone(), bias))
        })
        .collect()
}

/// Reads the SPI config and gets its couplers' DACs
pub(crate) fn read_biases(
    spi_config: &Path,
    rack: &str,
) -> Result<BTreeMap<String, BiasLine>, ExecutorError> {
    let text = std::fs::read_to_string(spi_config)
        .map_err(|error| ExecutorError::io(spi_config, error))?;
    let table = toml::from_str(&text)
        .map_err(|error| refused(format!("{}: {error}", spi_config.display())))?;
    get_biases(&table, rack)
}

/// The twin's type of each of a cluster's modules, by slot
pub fn get_modules(
    modules: &IndexMap<String, ModuleConfig>,
) -> Result<BTreeMap<u32, String>, ExecutorError> {
    modules
        .iter()
        .map(|(slot, module)| {
            let number = slot
                .trim()
                .parse()
                .map_err(|_| refused(format!("module {slot} is not a slot's number")))?;
            let module = module
                .instrument_type
                .to_ascii_lowercase()
                .replace('_', "-");
            Ok((number, module))
        })
        .collect()
}
