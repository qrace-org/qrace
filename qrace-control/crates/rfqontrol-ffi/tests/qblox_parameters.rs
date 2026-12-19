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

//! When each statement of a program starts: as soon as what it is on is free.

//! Tests of the settings of modules and sequencers through the C ABI, on an emulated cluster.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use rfqontrol_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType};
use rfqontrol_ffi::{
    RfqQbloxCluster, RfqStatus, rfq_free_string, rfq_last_error_message, rfq_qblox_close,
    rfq_qblox_connect, rfq_qblox_get_acquisition_channel_map, rfq_qblox_get_channel_map,
    rfq_qblox_get_io_channel_config, rfq_qblox_get_io_channel_scope_data,
    rfq_qblox_get_module_parameter, rfq_qblox_get_scope_config, rfq_qblox_get_sequencer_config,
    rfq_qblox_set_acquisition_channel_map, rfq_qblox_set_channel_map,
    rfq_qblox_set_module_parameter, rfq_qblox_set_reference_source,
    rfq_qblox_update_io_channel_config, rfq_qblox_update_scope_config,
    rfq_qblox_update_sequencer_config,
};
use serde_json::{Value, json};

const TIMEOUT_MS: u32 = 5000;
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
const QTM_SLOT: u32 = 5;
const CHANNEL: u32 = 3;
const SEQUENCER: u32 = 0;

type MapGetter =
    unsafe extern "C" fn(*mut RfqQbloxCluster, u32, u32, *mut *mut c_char) -> RfqStatus;
type MapSetter = unsafe extern "C" fn(*mut RfqQbloxCluster, u32, u32, *const c_char) -> RfqStatus;

/// A connection to an emulated cluster, which is closed when it is dropped.
struct Connection {
    cluster: *mut RfqQbloxCluster,
    _emulator: ClusterEmulator,
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: the handle is open and is closed exactly once.
        unsafe { rfq_qblox_close(self.cluster) };
    }
}

fn connect() -> Connection {
    let emulator = ClusterEmulator::start(&ClusterConfig {
        modules: BTreeMap::from([
            (QCM_SLOT, ModuleType::Qcm),
            (QRM_SLOT, ModuleType::Qrm),
            (QTM_SLOT, ModuleType::Qtm),
        ]),
        ..ClusterConfig::default()
    })
    .unwrap();
    let address = CString::new(emulator.get_address()).unwrap();
    let mut cluster = ptr::null_mut();
    // SAFETY: `address` is a C string and `cluster` is a local the callee may write to.
    let status = unsafe { rfq_qblox_connect(address.as_ptr(), TIMEOUT_MS, &mut cluster) };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    Connection {
        cluster,
        _emulator: emulator,
    }
}

fn get_last_error() -> String {
    // SAFETY: the library returns a valid C string that lives until its next call.
    unsafe { CStr::from_ptr(rfq_last_error_message()) }
        .to_str()
        .unwrap()
        .to_owned()
}

/// Reads and frees a JSON string the library returned.
fn take_json(json: *mut c_char) -> Value {
    assert!(!json.is_null(), "{}", get_last_error());
    // SAFETY: `json` was just returned by the library and is freed exactly once below.
    let value = serde_json::from_str(unsafe { CStr::from_ptr(json) }.to_str().unwrap()).unwrap();
    // SAFETY: as above.
    unsafe { rfq_free_string(json) };
    value
}

fn get_sequencer_config(connection: &Connection, slot: u32) -> Value {
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open and `json` is a local the callee may write to.
    let status =
        unsafe { rfq_qblox_get_sequencer_config(connection.cluster, slot, SEQUENCER, &mut json) };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    take_json(json)
}

fn get_map(connection: &Connection, get: MapGetter, slot: u32) -> (RfqStatus, Option<Value>) {
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open and `json` is a local the callee may write to.
    let status = unsafe { get(connection.cluster, slot, SEQUENCER, &mut json) };
    (status, (!json.is_null()).then(|| take_json(json)))
}

fn set_map(connection: &Connection, set: MapSetter, slot: u32, map: &str) -> RfqStatus {
    let map = CString::new(map).unwrap();
    // SAFETY: the handle is open and `map` is a C string.
    unsafe { set(connection.cluster, slot, SEQUENCER, map.as_ptr()) }
}

fn set_parameter(
    connection: &Connection,
    slot: u32,
    name: &str,
    index: u32,
    value: f64,
) -> RfqStatus {
    let name = CString::new(name).unwrap();
    // SAFETY: the handle is open and `name` is a C string.
    unsafe { rfq_qblox_set_module_parameter(connection.cluster, slot, name.as_ptr(), index, value) }
}

fn get_parameter(connection: &Connection, slot: u32, name: &str, index: u32) -> (RfqStatus, f64) {
    let name = CString::new(name).unwrap();
    let mut value = f64::NAN;
    // SAFETY: the handle is open, `name` is a C string and `value` is a local.
    let status = unsafe {
        rfq_qblox_get_module_parameter(connection.cluster, slot, name.as_ptr(), index, &mut value)
    };
    (status, value)
}

#[test]
fn a_sequencer_configuration_is_updated_in_part() {
    let connection = connect();
    let before = get_sequencer_config(&connection, QCM_SLOT);
    let changes =
        CString::new(r#"{"/seq_proc/sync_en": true, "/awg/0/nco/freq_hz": 50e6}"#).unwrap();

    // SAFETY: the handle is open and `changes` is a C string.
    let status = unsafe {
        rfq_qblox_update_sequencer_config(connection.cluster, QCM_SLOT, SEQUENCER, changes.as_ptr())
    };

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let after = get_sequencer_config(&connection, QCM_SLOT);
    assert_eq!(after["seq_proc"]["sync_en"], json!(true));
    assert_eq!(after["awg"][0]["nco"]["freq_hz"], json!(50e6));
    assert_eq!(after["awg"][0]["gain_path"], before["awg"][0]["gain_path"]);
}

#[test]
fn changes_that_are_not_changes_are_invalid_input() {
    let connection = connect();
    let cases = [
        (
            r#"{"/awg/0/nco/frequency": 1.0}"#,
            "has no setting '/awg/0/nco/frequency'",
        ),
        (
            "[1, 2]",
            "'changes_json' is not an object of settings and their values",
        ),
        (
            "{",
            "'changes_json' is not an object of settings and their values",
        ),
    ];
    for (changes, message) in cases {
        let changes = CString::new(changes).unwrap();

        // SAFETY: the handle is open and `changes` is a C string.
        let status = unsafe {
            rfq_qblox_update_sequencer_config(
                connection.cluster,
                QCM_SLOT,
                SEQUENCER,
                changes.as_ptr(),
            )
        };

        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
        assert!(get_last_error().contains(message), "{}", get_last_error());
    }
    // SAFETY: the handle is open; a null pointer is refused.
    let status = unsafe {
        rfq_qblox_update_sequencer_config(connection.cluster, QCM_SLOT, SEQUENCER, ptr::null())
    };
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
}

#[test]
fn channel_maps_are_set_and_read_back() {
    let connection = connect();

    let status = set_map(
        &connection,
        rfq_qblox_set_channel_map,
        QCM_SLOT,
        "[[0], [1]]",
    );
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let (status, map) = get_map(&connection, rfq_qblox_get_channel_map, QCM_SLOT);
    assert_eq!((status, map), (RfqStatus::RFQ_OK, Some(json!([[0], [1]]))));

    // An empty map disconnects the sequencer.
    let status = set_map(&connection, rfq_qblox_set_channel_map, QCM_SLOT, "[[], []]");
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let (_, map) = get_map(&connection, rfq_qblox_get_channel_map, QCM_SLOT);
    assert_eq!(map, Some(json!([[], []])));

    let set = rfq_qblox_set_acquisition_channel_map;
    assert_eq!(
        set_map(&connection, set, QRM_SLOT, "[[1], [0]]"),
        RfqStatus::RFQ_OK
    );
    let (_, map) = get_map(&connection, rfq_qblox_get_acquisition_channel_map, QRM_SLOT);
    assert_eq!(map, Some(json!([[1], [0]])));
}

#[test]
fn a_channel_map_that_is_not_one_is_invalid_input() {
    let connection = connect();

    for map in ["[[0]]", "{}", "[[0], [-1]]", "[[0], [1]"] {
        let status = set_map(&connection, rfq_qblox_set_channel_map, QCM_SLOT, map);

        assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT, "{map}");
        assert!(
            get_last_error().contains("'map_json' is not two lists"),
            "{}",
            get_last_error()
        );
    }
    // A module that only plays has no inputs to connect.
    let set = rfq_qblox_set_acquisition_channel_map;
    assert_eq!(
        set_map(&connection, set, QCM_SLOT, "[[0], [1]]"),
        RfqStatus::RFQ_INVALID_INPUT
    );
    let (status, map) = get_map(&connection, rfq_qblox_get_acquisition_channel_map, QCM_SLOT);
    assert_eq!((status, map), (RfqStatus::RFQ_INVALID_INPUT, None));
}

#[test]
fn a_module_parameter_is_set_and_read_back() {
    let connection = connect();

    let status = set_parameter(&connection, QCM_SLOT, "dac_offset", 1, 0.25);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert_eq!(
        get_parameter(&connection, QCM_SLOT, "dac_offset", 1),
        (RfqStatus::RFQ_OK, 0.25)
    );
    let status = set_parameter(&connection, QRM_SLOT, "input_gain", 0, 6.0);
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert_eq!(
        get_parameter(&connection, QRM_SLOT, "input_gain", 0),
        (RfqStatus::RFQ_OK, 6.0)
    );
}

#[test]
fn a_module_parameter_that_cannot_be_set_is_invalid_input() {
    let connection = connect();

    let status = set_parameter(&connection, QRM_SLOT, "input_gain", 0, 6.5);
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    let status = set_parameter(&connection, QCM_SLOT, "volume", 0, 1.0);
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(
        get_last_error().contains("a module has no parameter 'volume'; it has output_attenuation,"),
        "{}",
        get_last_error()
    );
    let (status, value) = get_parameter(&connection, QCM_SLOT, "volume", 0);
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(value.is_nan());
    let name = CString::new("dac_offset").unwrap();
    // SAFETY: the handle is open; a null pointer is refused.
    let status = unsafe {
        rfq_qblox_get_module_parameter(
            connection.cluster,
            QCM_SLOT,
            name.as_ptr(),
            0,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(get_last_error().contains("'value'"), "{}", get_last_error());
}

#[test]
fn a_scope_configuration_is_read_and_updated() {
    let connection = connect();
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open and `json` is a local the callee may write to.
    let status = unsafe { rfq_qblox_get_scope_config(connection.cluster, QRM_SLOT, &mut json) };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let before = take_json(json);
    let (pointer, value) = get_first_number(&before, String::new()).unwrap();
    let changes = CString::new(json!({pointer.clone(): value + 1.0}).to_string()).unwrap();

    // SAFETY: the handle is open and `changes` is a C string.
    let status =
        unsafe { rfq_qblox_update_scope_config(connection.cluster, QRM_SLOT, changes.as_ptr()) };

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let mut json = ptr::null_mut();
    // SAFETY: as above.
    let status = unsafe { rfq_qblox_get_scope_config(connection.cluster, QRM_SLOT, &mut json) };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let after = take_json(json);
    assert_eq!(
        after.pointer(&pointer).and_then(Value::as_f64),
        Some(value + 1.0)
    );

    // A module that only plays has no scope.
    let mut json = ptr::null_mut();
    // SAFETY: as above.
    let status = unsafe { rfq_qblox_get_scope_config(connection.cluster, QCM_SLOT, &mut json) };
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(json.is_null());
}

#[test]
fn the_reference_source_is_set() {
    let connection = connect();

    // SAFETY: the handle is open.
    let statuses = unsafe {
        [
            rfq_qblox_set_reference_source(connection.cluster, false),
            rfq_qblox_set_reference_source(connection.cluster, true),
            rfq_qblox_set_reference_source(ptr::null_mut(), true),
        ]
    };

    assert_eq!(
        statuses,
        [
            RfqStatus::RFQ_OK,
            RfqStatus::RFQ_OK,
            RfqStatus::RFQ_INVALID_INPUT
        ]
    );
}

/// The JSON pointer and the value of the first number in a configuration.
#[test]
fn a_channel_of_a_qtm_is_read_and_updated() {
    let connection = connect();
    connection
        ._emulator
        .set_next_scope_data(QTM_SLOT, CHANNEL as usize, json!([0, 1, 1]));
    let changes = CString::new(json!({"out_mode": "high"}).to_string()).unwrap();

    // SAFETY: the handle is open and `changes` is a C string.
    let status = unsafe {
        rfq_qblox_update_io_channel_config(connection.cluster, QTM_SLOT, CHANNEL, changes.as_ptr())
    };

    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open and `json` is a local the callee may write to.
    let status = unsafe {
        rfq_qblox_get_io_channel_config(connection.cluster, QTM_SLOT, CHANNEL, &mut json)
    };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert_eq!(take_json(json)["out_mode"], "high");
    let mut json = ptr::null_mut();
    // SAFETY: as above.
    let status = unsafe {
        rfq_qblox_get_io_channel_scope_data(connection.cluster, QTM_SLOT, CHANNEL, &mut json)
    };
    assert_eq!(status, RfqStatus::RFQ_OK, "{}", get_last_error());
    assert_eq!(take_json(json), json!([0, 1, 1]));

    // Another module has no such channels, a QTM has eight, and a setting must be one it has.
    let unknown = CString::new(json!({"no_such": 1}).to_string()).unwrap();
    for (slot, channel, changes, status) in [
        (QRM_SLOT, CHANNEL, &changes, RfqStatus::RFQ_INVALID_INPUT),
        (QTM_SLOT, 8, &changes, RfqStatus::RFQ_INVALID_INPUT),
        (QTM_SLOT, CHANNEL, &unknown, RfqStatus::RFQ_INVALID_INPUT),
    ] {
        // SAFETY: the handle is open and `changes` is a C string.
        let result = unsafe {
            rfq_qblox_update_io_channel_config(connection.cluster, slot, channel, changes.as_ptr())
        };
        assert_eq!(result, status, "slot {slot}, channel {channel}");
    }
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open; a null `json` is refused.
    let status = unsafe {
        rfq_qblox_get_io_channel_scope_data(connection.cluster, QRM_SLOT, CHANNEL, &mut json)
    };
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert!(json.is_null());
    // SAFETY: as above.
    let status = unsafe {
        rfq_qblox_get_io_channel_config(connection.cluster, QTM_SLOT, CHANNEL, ptr::null_mut())
    };
    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
}

fn get_first_number(value: &Value, pointer: String) -> Option<(String, f64)> {
    match value {
        Value::Number(number) => Some((pointer, number.as_f64()?)),
        Value::Object(fields) => fields
            .iter()
            .find_map(|(key, field)| get_first_number(field, format!("{pointer}/{key}"))),
        Value::Array(items) => items
            .iter()
            .enumerate()
            .find_map(|(index, item)| get_first_number(item, format!("{pointer}/{index}"))),
        _ => None,
    }
}
