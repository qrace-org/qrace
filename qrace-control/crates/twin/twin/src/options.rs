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

//! What starts a twin from the text of its chip and wiring, as other languages start one.

use std::collections::BTreeMap;

use qrace_control_emulator::qblox::{ClusterConfig, DEFAULT_IDN, ModuleType};
use serde::Deserialize;

use crate::{Chip, Emulators, Error, Format, Result, Twin, Wiring};

/// How a twin is started from text. Every field may be left out.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Options {
    /// How the chip and the wiring are written: `json`, `yaml` or `toml`, the default.
    pub format: String,
    /// The name the wiring gives the cluster; `cluster` by default.
    pub cluster: String,
    /// The cluster's local port; 0, the default, picks a free one.
    pub port: u16,
    /// What the noise starts from, in place of the chip's `noise_seed`.
    pub seed: Option<u64>,
    /// A module by slot, by type: `qcm`, `qcm-rf`, `qrm`, `qrm-rf` or `qtm`. Each other slot the
    /// wiring names gets the module it needs, as [`Wiring::get_modules`] gives it.
    pub modules: BTreeMap<u32, String>,
    /// The answer to `*IDN?`.
    pub idn: String,
    /// The further clusters of a twin of several, by the names the wiring gives them, besides
    /// `cluster`.
    pub other_clusters: BTreeMap<String, ClusterOptions>,
}

/// How a further cluster of a twin is started. Every field may be left out.
#[derive(Debug, Clone, Default, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ClusterOptions {
    /// Its local port; 0 picks a free one.
    pub port: u16,
    /// A module by slot, as `modules` of [`Options`] gives those of `cluster`.
    pub modules: BTreeMap<u32, String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            format: "toml".to_owned(),
            cluster: "cluster".to_owned(),
            port: 0,
            seed: None,
            modules: BTreeMap::new(),
            idn: DEFAULT_IDN.to_owned(),
            other_clusters: BTreeMap::new(),
        }
    }
}

impl Twin {
    /// Starts a twin, as [`Twin::start`] does, from the text of its chip and its wiring.
    ///
    /// # Errors
    ///
    /// The text or an option cannot be read, the twin is refused, or an instrument cannot
    /// listen.
    pub fn start_from_text(chip: &str, wiring: &str, options: &Options) -> Result<Emulators> {
        let format: Format = options.format.parse()?;
        let chip =
            Chip::parse(chip, format).map_err(|error| Error::new(format!("the chip: {error}")))?;
        let wiring = Wiring::parse(wiring, format)
            .map_err(|error| Error::new(format!("the wiring: {error}")))?;
        Self::start_with_options(chip, wiring, options)
    }

    /// Starts a twin, as [`Twin::start`] does, of a chip and a wiring that are already read, with
    /// the cluster's name, port, noise seed, modules and answer to `*IDN?` that `options` gives.
    /// Its `format` is not used.
    ///
    /// # Errors
    ///
    /// An option cannot be read, the twin is refused, or an instrument cannot listen.
    pub fn start_with_options(
        mut chip: Chip,
        wiring: Wiring,
        options: &Options,
    ) -> Result<Emulators> {
        check_idn(&options.idn)?;
        if options.seed.is_some() {
            chip.noise_seed = options.seed;
        }
        if options.other_clusters.contains_key(&options.cluster) {
            return Err(Error::new(format!(
                "two clusters are named {}",
                options.cluster
            )));
        }
        let configs = get_cluster_configs(&wiring, options)?;
        let configs: Vec<(&str, &ClusterConfig)> = configs
            .iter()
            .map(|(name, config)| (*name, config))
            .collect();
        Self::start_clusters(chip, wiring, &configs)
    }
}

impl Emulators {
    /// The address, `HOST:PORT`, of each further cluster of a twin of several, by name.
    pub fn get_other_addresses(&self) -> BTreeMap<String, String> {
        self.others
            .iter()
            .map(|(name, cluster)| (name.clone(), cluster.get_address()))
            .collect()
    }

    /// The address of the cluster, `HOST:PORT`, and that of each SPI rack by name,
    /// `socket://HOST:PORT`.
    pub fn get_addresses(&self) -> (String, BTreeMap<String, String>) {
        let racks = self
            .racks
            .iter()
            .map(|(name, rack)| (name.clone(), rack.get_port()))
            .collect();
        (self.cluster.get_address(), racks)
    }
}

/// An `*IDN?` answer is one line of text.
fn check_idn(idn: &str) -> Result<()> {
    if idn.contains(char::is_control) {
        return Err(Error::new(format!(
            "the idn {idn:?} has a control character, which ends an answer"
        )));
    }
    Ok(())
}

/// The config of each cluster of the options by its name, `cluster` first.
///
/// The `'a` says the names are borrowed from the options rather than copied.
fn get_cluster_configs<'a>(
    wiring: &Wiring,
    options: &'a Options,
) -> Result<Vec<(&'a str, ClusterConfig)>> {
    let mut configs = Vec::new();
    let first = get_cluster_config(
        wiring,
        &options.cluster,
        options.port,
        &options.modules,
        &options.idn,
    )?;
    configs.push((options.cluster.as_str(), first));
    for (name, other) in &options.other_clusters {
        let config = get_cluster_config(wiring, name, other.port, &other.modules, &options.idn)?;
        configs.push((name.as_str(), config));
    }
    Ok(configs)
}

/// The config of a cluster whose modules are given by slot and type name, and those the wiring
/// needs besides.
fn get_cluster_config(
    wiring: &Wiring,
    name: &str,
    port: u16,
    modules: &BTreeMap<u32, String>,
    idn: &str,
) -> Result<ClusterConfig> {
    let mut given = BTreeMap::new();
    for (slot, module) in modules {
        given.insert(*slot, module.parse::<ModuleType>().map_err(Error::new)?);
    }
    Ok(ClusterConfig {
        port,
        idn: idn.to_owned(),
        modules: wiring.get_modules(name, &given),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CHIP: &str = include_str!("../tests/data/pair_chip.toml");
    const WIRING: &str = include_str!("../tests/data/pair_wiring.toml");

    #[test]
    fn a_twin_is_started_from_text_with_its_options() {
        let options: Options =
            serde_json::from_str(r#"{"seed": 7, "modules": {"6": "QCM"}}"#).unwrap();
        let emulators = Twin::start_from_text(CHIP, WIRING, &options).unwrap();
        let (cluster, racks) = emulators.get_addresses();
        assert!(cluster.starts_with("127.0.0.1:"), "{cluster}");
        assert!(racks["spi"].starts_with("socket://127.0.0.1:"), "{racks:?}");
    }

    #[test]
    fn text_or_an_option_that_cannot_be_read_is_refused() {
        let start = |chip: &str, options: &str| {
            let options: Options = serde_json::from_str(options).unwrap();
            Twin::start_from_text(chip, WIRING, &options)
                .err()
                .unwrap()
                .to_string()
        };
        assert!(start(CHIP, r#"{"format": "ini"}"#).contains("none of json"));
        assert!(start(CHIP, r#"{"format": "json"}"#).starts_with("the chip: "));
        assert!(start(CHIP, r#"{"modules": {"6": "qxm"}}"#).contains("not one of qcm"));
        assert!(start("", "{}").contains("the chip: "));
        assert!(start(CHIP, r#"{"idn": "a\nb"}"#).contains("control character"));
        assert!(serde_json::from_str::<Options>(r#"{"sed": 7}"#).is_err());
    }
}
