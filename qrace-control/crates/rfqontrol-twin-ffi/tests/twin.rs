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
    RfqTwin, RfqTwinStatus, rfq_twin_free_string, rfq_twin_get_addresses,
    rfq_twin_last_error_message, rfq_twin_start, rfq_twin_stop,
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
