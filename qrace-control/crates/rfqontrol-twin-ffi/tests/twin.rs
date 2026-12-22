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
use rfqontrol_twin_ffi::{
    RFQ_TWIN_FORMAT_JSON, RFQ_TWIN_FORMAT_TOML, RfqTwin, RfqTwinStatus, rfq_twin_check_chip,
    rfq_twin_check_wiring, rfq_twin_free_string, rfq_twin_get_addresses,
    rfq_twin_last_error_message, rfq_twin_read_chip, rfq_twin_read_wiring, rfq_twin_start,
    rfq_twin_stop,
};
use serde_json::Value;

const CHIP: &str = include_str!("../../rfqontrol-twin/tests/data/pair_chip.toml");
const WIRING: &str = include_str!("../../rfqontrol-twin/tests/data/pair_wiring.toml");
const TIMEOUT: Duration = Duration::from_secs(5);

fn get_last_error() -> String {
    // SAFETY: the library returns a zero-terminated string it owns, never null.
    unsafe { CStr::from_ptr(rfq_twin_last_error_message()) }
        .to_string_lossy()
        .into_owned()
}

fn start(chip: &str, wiring: &str, options: Option<&str>) -> (RfqTwinStatus, *mut RfqTwin) {
    let chip = CString::new(chip).unwrap();
    let wiring = CString::new(wiring).unwrap();
    let options = options.map(|options| CString::new(options).unwrap());
    let options = options
        .as_ref()
        .map_or(ptr::null(), |options| options.as_ptr());
    let mut twin = ptr::null_mut();
    // SAFETY: each string is a C string, and `twin` a local the callee may write to.
    let status = unsafe { rfq_twin_start(chip.as_ptr(), wiring.as_ptr(), options, &mut twin) };
    (status, twin)
}

fn get_addresses(twin: *const RfqTwin) -> Value {
    let mut json: *mut c_char = ptr::null_mut();
    // SAFETY: `twin` is running, and `json` a local the callee may write to.
    let status = unsafe { rfq_twin_get_addresses(twin, &mut json) };
    assert_eq!(status, RfqTwinStatus::RFQ_TWIN_OK, "{}", get_last_error());
    // SAFETY: the library returned a zero-terminated string, freed once below.
    let text = unsafe { CStr::from_ptr(json) }.to_str().unwrap().to_owned();
    // SAFETY: as above.
    unsafe { rfq_twin_free_string(json) };
    serde_json::from_str(&text).unwrap()
}

#[test]
fn a_twin_is_started_read_and_stopped() {
    let (status, twin) = start(CHIP, WIRING, Some(r#"{"seed": 7}"#));
    assert_eq!(status, RfqTwinStatus::RFQ_TWIN_OK, "{}", get_last_error());

    let addresses = get_addresses(twin);
    let address = addresses["cluster"].as_str().unwrap().to_owned();
    let cluster = Cluster::connect(&address, TIMEOUT).unwrap();
    let modules = cluster.get_modules();
    assert_eq!(modules.keys().copied().collect::<Vec<_>>(), [2, 4, 6]);
    assert!(modules[&4].is_rf);
    let rack = addresses["racks"]["spi"].as_str().unwrap();
    SpiRack::connect(rack, TIMEOUT).unwrap();
    drop(cluster);

    // SAFETY: `twin` is running and not used again.
    unsafe { rfq_twin_stop(twin) };
    assert!(Cluster::connect(&address, TIMEOUT).is_err());
}

#[test]
fn a_twin_that_is_refused_gives_a_status_a_message_and_no_handle() {
    let cases = [
        (
            CHIP.replace("t1 =", "tone ="),
            WIRING.to_owned(),
            None,
            "the chip: ",
        ),
        (
            CHIP.to_owned(),
            WIRING.to_owned(),
            Some(r#"{"modules": {"4": "qcm"}}"#),
            "slot 4",
        ),
        (
            CHIP.to_owned(),
            WIRING.to_owned(),
            Some(r#"{"format": "ini"}"#),
            "none of json",
        ),
        (
            CHIP.to_owned(),
            WIRING.to_owned(),
            Some(r#"{"sed": 7}"#),
            "unknown field",
        ),
        (
            CHIP.to_owned(),
            WIRING.to_owned(),
            Some("["),
            "not those of a twin",
        ),
    ];
    for (chip, wiring, options, expected) in cases {
        let (status, twin) = start(&chip, &wiring, options);
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT, "{expected}");
        assert!(twin.is_null());
        let message = get_last_error();
        assert!(message.contains(expected), "{message:?} lacks {expected:?}");
    }
}

#[test]
fn null_pointers_are_invalid_input_not_a_crash() {
    let chip = CString::new(CHIP).unwrap();
    let mut twin = ptr::null_mut();
    let mut json = ptr::null_mut();
    // SAFETY: every pointer is null or valid for its call.
    unsafe {
        let status = rfq_twin_start(chip.as_ptr(), ptr::null(), ptr::null(), &mut twin);
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        assert!(get_last_error().contains("'wiring' is null"));
        let status = rfq_twin_start(chip.as_ptr(), chip.as_ptr(), ptr::null(), ptr::null_mut());
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        let status = rfq_twin_get_addresses(ptr::null(), &mut json);
        assert_eq!(status, RfqTwinStatus::RFQ_TWIN_INVALID_INPUT);
        rfq_twin_stop(ptr::null_mut());
        rfq_twin_free_string(ptr::null_mut());
    }
}

fn read(
    read: unsafe extern "C" fn(*const c_char, i32, *mut *mut c_char) -> RfqTwinStatus,
    text: &str,
    format: i32,
) -> Result<Value, String> {
    let text = CString::new(text).unwrap();
    let mut json: *mut c_char = ptr::null_mut();
    // SAFETY: `text` is a C string, and `json` a local the callee may write to.
    let status = unsafe { read(text.as_ptr(), format, &mut json) };
    if status != RfqTwinStatus::RFQ_TWIN_OK {
        assert!(json.is_null());
        return Err(get_last_error());
    }
    // SAFETY: the library returned a zero-terminated string, freed once below.
    let text = unsafe { CStr::from_ptr(json) }.to_str().unwrap().to_owned();
    // SAFETY: as above.
    unsafe { rfq_twin_free_string(json) };
    Ok(serde_json::from_str(&text).unwrap())
}

fn check(
    check: unsafe extern "C" fn(*const c_char) -> RfqTwinStatus,
    json: &str,
) -> Result<(), String> {
    let json = CString::new(json).unwrap();
    // SAFETY: `json` is a C string.
    match unsafe { check(json.as_ptr()) } {
        RfqTwinStatus::RFQ_TWIN_OK => Ok(()),
        _ => Err(get_last_error()),
    }
}

#[test]
fn a_chip_and_a_wiring_are_read_as_json_with_every_attribute_and_checked() {
    let chip = read(rfq_twin_read_chip, CHIP, RFQ_TWIN_FORMAT_TOML).unwrap();
    assert_eq!(chip["flux_phase_bins"], Value::Null);
    assert_eq!(chip["transmons"]["q0"]["phase_direction"], "behind");
    let coupler = chip["couplers"]
        .as_object()
        .unwrap()
        .values()
        .next()
        .unwrap();
    assert_eq!(coupler["asymmetry"], 0.0);
    let wiring = read(rfq_twin_read_wiring, WIRING, RFQ_TWIN_FORMAT_TOML).unwrap();
    assert_eq!(wiring["feedlines"][0]["delay"], 100);
    assert_eq!(wiring["feedlines"][0]["source"]["gain"], 0.0);

    // What was read is what is checked, and reads again as itself.
    check(rfq_twin_check_chip, &chip.to_string()).unwrap();
    check(rfq_twin_check_wiring, &wiring.to_string()).unwrap();
    let again = read(rfq_twin_read_chip, &chip.to_string(), RFQ_TWIN_FORMAT_JSON).unwrap();
    assert_eq!(again, chip);
}

#[test]
fn a_chip_or_a_wiring_that_is_wrong_is_refused_where_it_is_read_or_checked() {
    let chip = read(rfq_twin_read_chip, CHIP, RFQ_TWIN_FORMAT_TOML).unwrap();
    let mut misspelled = chip.clone();
    misspelled["transmons"]["q0"]["frequncy"] = 1.into();
    assert!(
        check(rfq_twin_check_chip, &misspelled.to_string())
            .unwrap_err()
            .contains("unknown field")
    );
    let mut typed = chip.clone();
    typed["transmons"]["q0"]["t1"] = "60e-6".into();
    assert!(check(rfq_twin_check_chip, &typed.to_string()).is_err());
    let mut ranged = chip;
    ranged["flux_phase_bins"] = 3.into();
    assert!(
        check(rfq_twin_check_chip, &ranged.to_string())
            .unwrap_err()
            .contains("flux_phase_bins")
    );
    assert!(
        check(
            rfq_twin_check_wiring,
            r#"{"drives": {}, "feedlines": [], "tone": 1}"#
        )
        .unwrap_err()
        .contains("unknown field")
    );
    assert!(
        read(rfq_twin_read_chip, CHIP, 7)
            .unwrap_err()
            .contains("the format is 7")
    );
    assert!(read(rfq_twin_read_chip, "noise_seed = -1", RFQ_TWIN_FORMAT_TOML).is_err());
    assert!(
        read(rfq_twin_read_wiring, "drives = {}\nfeedlines = [{transmons = [], source = {component = 'c', slot = 1, index = 0}, sink = {component = 'c', slot = 1, index = 0}}]", RFQ_TWIN_FORMAT_TOML)
            .unwrap_err()
            .contains("at least one transmon")
    );
}
