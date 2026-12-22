// This code is part of rfqontrol.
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
//
// Modified from tergite_twin/wiring.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! The cables between the instruments and the chip, as they are laid.
//!
//! The wiring is written apart from the hardware configuration of the compiler, on purpose: a
//! hardware configuration that names the wrong output then drives the wrong line, as it would
//! in the lab.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rfqontrol_emulator::qblox::{ModuleType, Port};
use rfqontrol_emulator::spirack::ModuleType as RackModuleType;
use serde::{Deserialize, Serialize};

use crate::config::{Chip, Format, parse_text, read_file};
use crate::{Error, Result};

/// The last address of a module in an SPI rack; 0 is its controller.
const MAX_RACK_ADDRESS: u8 = 15;

const DECIBELS_PER_DECADE: f64 = 20.0;
/// The last slot of a cluster; its first is 1.
const MAX_SLOT: u32 = 20;

/// An RF output or input of a module of a cluster, and the gain of the cable on it.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Connector {
    /// The name of the cluster.
    pub component: String,
    pub slot: u32,
    pub index: u32,
    /// The gain of the cable in dB, attenuators and amplifiers together.
    #[serde(default)]
    pub gain: f64,
}

impl Connector {
    /// Requires a cluster's name, a slot of a cluster and a gain that is a number. `line` names
    /// the line it is on.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self, line: &str) -> Result<()> {
        if self.component.is_empty() {
            return Err(Error::new(format!("{line} names no cluster")));
        }
        if !(1..=MAX_SLOT).contains(&self.slot) {
            return Err(Error::new(format!(
                "{line} is on slot {}; a cluster's slots are 1 to {MAX_SLOT}",
                self.slot
            )));
        }
        if !self.gain.is_finite() {
            return Err(Error::new(format!(
                "the gain of {line} is {}, and must be a number",
                self.gain
            )));
        }
        Ok(())
    }

    /// The factor by which the cable scales an amplitude.
    pub fn get_amplitude_gain(&self) -> f64 {
        10.0_f64.powf(self.gain / DECIBELS_PER_DECADE)
    }

    pub(crate) fn get_port(&self) -> Port {
        Port {
            slot: self.slot,
            index: self.index,
        }
    }
}

/// A readout feedline: the resonators hanging on it, and where it meets the cluster.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Feedline {
    /// The transmons whose resonators hang on it.
    pub transmons: Vec<String>,
    /// The output that drives it, with its gain to the chip.
    pub source: Connector,
    /// The input it reaches, with its gain from the chip.
    pub sink: Connector,
    /// The standard deviation of the I, and of the Q, that the input averages over a
    /// microsecond, in full-scale units, before the module's attenuation.
    #[serde(default)]
    pub noise: f64,
    /// The time of flight from its output to its input, in ns.
    #[serde(default)]
    pub delay: i64,
}

/// A coupler's flux line: the output that drives it, through a mixer that brings it down if
/// the output is RF.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct FluxLine {
    /// The output, with its gain to the chip.
    pub port: Connector,
    /// The frequency of the local oscillator that mixes an RF output down, in Hz; none for a
    /// baseband output.
    #[serde(default)]
    pub mixer_frequency: Option<f64>,
}

/// A coupler's DC bias: an output of a module of an SPI rack, whose current it takes.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BiasLine {
    /// The name of the rack.
    pub component: String,
    /// The module's address in the rack.
    pub module: u8,
    /// The output's index on the module.
    pub dac: u8,
    /// The resistance, in ohms, that turns the voltage of a D5a into a current; none on an
    /// S4g, which drives a current.
    #[serde(default)]
    pub resistance: Option<f64>,
}

/// What a transmon's drive line plays that also reaches another transmon.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Crosstalk {
    /// The transmon whose drive line it is.
    pub line: String,
    /// The transmon it also reaches.
    pub transmon: String,
    /// Its amplitude at that transmon, against the line's at its own.
    pub gain: f64,
    /// How far its carrier is ahead there of the line's at its own, in degrees.
    #[serde(default)]
    pub phase: f64,
}

/// How the instruments are wired to the chip.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Wiring {
    /// The output that drives each transmon's drive line, by transmon name.
    pub drives: BTreeMap<String, Connector>,
    pub feedlines: Vec<Feedline>,
    /// The flux line of each coupler, by coupler name.
    #[serde(default)]
    pub fluxes: BTreeMap<String, FluxLine>,
    /// The DC bias of each coupler, by coupler name.
    #[serde(default)]
    pub biases: BTreeMap<String, BiasLine>,
    /// What drive lines play that reaches other transmons; none if left out.
    #[serde(default)]
    pub crosstalk: Vec<Crosstalk>,
}

impl Crosstalk {
    /// Requires a gain of at least 0, a finite phase, and a transmon other than the line's.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self) -> Result<()> {
        let owner = format!("the crosstalk from {} to {}", self.line, self.transmon);
        if !(self.gain >= 0.0 && self.gain.is_finite()) || !self.phase.is_finite() {
            return Err(Error::new(format!(
                "{owner} has a gain below 0 or a phase that is not a number"
            )));
        }
        if self.line == self.transmon {
            return Err(Error::new(format!(
                "{owner} is a line's to its own transmon"
            )));
        }
        Ok(())
    }
}

impl Feedline {
    /// Requires a transmon on it, and a noise and a delay of at least 0.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self) -> Result<()> {
        if self.transmons.is_empty() {
            return Err(Error::new("a feedline has at least one transmon"));
        }
        if !(self.noise >= 0.0 && self.noise.is_finite()) || self.delay < 0 {
            return Err(Error::new(format!(
                "the feedline of {:?} has a noise or a delay below 0",
                self.transmons
            )));
        }
        Ok(())
    }
}

impl FluxLine {
    /// Requires a mixer frequency above 0 if it has one.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self, owner: &str) -> Result<()> {
        if let Some(frequency) = self.mixer_frequency
            && !(frequency > 0.0 && frequency.is_finite())
        {
            return Err(Error::new(format!(
                "the mixer_frequency of {owner} is {frequency}, and must be above 0"
            )));
        }
        Ok(())
    }
}

impl BiasLine {
    /// Requires a module at an address of a rack's, and a resistance above 0 if it has one.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self, owner: &str) -> Result<()> {
        if !(1..=MAX_RACK_ADDRESS).contains(&self.module) {
            return Err(Error::new(format!(
                "{owner} is on module {} of {}; a rack's modules are at 1 to {MAX_RACK_ADDRESS}",
                self.module, self.component
            )));
        }
        if let Some(resistance) = self.resistance
            && !(resistance > 0.0 && resistance.is_finite())
        {
            return Err(Error::new(format!(
                "{owner} has a resistance of {resistance}, and needs a finite resistance above 0"
            )));
        }
        Ok(())
    }
}

impl Wiring {
    /// Requires each value in its range, whatever the chip and the cluster are.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check_values(&self) -> Result<()> {
        for (transmon, drive) in &self.drives {
            drive.check(&format!("the drive line of {transmon}"))?;
        }
        for line in &self.feedlines {
            line.check()?;
            let name = format!("the feedline of {}", line.transmons.join(", "));
            line.source.check(&name)?;
            line.sink.check(&name)?;
        }
        for (coupler, line) in &self.fluxes {
            line.check(&format!("the flux line of {coupler}"))?;
            line.port.check(&format!("the flux line of {coupler}"))?;
        }
        for (coupler, line) in &self.biases {
            line.check(&format!("the bias of {coupler}"))?;
        }
        let mut pairs = BTreeSet::new();
        for crosstalk in &self.crosstalk {
            crosstalk.check()?;
            if !pairs.insert((&crosstalk.line, &crosstalk.transmon)) {
                return Err(Error::new(format!(
                    "the crosstalk from {} to {} is given twice",
                    crosstalk.line, crosstalk.transmon
                )));
            }
        }
        Ok(())
    }

    /// Reads the wiring from a file of JSON, YAML or TOML, by its extension.
    ///
    /// # Errors
    ///
    /// The file cannot be read, or is not of the wiring's form.
    pub fn read(path: &Path) -> Result<Self> {
        read_file(path)
    }

    /// Reads the wiring from text of a format.
    ///
    /// # Errors
    ///
    /// The text is not of the wiring's form.
    pub fn parse(text: &str, format: Format) -> Result<Self> {
        parse_text(text, format)
    }

    /// The modules given, and in each other slot it names the RF module it needs: a QRM-RF
    /// where a feedline is, a QCM-RF for a drive or a flux line with a mixer, and a QCM for
    /// another flux line.
    pub fn get_modules(&self, given: &BTreeMap<u32, ModuleType>) -> BTreeMap<u32, ModuleType> {
        let mut modules = BTreeMap::new();
        for line in &self.feedlines {
            modules.insert(line.source.slot, ModuleType::QrmRf);
            modules.insert(line.sink.slot, ModuleType::QrmRf);
        }
        for drive in self.drives.values() {
            modules.entry(drive.slot).or_insert(ModuleType::QcmRf);
        }
        for line in self.fluxes.values() {
            let module_type = if line.mixer_frequency.is_some() {
                ModuleType::QcmRf
            } else {
                ModuleType::Qcm
            };
            modules.entry(line.port.slot).or_insert(module_type);
        }
        modules.extend(given);
        modules
    }

    /// Requires what the wiring names to be there: the transmons on the chip, and the
    /// outputs and inputs on RF modules of the cluster of that name. A transmon hangs on one
    /// feedline at most, and an input takes one.
    ///
    /// # Errors
    ///
    /// The wiring and the chip or the cluster do not match.
    pub fn check(
        &self,
        chip: &Chip,
        cluster: &str,
        modules: &BTreeMap<u32, ModuleType>,
    ) -> Result<()> {
        let mut hung = BTreeSet::new();
        let mut inputs = BTreeSet::new();
        for line in &self.feedlines {
            line.check()?;
            for transmon in &line.transmons {
                if !hung.insert(transmon) {
                    return Err(Error::new(format!(
                        "transmon {transmon} hangs on more than one feedline"
                    )));
                }
            }
            if !inputs.insert((line.sink.slot, line.sink.index)) {
                return Err(Error::new(format!(
                    "two feedlines reach input {} of slot {}",
                    line.sink.index, line.sink.slot
                )));
            }
        }
        for coupler in self.fluxes.keys().chain(self.biases.keys()) {
            if !chip.couplers.contains_key(coupler) {
                return Err(Error::new(format!(
                    "the wiring names coupler {coupler}, which the chip lacks"
                )));
            }
        }
        for (coupler, line) in &self.fluxes {
            check_flux_line(coupler, line, cluster, modules)?;
        }
        let mut dacs = BTreeMap::new();
        for (coupler, line) in &self.biases {
            line.check(&format!("the bias of {coupler}"))?;
            let dac = (&line.component, line.module, line.dac);
            if let Some(other) = dacs.insert(dac, coupler) {
                return Err(Error::new(format!(
                    "the biases of {other} and {coupler} are on one output, {} of module {} of {}",
                    line.dac, line.module, line.component
                )));
            }
        }
        for crosstalk in &self.crosstalk {
            crosstalk.check()?;
            if !self.drives.contains_key(&crosstalk.line) {
                return Err(Error::new(format!(
                    "the crosstalk from {} to {} is from a drive line the wiring lacks",
                    crosstalk.line, crosstalk.transmon
                )));
            }
        }
        let crossed = self.crosstalk.iter().map(|crosstalk| &crosstalk.transmon);
        let transmons = self.drives.keys().chain(hung).chain(crossed);
        for transmon in transmons {
            if !chip.transmons.contains_key(transmon) {
                return Err(Error::new(format!(
                    "the wiring names transmon {transmon}, which the chip lacks"
                )));
            }
        }
        let mut connectors = Vec::new();
        for (transmon, drive) in &self.drives {
            connectors.push((format!("the drive line of {transmon}"), drive, false));
        }
        for line in &self.feedlines {
            let name = format!("the feedline of {}", line.transmons.join(", "));
            connectors.push((name.clone(), &line.source, false));
            connectors.push((name, &line.sink, true));
        }
        for (coupler, line) in &self.fluxes {
            connectors.push((format!("the flux line of {coupler}"), &line.port, false));
        }
        let mut outputs = BTreeMap::new();
        for (line, connector, is_input) in &connectors {
            if !line.starts_with("the flux line") {
                check_connector(line, connector, *is_input, cluster, modules)?;
            }
            if !*is_input {
                let output = (connector.slot, connector.index);
                if let Some(other) = outputs.insert(output, line) {
                    return Err(Error::new(format!(
                        "{other} and {line} are on one output, {} of slot {}; a line has an output of its own",
                        connector.index, connector.slot
                    )));
                }
            }
        }
        Ok(())
    }

    /// The modules each rack needs for the biases: an S4g, or a D5a for a bias through a
    /// resistance, by address, and by the rack's name.
    pub fn get_racks(&self) -> BTreeMap<String, BTreeMap<u8, RackModuleType>> {
        let mut racks: BTreeMap<String, BTreeMap<u8, RackModuleType>> = BTreeMap::new();
        for line in self.biases.values() {
            let module_type = if line.resistance.is_some() {
                RackModuleType::D5a
            } else {
                RackModuleType::S4g
            };
            racks
                .entry(line.component.clone())
                .or_default()
                .insert(line.module, module_type);
        }
        racks
    }

    /// Requires each bias on an output of a module of a rack: an S4g, or a D5a through a
    /// resistance.
    ///
    /// # Errors
    ///
    /// A bias names a rack, module or output there is not, or a resistance on an S4g.
    pub fn check_biases(
        &self,
        racks: &BTreeMap<String, BTreeMap<u8, RackModuleType>>,
    ) -> Result<()> {
        for (coupler, line) in &self.biases {
            let place = format!(
                "the bias of {coupler} to output {} of module {} of {}",
                line.dac, line.module, line.component
            );
            let module_type = racks
                .get(&line.component)
                .and_then(|modules| modules.get(&line.module));
            let count = match (module_type, line.resistance) {
                (Some(RackModuleType::S4g), None) => 4,
                (Some(RackModuleType::D5a), Some(resistance))
                    if resistance > 0.0 && resistance.is_finite() =>
                {
                    16
                }
                (Some(RackModuleType::S4g), Some(_)) => {
                    return Err(Error::new(format!(
                        "the wiring takes {place}, an S4g, which drives a current: it takes no resistance"
                    )));
                }
                (Some(RackModuleType::D5a), _) => {
                    return Err(Error::new(format!(
                        "the wiring takes {place}, a D5a, which needs a finite resistance above 0 to drive a current"
                    )));
                }
                (None, _) => 0,
            };
            if line.dac >= count {
                return Err(Error::new(format!(
                    "the wiring takes {place}, which the twin's racks do not have"
                )));
            }
        }
        Ok(())
    }
}

fn check_flux_line(
    coupler: &str,
    line: &FluxLine,
    cluster: &str,
    modules: &BTreeMap<u32, ModuleType>,
) -> Result<()> {
    let name = format!("the flux line of {coupler}");
    let port = &line.port;
    if port.component != cluster {
        return Err(Error::new(format!(
            "the wiring takes {name} to {}, and the twin has one cluster, {cluster}",
            port.component
        )));
    }
    let (count, is_rf) = match modules.get(&port.slot) {
        Some(ModuleType::Qcm) => (4, false),
        Some(ModuleType::QcmRf) => (2, true),
        _ => (0, false),
    };
    if port.index >= count {
        return Err(Error::new(format!(
            "the wiring takes {name} to output {} of slot {}, which no QCM or QCM-RF of the cluster has",
            port.index, port.slot
        )));
    }
    match (is_rf, line.mixer_frequency) {
        (true, Some(frequency)) if frequency > 0.0 && frequency.is_finite() => Ok(()),
        (true, _) => Err(Error::new(format!(
            "{name} is on an RF output, which a mixer brings down: it needs a mixer_frequency above 0"
        ))),
        (false, None) => Ok(()),
        (false, Some(_)) => Err(Error::new(format!(
            "{name} is on a baseband output, which takes no mixer_frequency"
        ))),
    }
}

fn check_connector(
    line: &str,
    connector: &Connector,
    is_input: bool,
    cluster: &str,
    modules: &BTreeMap<u32, ModuleType>,
) -> Result<()> {
    if connector.component != cluster {
        return Err(Error::new(format!(
            "the wiring takes {line} to {}, and the twin has one cluster, {cluster}",
            connector.component
        )));
    }
    if !connector.gain.is_finite() {
        return Err(Error::new(format!(
            "the gain of {line} is {}, and must be a number",
            connector.gain
        )));
    }
    let count = match (modules.get(&connector.slot), is_input) {
        (Some(ModuleType::QcmRf), false) => 2,
        (Some(ModuleType::QrmRf), _) => 1,
        _ => 0,
    };
    let kind = if is_input { "input" } else { "output" };
    if connector.index >= count {
        return Err(Error::new(format!(
            "the wiring takes {line} to RF {kind} {} of slot {}, which the cluster does not have",
            connector.index, connector.slot
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WIRING: &str = r#"
        [drives.q0]
        component = "cluster"
        slot = 2
        index = 1

        [[feedlines]]
        transmons = ["q0"]
        source = { component = "cluster", slot = 4, index = 0, gain = -20 }
        sink = { component = "cluster", slot = 4, index = 0 }
        delay = 100
        noise = 1e-3
    "#;

    fn get_modules() -> BTreeMap<u32, ModuleType> {
        BTreeMap::from([(2, ModuleType::QcmRf), (4, ModuleType::QrmRf)])
    }

    fn check(text: &str) -> Result<()> {
        let wiring: Wiring = toml::from_str(text).unwrap();
        let chip: Chip = toml::from_str(crate::config::tests::CHIP).unwrap();
        wiring.check(&chip, "cluster", &get_modules())
    }

    #[test]
    fn a_wiring_is_read_and_checked() {
        let wiring: Wiring = toml::from_str(WIRING).unwrap();
        assert_eq!(wiring.feedlines[0].delay, 100);
        assert!((wiring.feedlines[0].source.get_amplitude_gain() - 0.1).abs() < 1e-12);
        check(WIRING).unwrap();
    }

    #[test]
    fn a_connector_off_a_slot_or_of_no_cluster_is_refused() {
        let wiring = Wiring::parse(WIRING, Format::Toml).unwrap();
        let mut drive = wiring.drives.values().next().unwrap().clone();
        drive.slot = 0;
        let message = drive.check("the drive line").unwrap_err().to_string();
        assert!(message.contains("slot 0"), "{message}");
        drive.slot = 2;
        drive.component = String::new();
        let message = drive.check("the drive line").unwrap_err().to_string();
        assert!(message.contains("names no cluster"), "{message}");
    }

    #[test]
    fn a_wiring_is_read_from_text_of_each_format() {
        let wiring = Wiring::parse(WIRING, Format::Toml).unwrap();
        let json = serde_json::json!({
            "drives": {"q0": {"component": "cluster", "slot": 2, "index": 1}},
            "feedlines": [],
        });
        let read = Wiring::parse(&json.to_string(), Format::Json).unwrap();
        assert_eq!(read.drives["q0"].slot, 2);
        let yaml = "drives: {q0: {component: cluster, slot: 2, index: 1}}\nfeedlines: []\n";
        assert_eq!(
            Wiring::parse(yaml, Format::Yaml).unwrap().drives,
            read.drives
        );
        assert_eq!(wiring.drives["q0"].slot, 2);
        assert!(Wiring::parse(WIRING, Format::Json).is_err());
        assert!(
            "ini"
                .parse::<Format>()
                .unwrap_err()
                .to_string()
                .contains("none of json")
        );
    }

    #[test]
    fn each_slot_is_the_rf_module_it_needs_unless_given() {
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/wiring.toml");
        let wiring = Wiring::read(Path::new(path)).unwrap();

        let modules = wiring.get_modules(&BTreeMap::from([(6, ModuleType::Qcm)]));
        assert_eq!(
            modules,
            BTreeMap::from([
                (2, ModuleType::QcmRf),
                (4, ModuleType::QrmRf),
                (6, ModuleType::Qcm)
            ])
        );
        let given = wiring.get_modules(&BTreeMap::from([(2, ModuleType::QrmRf)]));
        assert_eq!(given[&2], ModuleType::QrmRf);
    }

    #[test]
    fn a_bias_off_a_rack_s_modules_or_on_another_s_output_is_refused() {
        let mut chip: Chip = toml::from_str(include_str!("../tests/data/pair_chip.toml")).unwrap();
        let transmon = chip.transmons["q1"];
        chip.transmons.insert("q2".into(), transmon);
        let mut coupler = chip.couplers["c01"].clone();
        coupler.transmons = ["q1".into(), "q2".into()];
        chip.couplers.insert("c12".into(), coupler);
        let pair = include_str!("../tests/data/pair_wiring.toml");
        let modules = BTreeMap::from([
            (2, ModuleType::QcmRf),
            (4, ModuleType::QrmRf),
            (6, ModuleType::Qcm),
        ]);
        let check = |text: &str| {
            let wiring: Wiring = toml::from_str(text).unwrap();
            wiring.check(&chip, "cluster", &modules)?;
            wiring.check_biases(&wiring.get_racks())
        };
        check(pair).unwrap();
        let message = |text: String| check(&text).unwrap_err().to_string();
        assert!(message(pair.replace("module = 1", "module = 0")).contains("at 1 to 15"));
        let bias = &pair[pair.find("[biases.c01]").unwrap()..];
        let shared = format!("{pair}\n{}", bias.replace("c01", "c12"));
        assert!(message(shared).contains("biases of c01 and c12 are on one output"));
        let infinite = pair.replace("dac = 0", "dac = 0\nresistance = inf");
        assert!(message(infinite).contains("finite resistance"));
    }

    #[test]
    fn a_wiring_that_names_what_is_not_there_is_refused() {
        let message = |text: String| check(&text).unwrap_err().to_string();
        assert!(
            message(WIRING.replace("index = 1", "index = 2")).contains("RF output 2 of slot 2")
        );
        assert!(message(WIRING.replace("slot = 2", "slot = 3")).contains("slot 3"));
        assert!(message(WIRING.replace("[drives.q0]", "[drives.q1]")).contains("transmon q1"));
        assert!(message(WIRING.replacen("\"cluster\"", "\"other\"", 1)).contains("one cluster"));
    }

    #[test]
    fn a_line_on_another_line_s_output_or_a_value_that_is_not_a_number_is_refused() {
        let message = |text: String| check(&text).unwrap_err().to_string();
        let shared = WIRING.replacen(
            "slot = 2\n        index = 1",
            "slot = 4\n        index = 0",
            1,
        );
        assert!(message(shared).contains("one output, 0 of slot 4"));
        assert!(message(WIRING.replace("noise = 1e-3", "noise = nan")).contains("noise"));
        assert!(message(WIRING.replace("gain = -20", "gain = nan")).contains("gain"));
    }
}
