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
// Modified from tergite_twin/chip/config.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! The true parameters of a chip, which its calibration does not see.

use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::{Error, Result};

/// Where a drive's carrier goes by a positive phase shift.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum PhaseDirection {
    /// Ahead, as Qblox documents.
    Ahead,
    /// Behind, as the `Rz` of `qblox-scheduler` needs.
    #[default]
    Behind,
}

/// A fixed-frequency transmon, as it is, not as its calibration finds it.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Transmon {
    /// Of the transition from |0> to |1>, in Hz.
    pub frequency: f64,
    /// The frequency of |1> to |2> less that of |0> to |1>, in Hz; negative for a transmon.
    pub anharmonicity: f64,
    /// The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
    pub rabi_frequency: f64,
    /// The relaxation time, in seconds.
    pub t1: f64,
    /// The dephasing time, in seconds: at most twice `t1`.
    pub t2: f64,
    #[serde(default)]
    pub phase_direction: PhaseDirection,
    /// The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5;
    /// 0 if left out.
    #[serde(default)]
    pub residual_population: f64,
    /// How far its frequency wanders, in Hz over the square root of a second the chip plays:
    /// the standard deviation of its change over a second. 0 if left out.
    #[serde(default)]
    pub frequency_drift: f64,
}

/// A transmon's readout resonator, a hanger on its feedline. Its dip moves with its transmon's
/// level, and towards its bare frequency as the readout grows stronger.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Resonator {
    /// Of its dip with its transmon in |0>, at a weak readout, in Hz.
    pub frequency: f64,
    /// The shift of its dip, in Hz, with its transmon in |1>; twice that in |2>.
    pub dispersive_shift: f64,
    /// Of its dip at a readout too strong for the transmon to shift it, in Hz.
    pub bare_frequency: f64,
    /// The amplitude at the chip at which its dip is half way to its bare frequency.
    pub critical_amplitude: f64,
    pub internal_quality: f64,
    pub coupling_quality: f64,
}

/// A flux-tunable coupler: a transmon of a SQUID between two transmons.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Coupler {
    /// The transmons it couples.
    #[serde(deserialize_with = "deserialize_pair")]
    pub transmons: [String; 2],
    /// Of its transition from |0> to |1> at zero flux, in Hz.
    pub max_frequency: f64,
    /// Of its SQUID's junctions: the part of its Josephson energy left at half a flux quantum;
    /// 0 for a symmetric SQUID.
    #[serde(default)]
    pub asymmetry: f64,
    /// In Hz; negative for a transmon.
    pub anharmonicity: f64,
    /// Its exchange coupling to each of its transmons, in their order, in Hz.
    #[serde(deserialize_with = "deserialize_pair")]
    pub couplings: [f64; 2],
    /// The exchange coupling between its transmons themselves, through their capacitance, in Hz.
    /// A chip sets it to cancel the ZZ the coupler gives them where the coupler idles.
    #[serde(default)]
    pub direct_coupling: f64,
    /// Its relaxation time, in seconds; none if it does not decay.
    #[serde(default)]
    pub t1: Option<f64>,
    /// Its dephasing time, in seconds; given with its `t1`, and at most twice it.
    #[serde(default)]
    pub t2: Option<f64>,
    /// Its flux, in flux quanta, without a current or a pulse.
    #[serde(default)]
    pub flux_offset: f64,
    /// The flux, in flux quanta, of an ampere of DC current.
    #[serde(default)]
    pub flux_per_current: f64,
    /// The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip.
    pub flux_per_amplitude: f64,
}

/// A chip: its transmons and their resonators, by transmon name, and its couplers.
#[derive(Debug, Clone, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Chip {
    pub transmons: BTreeMap<String, Transmon>,
    pub resonators: BTreeMap<String, Resonator>,
    #[serde(default)]
    pub couplers: BTreeMap<String, Coupler>,
    /// Whether two driven transmons pick up the static ZZ of the parked coupler between them,
    /// which plays them together; on if left out.
    #[serde(default = "get_true")]
    pub static_zz: bool,
    /// Seeds which level each reading finds and the noise on it, so that a run reads the same
    /// each time; fresh for each twin if none.
    #[serde(default)]
    pub noise_seed: Option<u64>,
    /// How many bins a turn of a flux pulse's carrier phase is rounded to, so that the pulses of
    /// shots whose phases run on share what they play: 64 puts a population off by about 1e-3 on a
    /// CZ benchmark. A cell of more than 24 states keeps its phases. Exact if none.
    #[serde(default)]
    pub flux_phase_bins: Option<u32>,
}

impl Chip {
    /// Reads a chip from a file of JSON, YAML or TOML, by its extension.
    ///
    /// # Errors
    ///
    /// The file cannot be read, is not of the chip's form, or [`Chip::check`] refuses it.
    pub fn read(path: &Path) -> Result<Self> {
        let chip: Self = read_file(path)?;
        chip.check()?;
        Ok(chip)
    }

    /// Reads a chip from text of a format.
    ///
    /// # Errors
    ///
    /// The text is not of the chip's form, or [`Chip::check`] refuses it.
    pub fn parse(text: &str, format: Format) -> Result<Self> {
        let chip: Self = parse_text(text, format)?;
        chip.check()?;
        Ok(chip)
    }

    /// Requires each value in its range, a resonator for each transmon and a transmon for each
    /// resonator, and each coupler between two of its transmons.
    ///
    /// # Errors
    ///
    /// A value is out of its range, or the names do not match.
    pub fn check(&self) -> Result<()> {
        self.check_flux_phase_bins()?;
        for (name, transmon) in &self.transmons {
            transmon.check(&format!("transmon {name}"))?;
        }
        for (name, resonator) in &self.resonators {
            resonator.check(&format!("resonator {name}"))?;
        }
        self.check_resonator_names()?;
        self.check_couplers()
    }

    /// Requires `flux_phase_bins`, if the chip gives it, to be in its range.
    fn check_flux_phase_bins(&self) -> Result<()> {
        if let Some(bins) = self.flux_phase_bins
            && !(4..=1 << 20).contains(&bins)
        {
            return Err(Error::new(format!(
                "the flux_phase_bins of the chip is {bins}, and must be from 4 to {}",
                1 << 20
            )));
        }
        Ok(())
    }

    /// Requires a resonator for each transmon and a transmon for each resonator.
    fn check_resonator_names(&self) -> Result<()> {
        let transmons: Vec<&String> = self.transmons.keys().collect();
        let resonators: Vec<&String> = self.resonators.keys().collect();
        if transmons != resonators {
            return Err(Error::new(format!(
                "the transmons {transmons:?} and the resonators {resonators:?} must be the same names"
            )));
        }
        Ok(())
    }

    /// Requires each coupler's values and transmons, and no pair with two couplers.
    fn check_couplers(&self) -> Result<()> {
        let mut pairs = BTreeMap::new();
        for (name, coupler) in &self.couplers {
            self.check_coupler(name, coupler)?;
            let mut pair = coupler.transmons.clone();
            // Sorted, so that either order of the two is the same pair.
            pair.sort();
            if let Some(other) = pairs.insert(pair, name) {
                return Err(Error::new(format!(
                    "couplers {other} and {name} couple the same transmons; a pair has one coupler"
                )));
            }
        }
        Ok(())
    }

    fn check_coupler(&self, name: &str, coupler: &Coupler) -> Result<()> {
        coupler.check_values(&format!("coupler {name}"))?;
        if let Some(missing) = coupler
            .transmons
            .iter()
            .find(|transmon| !self.transmons.contains_key(*transmon))
        {
            return Err(Error::new(format!(
                "coupler {name} couples transmon {missing}, which the chip lacks"
            )));
        }
        Ok(())
    }
}

impl Transmon {
    /// Requires each value in its range.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self, owner: &str) -> Result<()> {
        let positive = [
            ("frequency", self.frequency),
            ("rabi_frequency", self.rabi_frequency),
            ("t1", self.t1),
            ("t2", self.t2),
        ];
        check_positive(owner, &positive)?;
        check_anharmonicity(owner, self.anharmonicity)?;
        check_dephasing(owner, self.t1, self.t2)?;
        if !(self.frequency_drift >= 0.0 && self.frequency_drift.is_finite()) {
            return Err(Error::new(format!(
                "the frequency_drift of {owner} is {}, and must be at least 0",
                self.frequency_drift
            )));
        }
        if !(0.0..0.5).contains(&self.residual_population) {
            return Err(Error::new(format!(
                "the residual_population of {owner} is {}, and must be from 0 up to 0.5",
                self.residual_population
            )));
        }
        Ok(())
    }
}

impl Resonator {
    /// Requires each value in its range.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check(&self, owner: &str) -> Result<()> {
        let positive = [
            ("frequency", self.frequency),
            ("bare_frequency", self.bare_frequency),
            ("critical_amplitude", self.critical_amplitude),
            ("internal_quality", self.internal_quality),
            ("coupling_quality", self.coupling_quality),
        ];
        check_positive(owner, &positive)?;
        if !(self.dispersive_shift.is_finite() && self.dispersive_shift != 0.0) {
            return Err(Error::new(format!(
                "the dispersive_shift of {owner} is {}, and must be a number other than 0: a \
                 readout tells the states apart by it",
                self.dispersive_shift
            )));
        }
        Ok(())
    }
}

impl Coupler {
    /// Requires each value in its range, and two transmons it couples.
    ///
    /// # Errors
    ///
    /// A value is out of its range.
    pub fn check_values(&self, owner: &str) -> Result<()> {
        check_positive(owner, &[("max_frequency", self.max_frequency)])?;
        check_anharmonicity(owner, self.anharmonicity)?;
        self.check_finite(owner)?;
        self.check_nonzero(owner)?;
        if !(0.0..=1.0).contains(&self.asymmetry) {
            return Err(Error::new(format!(
                "the asymmetry of {owner} is {}, and must be from 0 to 1",
                self.asymmetry
            )));
        }
        let [first, second] = &self.transmons;
        if first == second {
            return Err(Error::new(format!(
                "{owner} couples {first} to itself; a coupler couples two transmons"
            )));
        }
        self.check_decay(owner)
    }

    /// Requires the values that may be 0 or negative to be numbers.
    fn check_finite(&self, owner: &str) -> Result<()> {
        let finite = [
            ("direct_coupling", self.direct_coupling),
            ("flux_offset", self.flux_offset),
            ("flux_per_current", self.flux_per_current),
        ];
        for (field, value) in finite {
            if !value.is_finite() {
                return Err(Error::new(format!(
                    "the {field} of {owner} is {value}, and must be a number"
                )));
            }
        }
        Ok(())
    }

    /// Requires the couplings and the flux per amplitude to be numbers other than 0.
    fn check_nonzero(&self, owner: &str) -> Result<()> {
        // A coupler that couples nothing, or a flux line that moves no flux, is a value left out.
        let nonzero = [
            ("couplings", self.couplings[0]),
            ("couplings", self.couplings[1]),
            ("flux_per_amplitude", self.flux_per_amplitude),
        ];
        for (field, value) in nonzero {
            if !(value.is_finite() && value != 0.0) {
                return Err(Error::new(format!(
                    "the {field} of {owner} is {value}, and must be a number other than 0"
                )));
            }
        }
        Ok(())
    }

    /// Requires a `t1` and a `t2` in range, or neither, for a coupler that does not decay.
    fn check_decay(&self, owner: &str) -> Result<()> {
        match (self.t1, self.t2) {
            (None, None) => Ok(()),
            (Some(t1), Some(t2)) => {
                check_positive(owner, &[("t1", t1), ("t2", t2)])?;
                check_dephasing(owner, t1, t2)
            }
            _ => Err(Error::new(format!(
                "{owner} takes its t1 and t2 together, or neither"
            ))),
        }
    }
}

fn get_true() -> bool {
    true
}

/// Requires an anharmonicity below 0; `owner` names whose it is in the error.
fn check_anharmonicity(owner: &str, anharmonicity: f64) -> Result<()> {
    if !(anharmonicity < 0.0 && anharmonicity.is_finite()) {
        return Err(Error::new(format!(
            "the anharmonicity of {owner} is {anharmonicity}, and must be below 0"
        )));
    }
    Ok(())
}

/// Requires a `t2` no longer than twice the `t1`; `owner` names whose they are in the error.
fn check_dephasing(owner: &str, t1: f64, t2: f64) -> Result<()> {
    if t2 > 2.0 * t1 {
        return Err(Error::new(format!(
            "the t2 of {owner}, {t2}, is longer than twice its t1, {t1}"
        )));
    }
    Ok(())
}

fn check_positive(owner: &str, values: &[(&str, f64)]) -> Result<()> {
    for (name, value) in values {
        if !(*value > 0.0 && value.is_finite()) {
            return Err(Error::new(format!(
                "the {name} of {owner} is {value}, and must be above 0"
            )));
        }
    }
    Ok(())
}

/// Two values, refusing a list of more, which an array would take the first two of.
///
/// Generic over the values' type `T`; `'de` is serde's name for how long the text read from lives.
fn deserialize_pair<'de, D, T>(deserializer: D) -> std::result::Result<[T; 2], D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    let values: Vec<T> = Vec::deserialize(deserializer)?;
    let count = values.len();
    <[T; 2]>::try_from(values)
        .map_err(|_| serde::de::Error::custom(format!("a list of 2 values, not {count}")))
}

/// How the text of a chip or a wiring is written.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Json,
    Yaml,
    Toml,
}

impl std::str::FromStr for Format {
    type Err = Error;

    /// A format from its name or a file's extension: `json`, `yaml`, `yml` or `toml`.
    fn from_str(name: &str) -> Result<Self> {
        match name {
            "json" => Ok(Self::Json),
            "yaml" | "yml" => Ok(Self::Yaml),
            "toml" => Ok(Self::Toml),
            other => Err(Error::new(format!(
                "{other:?} is none of json, yaml, yml and toml"
            ))),
        }
    }
}

/// Reads a file of JSON, YAML or TOML into a value, by its extension.
///
/// `for<'de>`: the value owns all it holds, so it can outlive the text it was read from.
pub(crate) fn read_file<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<T> {
    let at = |error: &dyn std::fmt::Display| Error::new(format!("{}: {error}", path.display()));
    let text = std::fs::read_to_string(path).map_err(|error| at(&error))?;
    let extension = path.extension().unwrap_or_default();
    let format: Format = extension
        .to_str()
        .unwrap_or_default()
        .parse()
        .map_err(|error| at(&error))?;
    parse_text(&text, format).map_err(|error| at(&error))
}

/// Reads text of a format into a value.
pub(crate) fn parse_text<T: for<'de> Deserialize<'de>>(text: &str, format: Format) -> Result<T> {
    match format {
        Format::Json => serde_json::from_str(text).map_err(|error| error.to_string()),
        Format::Yaml => yaml_serde::from_str(text).map_err(|error| error.to_string()),
        Format::Toml => toml::from_str(text).map_err(|error| error.to_string()),
    }
    .map_err(Error::new)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub(crate) const CHIP: &str = r#"
        noise_seed = 0

        [transmons.q0]
        frequency = 4.8e9
        anharmonicity = -230e6
        rabi_frequency = 25e6
        t1 = 60e-6
        t2 = 50e-6

        [resonators.q0]
        frequency = 6.5e9
        dispersive_shift = -1e6
        bare_frequency = 6.502e9
        critical_amplitude = 0.5
        internal_quality = 1e6
        coupling_quality = 2e4
    "#;

    fn get_chip(text: &str) -> Result<Chip> {
        let chip: Chip = toml::from_str(text).map_err(|error| Error::new(error.to_string()))?;
        chip.check()?;
        Ok(chip)
    }

    #[test]
    fn a_chip_is_read_with_its_values_and_defaults() {
        let chip = get_chip(CHIP).unwrap();
        let transmon = chip.transmons["q0"];
        assert_eq!(transmon.frequency, 4.8e9);
        assert_eq!(transmon.phase_direction, PhaseDirection::Behind);
        assert_eq!(chip.resonators["q0"].coupling_quality, 2e4);
        assert_eq!(chip.noise_seed, Some(0));
        assert_eq!(chip.flux_phase_bins, None);
    }

    #[test]
    fn a_chip_rounds_the_phases_of_its_flux_pulses_to_a_sane_number_of_bins() {
        let with = |bins: &str| format!("flux_phase_bins = {bins}\n{CHIP}");
        assert_eq!(get_chip(&with("64")).unwrap().flux_phase_bins, Some(64));
        for bins in ["0", "3", "2000000"] {
            let message = get_chip(&with(bins)).unwrap_err().to_string();
            assert!(message.contains("flux_phase_bins"), "{message}");
        }
    }

    #[test]
    fn a_chip_with_a_wrong_value_or_name_is_refused() {
        let message = |text: String| get_chip(&text).unwrap_err().to_string();
        assert!(message(CHIP.replace("t2 = 50e-6", "t2 = 150e-6")).contains("twice its t1"));
        assert!(message(CHIP.replace("t1 = 60e-6", "t1 = 0")).contains("t1 of transmon q0"));
        assert!(message(CHIP.replace("[resonators.q0]", "[resonators.q1]")).contains("same names"));
        assert!(message(CHIP.replace("t1 =", "tone =")).contains("unknown field"));
        let positive = CHIP.replace("anharmonicity = -230e6", "anharmonicity = 230e6");
        assert!(message(positive).contains("anharmonicity of transmon q0"));
        for shift in ["nan", "0"] {
            let text = CHIP.replace(
                "dispersive_shift = -1e6",
                &format!("dispersive_shift = {shift}"),
            );
            assert!(message(text).contains("dispersive_shift"));
        }
    }

    #[test]
    fn a_coupler_that_couples_nothing_or_moves_no_flux_is_refused() {
        let pair = include_str!("../tests/data/pair_chip.toml");
        let message = |text: String| get_chip(&text).unwrap_err().to_string();
        for (from, to, field) in [
            (
                "couplings = [80e6, 80e6]",
                "couplings = [80e6, 0]",
                "couplings",
            ),
            (
                "flux_per_amplitude = 0.25",
                "flux_per_amplitude = 0",
                "flux_per_amplitude",
            ),
            (
                "anharmonicity = -100e6",
                "anharmonicity = 0",
                "anharmonicity of coupler",
            ),
        ] {
            let text = pair.replacen(from, to, 1);
            assert_ne!(text, pair, "{from}");
            assert!(message(text).contains(field), "{field}");
        }
    }

    #[test]
    fn a_coupler_of_more_than_two_or_a_second_on_a_pair_is_refused() {
        let pair = include_str!("../tests/data/pair_chip.toml");
        let message = |text: String| get_chip(&text).unwrap_err().to_string();
        get_chip(pair).unwrap();
        let three = pair.replace(
            "transmons = [\"q0\", \"q1\"]",
            "transmons = [\"q0\", \"q1\", \"q0\"]",
        );
        assert!(message(three).contains("a list of 2 values, not 3"));
        let couplings = pair.replace("couplings = [80e6, 80e6]", "couplings = [80e6, 80e6, 1]");
        assert!(message(couplings).contains("a list of 2 values, not 3"));
        let start = pair.find("[couplers.c01]").unwrap();
        let second = pair[start..].replace("[couplers.c01]", "[couplers.c10]");
        let second = second.replace("[\"q0\", \"q1\"]", "[\"q1\", \"q0\"]");
        assert!(message(format!("{pair}\n{second}")).contains("couple the same transmons"));
    }
}
