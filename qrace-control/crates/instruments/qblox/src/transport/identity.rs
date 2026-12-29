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

//! What a cluster says it is, and whether qrace-control can drive it.

use std::collections::BTreeMap;

use qrace_control_error::{Error, ErrorKind, Result};
use serde::Serialize;
use serde_json::Value;

const SUPPORTED_MANUFACTURER: &str = "qblox";
const SUPPORTED_MODEL: &str = "cluster_mm";
/// SCPI versions 0.x and 1.x share the commands qrace-control sends; later ones are unknown.
const HIGHEST_SCPI_MAJOR: u32 = 1;
/// Firmware from before SCPI versions were reported speaks this one.
const LEGACY_SCPI_VERSION: ScpiVersion = ScpiVersion { major: 0, minor: 1 };
const FIRMWARE_VERSION_KEYS: [&str; 2] = ["swVersionFull", "swVersion"];
const SCPI_VERSION_KEY: &str = "swSCPIVersion";
const ACQUIRING_MODEL: &str = "cluster_qrm";
const PLAYING_MODELS: [&str; 2] = ["cluster_qcm", "cluster_qrm"];
const TIMETAG_MODEL: &str = "cluster_qtm";

/// A cluster's answer to `*IDN?`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Identity {
    pub manufacturer: String,
    pub model: String,
    pub serial: Option<String>,
    pub firmware_version: Option<String>,
    pub scpi_version: ScpiVersion,
}

/// The version of the SCPI command set a cluster's firmware speaks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ScpiVersion {
    pub major: u32,
    pub minor: u32,
}

/// A module in one of a cluster's slots.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Module {
    pub slot: u32,
    /// As the cluster names it, e.g. `cluster_qcm`.
    pub model: String,
    pub is_rf: bool,
}

/// Whether sequencers of `module` play waveforms.
pub fn has_waveforms(module: &Module) -> bool {
    PLAYING_MODELS.contains(&module.model.as_str())
}

/// Whether `module` is a QTM: its sequencers set digital outputs and time the triggers on
/// digital inputs, and hold acquisitions but no waveforms or weights.
pub fn is_timetag(module: &Module) -> bool {
    module.model == TIMETAG_MODEL
}

/// Whether sequencers of `module` acquire, and so hold weights and acquisitions.
pub fn has_acquisitions(module: &Module) -> bool {
    module.model == ACQUIRING_MODEL
}

/// Reads an `*IDN?` answer: `manufacturer,model[,serial[,os]],key=value key=value ...`.
pub(crate) fn parse_identity(idn: &str) -> Result<Identity> {
    let fields: Vec<&str> = idn.split(',').map(str::trim).collect();
    if fields.len() < 3 {
        return Err(Error::new(
            ErrorKind::Protocol,
            format!("'{idn}' is not an instrument identity"),
        ));
    }
    let build = get_build_data(fields[fields.len() - 1]);

    Ok(Identity {
        manufacturer: fields[0].to_owned(),
        model: fields[1].to_owned(),
        serial: (fields.len() > 3).then(|| fields[2].to_owned()),
        firmware_version: get_firmware_version(&build),
        scpi_version: get_scpi_version(&build)?,
    })
}

pub(crate) fn check_is_supported(identity: &Identity) -> Result<()> {
    if !identity
        .manufacturer
        .eq_ignore_ascii_case(SUPPORTED_MANUFACTURER)
    {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "instruments made by '{}' are not supported",
                identity.manufacturer
            ),
        ));
    }
    if get_normalized_model(&identity.model) != SUPPORTED_MODEL {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!("the instrument is a '{}', not a cluster", identity.model),
        ));
    }
    if identity.scpi_version.major > HIGHEST_SCPI_MAJOR {
        return Err(Error::new(
            ErrorKind::Unsupported,
            format!(
                "the cluster speaks SCPI version {}.{}; versions up to {HIGHEST_SCPI_MAJOR}.x are supported",
                identity.scpi_version.major, identity.scpi_version.minor
            ),
        ));
    }
    Ok(())
}

/// Reads the modules out of a `*DESCribe?` answer, by slot.
pub(crate) fn parse_modules(description: &[u8]) -> Result<BTreeMap<u32, Module>> {
    let description: Value = serde_json::from_slice(description).map_err(|error| {
        Error::new(
            ErrorKind::Protocol,
            format!("the cluster's description is not JSON: {error}"),
        )
    })?;
    let Some(modules) = description.get("modules").and_then(Value::as_object) else {
        return Ok(BTreeMap::new());
    };

    let mut parsed = BTreeMap::new();
    for (slot, module) in modules {
        let module = parse_module(slot, module)?;
        parsed.insert(module.slot, module);
    }
    Ok(parsed)
}

fn get_build_data(field: &str) -> BTreeMap<&str, &str> {
    field
        .split_whitespace()
        .filter_map(|pair| pair.split_once('='))
        .collect()
}

/// The firmware's version, under the first of its keys that is there.
fn get_firmware_version(build: &BTreeMap<&str, &str>) -> Option<String> {
    for key in FIRMWARE_VERSION_KEYS {
        if let Some(version) = build.get(key) {
            return Some((*version).to_owned());
        }
    }
    None
}

fn get_scpi_version(build: &BTreeMap<&str, &str>) -> Result<ScpiVersion> {
    let Some(version) = build.get(SCPI_VERSION_KEY) else {
        return Ok(LEGACY_SCPI_VERSION);
    };
    let Some(scpi_version) = parse_scpi_version(version) else {
        return Err(Error::new(
            ErrorKind::Protocol,
            format!("'{version}' is not a SCPI version"),
        ));
    };
    Ok(scpi_version)
}

/// Reads `major.minor`, or `None` for anything else.
fn parse_scpi_version(version: &str) -> Option<ScpiVersion> {
    // Each `?` returns `None` from the function if there is nothing to unwrap.
    let (major, minor) = version.split_once('.')?;
    Some(ScpiVersion {
        major: major.parse().ok()?,
        minor: minor.parse().ok()?,
    })
}

fn get_normalized_model(model: &str) -> String {
    model.to_ascii_lowercase().replace([' ', '-'], "_")
}

fn parse_module(slot: &str, module: &Value) -> Result<Module> {
    let slot = slot.parse().map_err(|_| {
        Error::new(
            ErrorKind::Protocol,
            format!("'{slot}' is not a slot number"),
        )
    })?;
    Ok(Module {
        slot,
        model: module
            .get("model")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned(),
        is_rf: module
            .get("is_rf")
            .and_then(Value::as_bool)
            .unwrap_or(false),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDN: &str = "Qblox,Cluster MM,00015_2320_004,fwVersion=0.9.0 fwBuild=28/02/2023-14:01:28 \
        fwHash=0xC2F3DE44 fwDirty=0 swVersion=1.2.0 swVersionFull=1.2.0-rc1 swSCPIVersion=1.2";
    const LEGACY_IDN: &str = "Qblox,Cluster MM,00015_2320_004,fwVersion=0.4.0 swVersion=0.4.0";

    #[test]
    fn identity_is_read_from_idn() {
        let identity = parse_identity(IDN).unwrap();

        assert_eq!(identity.manufacturer, "Qblox");
        assert_eq!(identity.model, "Cluster MM");
        assert_eq!(identity.serial.as_deref(), Some("00015_2320_004"));
        assert_eq!(identity.firmware_version.as_deref(), Some("1.2.0-rc1"));
        assert_eq!(identity.scpi_version, ScpiVersion { major: 1, minor: 2 });
    }

    #[test]
    fn identity_with_an_os_field_keeps_its_build_data() {
        let idn =
            "Qblox,Cluster MM,00000_000_000,osVersion=0.0.0, swVersion=0.0.0 swSCPIVersion=1.0";

        let identity = parse_identity(idn).unwrap();

        assert_eq!(identity.firmware_version.as_deref(), Some("0.0.0"));
        assert_eq!(identity.scpi_version, ScpiVersion { major: 1, minor: 0 });
    }

    #[test]
    fn identity_without_a_scpi_version_is_legacy() {
        let identity = parse_identity(LEGACY_IDN).unwrap();

        assert_eq!(identity.scpi_version, LEGACY_SCPI_VERSION);
    }

    #[test]
    fn identity_with_too_few_fields_is_a_protocol_error() {
        let error = parse_identity("0").unwrap_err();

        assert_eq!(error.kind, ErrorKind::Protocol);
    }

    #[test]
    fn a_qblox_cluster_on_scpi_1_is_supported() {
        let identity = parse_identity(IDN).unwrap();

        assert_eq!(check_is_supported(&identity), Ok(()));
    }

    #[test]
    fn another_manufacturer_is_unsupported() {
        let identity = parse_identity(&IDN.replace("Qblox", "Acme")).unwrap();

        assert_eq!(
            check_is_supported(&identity).unwrap_err().kind,
            ErrorKind::Unsupported
        );
    }

    #[test]
    fn a_qblox_instrument_that_is_not_a_cluster_is_unsupported() {
        let identity = parse_identity(&IDN.replace("Cluster MM", "Pulsar QCM")).unwrap();

        assert_eq!(
            check_is_supported(&identity).unwrap_err().kind,
            ErrorKind::Unsupported
        );
    }

    #[test]
    fn scpi_2_is_unsupported() {
        let identity =
            parse_identity(&IDN.replace("swSCPIVersion=1.2", "swSCPIVersion=2.0")).unwrap();

        assert_eq!(
            check_is_supported(&identity).unwrap_err().kind,
            ErrorKind::Unsupported
        );
    }

    #[test]
    fn modules_are_read_by_slot() {
        let description = br#"{"modules": {
            "2": {"model": "cluster_qcm", "is_rf": false},
            "10": {"model": "cluster_qrm", "is_rf": true}
        }}"#;

        let modules = parse_modules(description).unwrap();

        assert_eq!(modules.keys().copied().collect::<Vec<_>>(), [2, 10]);
        assert_eq!(modules[&10].model, "cluster_qrm");
        assert!(modules[&10].is_rf);
        assert!(has_waveforms(&modules[&2]) && !has_acquisitions(&modules[&2]));
        assert!(has_waveforms(&modules[&10]) && has_acquisitions(&modules[&10]));
    }

    #[test]
    fn a_description_without_modules_has_none() {
        assert!(parse_modules(b"{}").unwrap().is_empty());
    }
}
