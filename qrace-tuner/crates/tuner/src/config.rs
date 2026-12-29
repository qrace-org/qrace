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

//! What the caller supplies: tergite-tuner's device and node configurations, and the session.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use qrace_control::qblox::HardwareConfig;
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Error;
use crate::state::{DeviceState, Record, get_number, get_value, merge};

/// A coupler's field of the local oscillator, in Hz, of the mixer that brings its flux line's output down.
pub(crate) const CZ_MIXER_FREQUENCY: &str = "cz_mixer_frequency";

/// The section of a configuration whose values every element of its kind takes, under its own.
pub(crate) const ALL: &str = "all";

/// tergite-tuner's ramp and limit of a coupler's current.
const RAMP_RATE: f64 = 40e-6;
const RAMP_MAX_STEP: f64 = 1e-6;
const MAX_CURRENT: f64 = 3.1e-3;
/// The DACs of an S4g, and the most current its widest span gives.
const DAC_NAMES: [&str; 4] = ["dac0", "dac1", "dac2", "dac3"];
const S4G_MAX_CURRENT: f64 = 50e-3;
/// The addresses of a rack's modules.
const MODULE_ADDRESSES: std::ops::RangeInclusive<u8> = 1..=15;

/// How the text of a configuration, or of a device state, is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Json,
    Toml,
}

impl Format {
    /// The format a file's extension names: `.json` or `.toml`.
    pub fn from_path(path: &Path) -> Result<Self, Error> {
        let extension = path.extension().unwrap_or_default();
        match extension.to_string_lossy().to_ascii_lowercase().as_str() {
            "json" => Ok(Self::Json),
            "toml" => Ok(Self::Toml),
            _ => Err(Error::invalid_input(format!(
                "{}: the file must end in .json or .toml",
                path.display()
            ))),
        }
    }
}

/// tergite-tuner's `device_config.toml`: what is known of each resonator, qubit and coupler before tuning.
/// It is written as it is read, each element with its `all` section under it.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "DeviceConfigFile", into = "DeviceConfigFile")]
pub struct DeviceConfig {
    pub name: String,
    /// By qubit, each with the values of `[device.resonator.all]` under its own.
    pub resonators: BTreeMap<String, Record>,
    pub qubits: BTreeMap<String, Record>,
    pub couplers: BTreeMap<String, Record>,
}

impl DeviceConfig {
    /// The configuration from tergite-tuner's `device_config.toml`.
    pub fn from_toml(text: &str) -> Result<Self, Error> {
        Self::parse(text, Format::Toml)
    }

    /// The configuration from text of `format`.
    pub fn parse(text: &str, format: Format) -> Result<Self, Error> {
        parse(text, format, "the device configuration")
    }

    /// Reads a file of JSON or TOML, by its extension.
    pub fn read(path: &Path) -> Result<Self, Error> {
        read(path, "the device configuration")
    }
}

/// tergite-tuner's `node_config.toml`: values laid over the device state while a node runs, by node, then
/// by element or `all`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct NodeConfig {
    pub nodes: BTreeMap<String, BTreeMap<String, Record>>,
}

impl NodeConfig {
    /// The configuration from tergite-tuner's `node_config.toml`.
    pub fn from_toml(text: &str) -> Result<Self, Error> {
        Self::parse(text, Format::Toml)
    }

    /// The configuration from text of `format`.
    pub fn parse(text: &str, format: Format) -> Result<Self, Error> {
        parse(text, format, "the node configuration")
    }

    /// Reads a file of JSON or TOML, by its extension.
    pub fn read(path: &Path) -> Result<Self, Error> {
        read(path, "the node configuration")
    }

    /// What `node` lays over `element`: its `all` section, and the element's own over that.
    pub fn get_overrides(&self, node: &str, element: &str) -> Record {
        let mut overrides = Record::new();
        if let Some(sections) = self.nodes.get(node) {
            for section in [ALL, element] {
                if let Some(record) = sections.get(section) {
                    merge(&mut overrides, record);
                }
            }
        }
        overrides
    }
}

/// tergite-tuner's `spi_config.toml`: where each coupler's current comes from, by coupler. A field it does
/// not know is refused, where tergite-tuner ignores it, so that a misspelt one is not.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(
    try_from = "BTreeMap<String, SpiDacFile>",
    into = "BTreeMap<String, SpiDacFile>"
)]
pub struct SpiConfig {
    pub dacs: BTreeMap<String, SpiDac>,
}

impl SpiConfig {
    /// The configuration from tergite-tuner's `spi_config.toml`, a section for each coupler.
    pub fn from_toml(text: &str) -> Result<Self, Error> {
        Self::parse(text, Format::Toml)
    }

    /// The configuration from text of `format`.
    pub fn parse(text: &str, format: Format) -> Result<Self, Error> {
        parse(text, format, "the SPI configuration")
    }

    /// Reads a file of JSON or TOML, by its extension.
    pub fn read(path: &Path) -> Result<Self, Error> {
        read(path, "the SPI configuration")
    }
}

/// The DAC of an S4g that biases a coupler, and how its current may change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpiDac {
    /// The module's address on the rack, tergite-tuner's `spi_module_number`.
    pub module: u8,
    /// The DAC's number in the module, 0 to 3, from tergite-tuner's `dac_name`, `dac0` to `dac3`.
    pub dac: u8,
    /// How fast the current ramps, in amperes a second: tergite-tuner's 40 µA/s unless `ramp_rate` says.
    pub ramp_rate: f64,
    /// The most a ramp's step changes it, in amperes: tergite-tuner's 1 µA unless `ramp_max_step` says.
    pub ramp_max_step: f64,
    /// The most current, either way, a node may set, in amperes: tergite-tuner's 3.1 mA unless
    /// `max_current` says.
    pub max_current: f64,
}

/// What a session needs: which qubits, the configurations, and where the instruments are.
#[derive(Debug, Clone)]
pub struct SessionConfig {
    /// The qubits to tune, numbered from 0 in this order in the device file.
    pub qubits: Vec<String>,
    /// The couplers to tune, each of two of the qubits, as the device configuration names them.
    pub couplers: Vec<String>,
    /// Where the couplers' currents come from; needed only with couplers.
    pub spi: Option<SpiConfig>,
    /// The SPI rack's serial port, or `socket://HOST:PORT` for an emulated one; given with `spi`.
    pub spi_port: Option<String>,
    pub device: DeviceConfig,
    pub nodes: NodeConfig,
    /// qblox-scheduler's hardware configuration, as qrace-control reads it.
    pub hardware: HardwareConfig,
    /// The address of each cluster of the hardware configuration, by its name.
    pub clusters: BTreeMap<String, String>,
    /// An earlier run's results, laid over the device configuration.
    pub start: Option<DeviceState>,
    /// The run's folder; nothing is written if there is none.
    pub output: Option<PathBuf>,
    /// How long a cluster may take to answer, and to run a program beyond how long the program plays.
    pub timeout: Duration,
    /// The nodes each named node runs after, in place of those it runs after in the graph.
    pub depends_on: BTreeMap<String, Vec<String>>,
}

impl SessionConfig {
    /// How long a cluster may take to answer, and to run a program beyond how long it plays, unless a
    /// caller says.
    pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);
}

/// Reads the text of a document, `what`, refusing what is not one.
// `T` is whichever document the caller expects; `DeserializeOwned` says it keeps no borrow of the text.
pub(crate) fn parse<T: DeserializeOwned>(
    text: &str,
    format: Format,
    what: &str,
) -> Result<T, Error> {
    let parsed = match format {
        Format::Json => serde_json::from_str(text).map_err(|error| error.to_string()),
        Format::Toml => toml::from_str(text).map_err(|error| error.to_string()),
    };
    parsed.map_err(|error| Error::invalid_input(format!("{what} is not valid: {error}")))
}

/// Reads a file of a document, `what`, in the format its extension names.
pub(crate) fn read<T: DeserializeOwned>(path: &Path, what: &str) -> Result<T, Error> {
    let format = Format::from_path(path)?;
    let text = fs::read_to_string(path).map_err(|error| Error::from_io(path, error))?;
    parse(&text, format, &format!("{}: {what}", path.display()))
}

/// A coupler's `cz_mixer_frequency`, if it has one: a finite number above 0.
pub(crate) fn get_cz_mixer_frequency(record: &Record, coupler: &str) -> Result<Option<f64>, Error> {
    if get_value(record, CZ_MIXER_FREQUENCY).is_none() {
        return Ok(None);
    }
    let frequency = get_number(record, coupler, CZ_MIXER_FREQUENCY)?;
    if !(frequency.is_finite() && frequency > 0.0) {
        return Err(Error::invalid_input(format!(
            "{coupler} {CZ_MIXER_FREQUENCY} is {frequency} Hz: give a number above 0"
        )));
    }
    Ok(Some(frequency))
}

/// A [`DeviceConfig`] as it is laid out in its file.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceConfigFile {
    device: DeviceSection,
    #[serde(default, rename = "layout", skip_serializing)]
    _layout: Value,
}

/// The `[device]` table of the file.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceSection {
    #[serde(default)]
    name: String,
    #[serde(default, rename = "owner", skip_serializing)]
    _owner: Value,
    #[serde(default)]
    resonator: BTreeMap<String, Record>,
    #[serde(default)]
    qubit: BTreeMap<String, Record>,
    #[serde(default)]
    coupler: BTreeMap<String, Record>,
}

impl TryFrom<DeviceConfigFile> for DeviceConfig {
    type Error = Error;

    /// The file's elements, each with its `all` section under it, and each mixer frequency checked.
    fn try_from(file: DeviceConfigFile) -> Result<Self, Error> {
        let DeviceSection {
            name,
            resonator,
            qubit,
            coupler,
            ..
        } = file.device;
        let couplers = get_elements(coupler);
        for (name, record) in &couplers {
            get_cz_mixer_frequency(record, name)?;
        }
        Ok(Self {
            name,
            resonators: get_elements(resonator),
            qubits: get_elements(qubit),
            couplers,
        })
    }
}

/// Each element's section with the `all` section under it; `all` itself is dropped.
fn get_elements(mut sections: BTreeMap<String, Record>) -> BTreeMap<String, Record> {
    let all = sections.remove(ALL).unwrap_or_default();
    let mut elements = BTreeMap::new();
    for (element, record) in sections {
        let mut merged = all.clone();
        merge(&mut merged, &record);
        elements.insert(element, merged);
    }
    elements
}

impl From<DeviceConfig> for DeviceConfigFile {
    /// The file a configuration is written as, with no `owner` or `layout`.
    fn from(config: DeviceConfig) -> Self {
        let device = DeviceSection {
            name: config.name,
            _owner: Value::Null,
            resonator: config.resonators,
            qubit: config.qubits,
            coupler: config.couplers,
        };
        Self {
            device,
            _layout: Value::Null,
        }
    }
}

/// A coupler's section of `spi_config.toml`, as written.
#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SpiDacFile {
    spi_module_number: u8,
    dac_name: String,
    #[serde(default, rename = "edge_group", skip_serializing)]
    _edge_group: Option<Value>,
    ramp_rate: Option<f64>,
    ramp_max_step: Option<f64>,
    max_current: Option<f64>,
}

impl TryFrom<BTreeMap<String, SpiDacFile>> for SpiConfig {
    type Error = Error;

    /// Each section's DAC, checked.
    fn try_from(sections: BTreeMap<String, SpiDacFile>) -> Result<Self, Error> {
        let mut dacs = BTreeMap::new();
        for (coupler, section) in sections {
            let dac = get_dac(&coupler, section)?;
            dacs.insert(coupler, dac);
        }
        Ok(Self { dacs })
    }
}

/// A coupler's DAC from its section, with tergite-tuner's ramp and limit where it gives none.
fn get_dac(coupler: &str, section: SpiDacFile) -> Result<SpiDac, Error> {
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
fn check_module(coupler: &str, module: u8) -> Result<(), Error> {
    if !MODULE_ADDRESSES.contains(&module) {
        return Err(invalid_dac(
            coupler,
            format!("spi_module_number is {module}, not an address from 1 to 15"),
        ));
    }
    Ok(())
}

/// The number of the DAC a section's `dac_name` names.
fn get_dac_number(coupler: &str, dac_name: &str) -> Result<u8, Error> {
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
    Error::invalid_input(format!("{coupler}: {what}"))
}

/// The `value` the section gives for `name`, or `default`: above 0.
fn get_positive(coupler: &str, value: Option<f64>, name: &str, default: f64) -> Result<f64, Error> {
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
fn check_limits(coupler: &str, dac: &SpiDac) -> Result<(), Error> {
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

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::ErrorKind;

    #[test]
    fn a_device_configuration_gives_each_element_its_all_section_under_its_own() {
        let text = r#"
            [device]
            name = "chip"
            owner = "lab"
            [device.resonator.all]
            attenuation = 10
            [device.resonator]
            q0 = { VNA_frequency = 6.5e9 }
            q1 = { VNA_frequency = 6.8e9, attenuation = 12 }
            [device.qubit.all]
            measure.pulse_amp = 0.1
            measure.acq_delay = 2.2e-7
            [device.qubit.q0]
            measure.pulse_amp = 0.2
            [layout.qubit.q0]
            position = { column = 0, row = 0 }
        "#;

        let config = DeviceConfig::from_toml(text).unwrap();

        assert_eq!(config.name, "chip");
        assert_eq!(config.resonators["q0"]["attenuation"], json!(10));
        assert_eq!(config.resonators["q1"]["attenuation"], json!(12));
        assert!(!config.resonators.contains_key(ALL));
        let measure = json!({"pulse_amp": 0.2, "acq_delay": 2.2e-7});
        assert_eq!(config.qubits["q0"]["measure"], measure);
    }

    #[test]
    fn a_device_configuration_with_an_unknown_section_is_refused() {
        let error = DeviceConfig::from_toml("[device]\n[device.resonators]\nq0 = {}").unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }

    #[test]
    fn a_couplers_mixer_frequency_is_a_finite_number_above_0() {
        let parse = |value: &str| {
            DeviceConfig::from_toml(&format!("[device.coupler.c]\ncz_mixer_frequency = {value}"))
        };

        let config = parse("4.4e9").unwrap();
        assert_eq!(config.couplers["c"]["cz_mixer_frequency"], json!(4.4e9));
        for value in ["0", "-4.4e9", "inf", "nan", "\"4.4e9\""] {
            let error = parse(value).unwrap_err();
            assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
            assert!(error.message.contains("cz_mixer_frequency"), "{error}");
        }
    }

    #[test]
    fn an_elements_own_node_section_is_over_the_all_section() {
        let text = r#"
            [resonator_spectroscopy.all]
            reset.duration = 6e-5
            frequency_span = 4e6
            [resonator_spectroscopy.q1]
            frequency_span = 2e6
        "#;

        let config = NodeConfig::from_toml(text).unwrap();

        let q1 = config.get_overrides("resonator_spectroscopy", "q1");
        assert_eq!(
            Value::Object(q1),
            json!({"reset": {"duration": 6e-5}, "frequency_span": 2e6})
        );
        let q0 = config.get_overrides("resonator_spectroscopy", "q0");
        assert_eq!(q0["frequency_span"], json!(4e6));
        assert!(config.get_overrides("punchout", "q0").is_empty());
    }

    #[test]
    fn a_configuration_is_written_as_it_is_read_and_read_again_alike() {
        let device = DeviceConfig::from_toml(
            "[device]\nname = \"chip\"\n[device.qubit.all]\nmeasure.pulse_amp = 0.1\n[device.qubit.q0]\n",
        )
        .unwrap();
        let text = serde_json::to_string(&device).unwrap();
        assert_eq!(DeviceConfig::parse(&text, Format::Json).unwrap(), device);
        assert_eq!(device.qubits["q0"]["measure"], json!({"pulse_amp": 0.1}));

        let spi =
            SpiConfig::from_toml("[c]\nspi_module_number = 2\ndac_name = \"dac3\"\nedge_group = 1")
                .unwrap();
        let text = serde_json::to_string(&spi).unwrap();
        assert_eq!(SpiConfig::parse(&text, Format::Json).unwrap(), spi);
        assert_eq!((spi.dacs["c"].module, spi.dacs["c"].dac), (2, 3));
    }

    #[test]
    fn a_file_is_read_in_the_format_its_extension_names() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("node_config.json");
        fs::write(&path, r#"{"t1": {"all": {"reset": {"duration": 1e-4}}}}"#).unwrap();
        let config = NodeConfig::read(&path).unwrap();
        assert_eq!(
            config.get_overrides("t1", "q0")["reset"],
            json!({"duration": 1e-4})
        );

        let error = NodeConfig::read(&folder.path().join("node_config.yaml")).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput);
        let error = NodeConfig::read(&folder.path().join("missing.toml")).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Io);
    }
}
