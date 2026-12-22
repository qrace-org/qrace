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

//! A twin started, read and stopped through the C ABI, as another language does.

use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::time::Duration;

use rfqontrol::qblox::Cluster;
use rfqontrol::spirack::SpiRack;
use rfqontrol_twin_ffi::*;
use serde_json::Value;

const CHIP: &str = include_str!("../../rfqontrol-twin/tests/data/pair_chip.toml");
const WIRING: &str = include_str!("../../rfqontrol-twin/tests/data/pair_wiring.toml");
const TIMEOUT: Duration = Duration::from_secs(5);
const TOML: RfqFormat = RfqFormat::RFQ_FORMAT_TOML;
const JSON: RfqFormat = RfqFormat::RFQ_FORMAT_JSON;

fn get_last_error() -> String {
    // SAFETY: the library returns a zero-terminated string it owns, never null.
    unsafe { CStr::from_ptr(rfq_twin_last_error_message()) }
        .to_string_lossy()
        .into_owned()
}

/// Reads and frees a JSON string the library returned.
fn take_json(json: *mut c_char) -> Value {
    assert!(!json.is_null());
    // SAFETY: the library returned a zero-terminated string, freed once below.
    let text = unsafe { CStr::from_ptr(json) }.to_str().unwrap().to_owned();
    // SAFETY: as above.
    unsafe { rfq_twin_free_string(json) };
    serde_json::from_str(&text).unwrap()
}

/// A chip read by the library, freed when dropped.
#[derive(Debug)]
struct Chip(*mut RfqTwinChip);

impl Drop for Chip {
    fn drop(&mut self) {
        // SAFETY: the handle came from the library and is freed once.
        unsafe { rfq_twin_chip_free(self.0) };
    }
}

impl Chip {
    fn to_json(&self) -> Value {
        let mut json = ptr::null_mut();
        // SAFETY: the handle is live, and `json` can be written to.
        let status = unsafe { rfq_twin_chip_to_json(self.0, &mut json) };
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_OK, "{}", get_last_error());
        take_json(json)
    }
}

/// A wiring read by the library, freed when dropped.
#[derive(Debug)]
struct Wiring(*mut RfqTwinWiring);

impl Drop for Wiring {
    fn drop(&mut self) {
        // SAFETY: the handle came from the library and is freed once.
        unsafe { rfq_twin_wiring_free(self.0) };
    }
}

impl Wiring {
    fn to_json(&self) -> Value {
        let mut json = ptr::null_mut();
        // SAFETY: the handle is live, and `json` can be written to.
        let status = unsafe { rfq_twin_wiring_to_json(self.0, &mut json) };
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_OK, "{}", get_last_error());
        take_json(json)
    }
}

type Reader<H> = unsafe extern "C" fn(*const c_char, RfqFormat, *mut *mut H) -> RfqTwinStatus;

/// Reads text with a reader of the library: its handle, or the message of its failure, which
/// leaves none.
fn read<H>(reader: Reader<H>, text: &str, format: RfqFormat) -> Result<*mut H, String> {
    let text = CString::new(text).unwrap();
    let mut handle = ptr::dangling_mut();
    // SAFETY: `text` is a C string, and `handle` a local the callee may write to.
    let status = unsafe { reader(text.as_ptr(), format, &mut handle) };
    if status == RfqTwinStatus::RFQ_TWIN_OK {
        assert!(!handle.is_null());
        Ok(handle)
    } else {
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        assert!(handle.is_null());
        Err(get_last_error())
    }
}

fn read_chip(text: &str, format: RfqFormat) -> Result<Chip, String> {
    read(rfq_twin_chip_read, text, format).map(Chip)
}

fn read_wiring(text: &str, format: RfqFormat) -> Result<Wiring, String> {
    read(rfq_twin_wiring_read, text, format).map(Wiring)
}

fn start(
    chip: &Chip,
    wiring: &Wiring,
    options: Option<&RfqTwinOptions>,
) -> (RfqTwinStatus, *mut RfqTwin) {
    let options = options.map_or(ptr::null(), ptr::from_ref);
    let mut twin = ptr::dangling_mut();
    // SAFETY: the handles are live, `options` null or valid, and `twin` a local the callee may
    // write to.
    let status = unsafe { rfq_twin_start(chip.0, wiring.0, options, &mut twin) };
    (status, twin)
}

fn get_options() -> RfqTwinOptions {
    RfqTwinOptions {
        cluster: ptr::null(),
        port: 0,
        seed: ptr::null(),
        modules: ptr::null(),
        module_count: 0,
        idn: ptr::null(),
    }
}

fn get_addresses(twin: *const RfqTwin) -> Value {
    let mut json: *mut c_char = ptr::null_mut();
    // SAFETY: `twin` is running, and `json` a local the callee may write to.
    let status = unsafe { rfq_twin_get_addresses(twin, &mut json) };
    assert_eq!(status, RfqTwinStatus::RFQ_TWIN_OK, "{}", get_last_error());
    take_json(json)
}

#[test]
fn a_twin_is_started_read_and_stopped() {
    let (chip, wiring) = (
        read_chip(CHIP, TOML).unwrap(),
        read_wiring(WIRING, TOML).unwrap(),
    );
    let seed = 7;
    let qcm = [RfqTwinModule {
        slot: 6,
        module_type: RfqTwinModuleType::RFQ_TWIN_QCM,
    }];
    let options = RfqTwinOptions {
        seed: &seed,
        modules: qcm.as_ptr(),
        module_count: qcm.len(),
        ..get_options()
    };
    let (status, twin) = start(&chip, &wiring, Some(&options));
    assert_eq!(status, RfqTwinStatus::RFQ_TWIN_OK, "{}", get_last_error());
    // The twin keeps copies: what it was started from may be freed.
    drop((chip, wiring));

    let addresses = get_addresses(twin);
    let address = addresses["cluster"].as_str().unwrap().to_owned();
    let cluster = Cluster::connect(&address, TIMEOUT).unwrap();
    let modules = cluster.get_modules();
    assert_eq!(modules.keys().copied().collect::<Vec<_>>(), [2, 4, 6]);
    assert!(modules[&4].is_rf);
    assert!(!modules[&6].is_rf);
    let rack = addresses["racks"]["spi"].as_str().unwrap();
    SpiRack::connect(rack, TIMEOUT).unwrap();
    drop(cluster);

    // SAFETY: `twin` is running and not used again.
    unsafe { rfq_twin_stop(twin) };
    assert!(Cluster::connect(&address, TIMEOUT).is_err());
}

#[test]
fn a_twin_that_is_refused_gives_a_status_a_message_and_no_handle() {
    let (chip, wiring) = (
        read_chip(CHIP, TOML).unwrap(),
        read_wiring(WIRING, TOML).unwrap(),
    );
    let qcm = [RfqTwinModule {
        slot: 4,
        module_type: RfqTwinModuleType::RFQ_TWIN_QCM,
    }];
    let twice = [
        qcm[0],
        RfqTwinModule {
            slot: 4,
            module_type: RfqTwinModuleType::RFQ_TWIN_QRM,
        },
    ];
    let cluster = CString::new("other").unwrap();
    let idn = CString::new("a\nb").unwrap();
    let cases = [
        (
            RfqTwinOptions {
                modules: qcm.as_ptr(),
                module_count: 1,
                ..get_options()
            },
            "slot 4",
        ),
        (
            RfqTwinOptions {
                modules: twice.as_ptr(),
                module_count: 2,
                ..get_options()
            },
            "slot 4 is given two modules",
        ),
        (
            RfqTwinOptions {
                module_count: 1,
                ..get_options()
            },
            "'modules' is null",
        ),
        (
            RfqTwinOptions {
                cluster: cluster.as_ptr(),
                ..get_options()
            },
            "other",
        ),
        (
            RfqTwinOptions {
                idn: idn.as_ptr(),
                ..get_options()
            },
            "control character",
        ),
    ];
    for (options, expected) in cases {
        let (status, twin) = start(&chip, &wiring, Some(&options));

        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT, "{expected}");
        assert!(twin.is_null());
        let message = get_last_error();
        assert!(message.starts_with("invalid input: "), "{message:?}");
        assert!(message.contains(expected), "{message:?} lacks {expected:?}");
    }
    // A chip and a wiring that are each right may not fit each other.
    let mut lonely = chip.to_json();
    lonely["transmons"].as_object_mut().unwrap().remove("q1");
    lonely["resonators"].as_object_mut().unwrap().remove("q1");
    lonely["couplers"] = Value::Object(Default::default());
    let lonely = read_chip(&lonely.to_string(), JSON).unwrap();
    let (status, twin) = start(&lonely, &wiring, None);
    assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
    assert!(twin.is_null());
    assert!(
        get_last_error().contains("which the chip lacks"),
        "{}",
        get_last_error()
    );
}

#[test]
fn null_pointers_are_invalid_input_not_a_crash() {
    let chip = read_chip(CHIP, TOML).unwrap();
    let mut twin = ptr::dangling_mut();
    let mut json = ptr::null_mut();
    // SAFETY: every pointer is null or valid for its call.
    unsafe {
        let status = rfq_twin_start(chip.0, ptr::null(), ptr::null(), &mut twin);
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        assert!(twin.is_null());
        assert!(get_last_error().contains("'wiring' is null"));
        let status = rfq_twin_start(chip.0, ptr::null(), ptr::null(), ptr::null_mut());
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        let status = rfq_twin_get_addresses(ptr::null(), &mut json);
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        let status = rfq_twin_chip_to_json(ptr::null(), &mut json);
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        let status = rfq_twin_chip_read(ptr::null(), TOML, &mut ptr::null_mut());
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        rfq_twin_stop(ptr::null_mut());
        rfq_twin_chip_free(ptr::null_mut());
        rfq_twin_wiring_free(ptr::null_mut());
        rfq_twin_free_string(ptr::null_mut());
    }
}

#[test]
fn a_chip_and_a_wiring_are_written_as_json_with_every_attribute() {
    let chip = read_chip(CHIP, TOML).unwrap().to_json();
    assert_eq!(chip["flux_phase_bins"], Value::Null);
    assert_eq!(chip["transmons"]["q0"]["phase_direction"], "behind");
    let coupler = chip["couplers"]
        .as_object()
        .unwrap()
        .values()
        .next()
        .unwrap();
    assert_eq!(coupler["asymmetry"], 0.0);
    let wiring = read_wiring(WIRING, TOML).unwrap().to_json();
    assert_eq!(wiring["feedlines"][0]["delay"], 100);
    assert_eq!(wiring["feedlines"][0]["source"]["gain"], 0.0);

    // What was written reads again as itself.
    assert_eq!(read_chip(&chip.to_string(), JSON).unwrap().to_json(), chip);
    assert_eq!(
        read_wiring(&wiring.to_string(), JSON).unwrap().to_json(),
        wiring
    );
}

#[test]
fn a_chip_or_a_wiring_that_is_wrong_is_never_read() {
    let chip = read_chip(CHIP, TOML).unwrap().to_json();
    let refused = |chip: &Value| read_chip(&chip.to_string(), JSON).err().unwrap();
    let mut misspelled = chip.clone();
    misspelled["transmons"]["q0"]["frequncy"] = 1.into();
    assert!(refused(&misspelled).contains("unknown field"));
    let mut typed = chip.clone();
    typed["transmons"]["q0"]["t1"] = "60e-6".into();
    assert!(refused(&typed).contains("invalid type"));
    let mut ranged = chip.clone();
    ranged["flux_phase_bins"] = 3.into();
    assert!(refused(&ranged).contains("flux_phase_bins"));
    // A value that is 0 because it was left out is refused, not taken.
    let mut unset = chip;
    unset["resonators"]["q0"]["dispersive_shift"] = 0.into();
    assert!(refused(&unset).contains("dispersive_shift"));

    let message = read_wiring(r#"{"drives": {}, "feedlines": [], "tone": 1}"#, JSON)
        .err()
        .unwrap();
    assert!(message.starts_with("invalid input: "), "{message}");
    assert!(message.contains("unknown field"), "{message}");
    assert!(read_chip("noise_seed = -1", TOML).is_err());
    assert!(
        read_wiring("drives = {}\nfeedlines = [{transmons = [], source = {component = 'c', slot = 1, index = 0}, sink = {component = 'c', slot = 1, index = 0}}]", TOML)
            .unwrap_err()
            .contains("at least one transmon")
    );
    assert!(
        read_wiring(
            "drives = {q0 = {component = 'cluster', slot = 0, index = 0}}\nfeedlines = []",
            TOML
        )
        .unwrap_err()
        .contains("slot 0")
    );
    assert!(read_chip("{", RfqFormat::RFQ_FORMAT_YAML).is_err());
}
