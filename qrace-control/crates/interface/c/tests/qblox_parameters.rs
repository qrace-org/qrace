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

//! When each statement of a program starts: as soon as what it is on is free.

//! Tests of the settings of modules and sequencers through the C ABI, on an emulated cluster.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use qrace_control_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType};
use qrace_control_ffi::{
    QraceControlChannelMap, QraceControlChannels, QraceControlModuleParameter,
    QraceControlQbloxCluster, QraceControlStatus, qrace_control_channels_free,
    qrace_control_channels_get, qrace_control_free_string, qrace_control_last_error_message,
    qrace_control_qblox_close, qrace_control_qblox_connect,
    qrace_control_qblox_get_acquisition_channel_map, qrace_control_qblox_get_channel_map,
    qrace_control_qblox_get_io_channel_config, qrace_control_qblox_get_io_channel_scope_data,
    qrace_control_qblox_get_module_parameter, qrace_control_qblox_get_scope_config,
    qrace_control_qblox_get_sequencer_config, qrace_control_qblox_set_acquisition_channel_map,
    qrace_control_qblox_set_channel_map, qrace_control_qblox_set_module_parameter,
    qrace_control_qblox_set_reference_source, qrace_control_qblox_update_io_channel_config,
    qrace_control_qblox_update_scope_config, qrace_control_qblox_update_sequencer_config,
};
use serde_json::{Value, json};

const TIMEOUT_MS: u32 = 5000;
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
const QTM_SLOT: u32 = 5;
const EMPTY_SLOT: u32 = 9;
const CHANNEL: u32 = 3;
const SEQUENCER: u32 = 0;

type MapGetter = unsafe extern "C" fn(
    *mut QraceControlQbloxCluster,
    u32,
    u32,
    *mut *mut QraceControlChannels,
) -> QraceControlStatus;
type MapSetter = unsafe extern "C" fn(
    *mut QraceControlQbloxCluster,
    u32,
    u32,
    *const QraceControlChannelMap,
) -> QraceControlStatus;

/// A connection to an emulated cluster, which is closed when it is dropped.
struct Connection {
    cluster: *mut QraceControlQbloxCluster,
    _emulator: ClusterEmulator,
}

impl Drop for Connection {
    fn drop(&mut self) {
        // SAFETY: the handle is open and is closed exactly once.
        unsafe { qrace_control_qblox_close(self.cluster) };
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
    let status = unsafe { qrace_control_qblox_connect(address.as_ptr(), TIMEOUT_MS, &mut cluster) };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    Connection {
        cluster,
        _emulator: emulator,
    }
}

fn get_last_error() -> String {
    // SAFETY: the library returns a valid C string that lives until its next call.
    unsafe { CStr::from_ptr(qrace_control_last_error_message()) }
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
    unsafe { qrace_control_free_string(json) };
    value
}

fn get_sequencer_config(connection: &Connection, slot: u32) -> Value {
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open and `json` is a local the callee may write to.
    let status = unsafe {
        qrace_control_qblox_get_sequencer_config(connection.cluster, slot, SEQUENCER, &mut json)
    };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    take_json(json)
}

fn get_map(
    connection: &Connection,
    get: MapGetter,
    slot: u32,
) -> (QraceControlStatus, Option<[Vec<u32>; 2]>) {
    let mut channels = ptr::null_mut();
    // SAFETY: the handle is open and `channels` is a local the callee may write to.
    let status = unsafe { get(connection.cluster, slot, SEQUENCER, &mut channels) };
    if channels.is_null() {
        return (status, None);
    }
    let mut map = QraceControlChannelMap {
        path0: ptr::null(),
        path0_length: 0,
        path1: ptr::null(),
        path1_length: 0,
    };
    // SAFETY: the handle of channels is live until freed below, and its arrays have their
    // lengths; a null one has none.
    let paths = unsafe {
        assert_eq!(
            qrace_control_channels_get(channels, &mut map),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        let read = |start: *const u32, length| match length {
            0 => Vec::new(),
            _ => std::slice::from_raw_parts(start, length).to_vec(),
        };
        let paths = [
            read(map.path0, map.path0_length),
            read(map.path1, map.path1_length),
        ];
        qrace_control_channels_free(channels);
        paths
    };
    (status, Some(paths))
}

fn set_map(
    connection: &Connection,
    set: MapSetter,
    slot: u32,
    [path0, path1]: [&[u32]; 2],
) -> QraceControlStatus {
    let map = QraceControlChannelMap {
        path0: path0.as_ptr(),
        path0_length: path0.len(),
        path1: path1.as_ptr(),
        path1_length: path1.len(),
    };
    // SAFETY: the handle is open and the lists of `map` have their lengths.
    unsafe { set(connection.cluster, slot, SEQUENCER, &map) }
}

fn set_parameter(
    connection: &Connection,
    slot: u32,
    parameter: QraceControlModuleParameter,
    index: u32,
    value: f64,
) -> QraceControlStatus {
    // SAFETY: the handle is open.
    unsafe {
        qrace_control_qblox_set_module_parameter(connection.cluster, slot, parameter, index, value)
    }
}

fn get_parameter(
    connection: &Connection,
    slot: u32,
    parameter: QraceControlModuleParameter,
    index: u32,
) -> (QraceControlStatus, f64) {
    let mut value = f64::NAN;
    // SAFETY: the handle is open and `value` is a local.
    let status = unsafe {
        qrace_control_qblox_get_module_parameter(
            connection.cluster,
            slot,
            parameter,
            index,
            &mut value,
        )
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
        qrace_control_qblox_update_sequencer_config(
            connection.cluster,
            QCM_SLOT,
            SEQUENCER,
            changes.as_ptr(),
        )
    };

    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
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
            qrace_control_qblox_update_sequencer_config(
                connection.cluster,
                QCM_SLOT,
                SEQUENCER,
                changes.as_ptr(),
            )
        };

        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
        assert!(get_last_error().contains(message), "{}", get_last_error());
    }
    // SAFETY: the handle is open; a null pointer is refused.
    let status = unsafe {
        qrace_control_qblox_update_sequencer_config(
            connection.cluster,
            QCM_SLOT,
            SEQUENCER,
            ptr::null(),
        )
    };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
}

#[test]
fn channel_maps_are_set_and_read_back() {
    let connection = connect();

    let set = qrace_control_qblox_set_channel_map;
    let status = set_map(&connection, set, QCM_SLOT, [&[0], &[1]]);
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let (status, map) = get_map(&connection, qrace_control_qblox_get_channel_map, QCM_SLOT);
    assert_eq!(
        (status, map),
        (
            QraceControlStatus::QRACE_CONTROL_OK,
            Some([vec![0], vec![1]])
        )
    );

    // An empty map disconnects the sequencer.
    let status = set_map(&connection, set, QCM_SLOT, [&[], &[]]);
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let (_, map) = get_map(&connection, qrace_control_qblox_get_channel_map, QCM_SLOT);
    assert_eq!(map, Some([vec![], vec![]]));

    let set = qrace_control_qblox_set_acquisition_channel_map;
    assert_eq!(
        set_map(&connection, set, QRM_SLOT, [&[1], &[0]]),
        QraceControlStatus::QRACE_CONTROL_OK
    );
    let (_, map) = get_map(
        &connection,
        qrace_control_qblox_get_acquisition_channel_map,
        QRM_SLOT,
    );
    assert_eq!(map, Some([vec![1], vec![0]]));
}

#[test]
fn a_channel_map_that_cannot_be_set_is_invalid_input() {
    let connection = connect();

    // A module that only plays has no inputs to connect.
    let set = qrace_control_qblox_set_acquisition_channel_map;
    assert_eq!(
        set_map(&connection, set, QCM_SLOT, [&[0], &[1]]),
        QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
    );
    let (status, map) = get_map(
        &connection,
        qrace_control_qblox_get_acquisition_channel_map,
        QCM_SLOT,
    );
    assert_eq!(
        (status, map),
        (QraceControlStatus::QRACE_CONTROL_INVALID_INPUT, None)
    );
    let missing = QraceControlChannelMap {
        path0: ptr::null(),
        path0_length: 1,
        path1: ptr::null(),
        path1_length: 0,
    };
    for map in [ptr::null(), &raw const missing] {
        // SAFETY: the handle is open; a null pointer is refused, not read.
        let status = unsafe {
            qrace_control_qblox_set_channel_map(connection.cluster, QCM_SLOT, SEQUENCER, map)
        };
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    }
}

#[test]
fn a_module_parameter_is_set_and_read_back() {
    let connection = connect();
    let offset = QraceControlModuleParameter::QRACE_CONTROL_DAC_OFFSET;
    let gain = QraceControlModuleParameter::QRACE_CONTROL_INPUT_GAIN;

    let status = set_parameter(&connection, QCM_SLOT, offset, 1, 0.25);
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    assert_eq!(
        get_parameter(&connection, QCM_SLOT, offset, 1),
        (QraceControlStatus::QRACE_CONTROL_OK, 0.25)
    );
    let status = set_parameter(&connection, QRM_SLOT, gain, 0, 6.0);
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    assert_eq!(
        get_parameter(&connection, QRM_SLOT, gain, 0),
        (QraceControlStatus::QRACE_CONTROL_OK, 6.0)
    );
}

#[test]
fn a_module_parameter_that_cannot_be_set_is_invalid_input() {
    let connection = connect();
    let offset = QraceControlModuleParameter::QRACE_CONTROL_DAC_OFFSET;
    let gain = QraceControlModuleParameter::QRACE_CONTROL_INPUT_GAIN;

    let status = set_parameter(&connection, QRM_SLOT, gain, 0, 6.5);
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    let (status, value) = get_parameter(&connection, EMPTY_SLOT, offset, 0);
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(value.is_nan());
    // SAFETY: the handle is open; a null pointer is refused.
    let status = unsafe {
        qrace_control_qblox_get_module_parameter(
            connection.cluster,
            QCM_SLOT,
            offset,
            0,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(get_last_error().contains("'value'"), "{}", get_last_error());
}

#[test]
fn a_scope_configuration_is_read_and_updated() {
    let connection = connect();
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open and `json` is a local the callee may write to.
    let status =
        unsafe { qrace_control_qblox_get_scope_config(connection.cluster, QRM_SLOT, &mut json) };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let before = take_json(json);
    let (pointer, value) = get_first_number(&before, String::new()).unwrap();
    let changes = CString::new(json!({pointer.clone(): value + 1.0}).to_string()).unwrap();

    // SAFETY: the handle is open and `changes` is a C string.
    let status = unsafe {
        qrace_control_qblox_update_scope_config(connection.cluster, QRM_SLOT, changes.as_ptr())
    };

    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let mut json = ptr::null_mut();
    // SAFETY: as above.
    let status =
        unsafe { qrace_control_qblox_get_scope_config(connection.cluster, QRM_SLOT, &mut json) };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let after = take_json(json);
    assert_eq!(
        after.pointer(&pointer).and_then(Value::as_f64),
        Some(value + 1.0)
    );

    // A module that only plays has no scope.
    let mut json = ptr::null_mut();
    // SAFETY: as above.
    let status =
        unsafe { qrace_control_qblox_get_scope_config(connection.cluster, QCM_SLOT, &mut json) };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(json.is_null());
}

#[test]
fn the_reference_source_is_set() {
    let connection = connect();

    // SAFETY: the handle is open.
    let statuses = unsafe {
        [
            qrace_control_qblox_set_reference_source(connection.cluster, false),
            qrace_control_qblox_set_reference_source(connection.cluster, true),
            qrace_control_qblox_set_reference_source(ptr::null_mut(), true),
        ]
    };

    assert_eq!(
        statuses,
        [
            QraceControlStatus::QRACE_CONTROL_OK,
            QraceControlStatus::QRACE_CONTROL_OK,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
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
        qrace_control_qblox_update_io_channel_config(
            connection.cluster,
            QTM_SLOT,
            CHANNEL,
            changes.as_ptr(),
        )
    };

    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open and `json` is a local the callee may write to.
    let status = unsafe {
        qrace_control_qblox_get_io_channel_config(connection.cluster, QTM_SLOT, CHANNEL, &mut json)
    };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    assert_eq!(take_json(json)["out_mode"], "high");
    let mut json = ptr::null_mut();
    // SAFETY: as above.
    let status = unsafe {
        qrace_control_qblox_get_io_channel_scope_data(
            connection.cluster,
            QTM_SLOT,
            CHANNEL,
            &mut json,
        )
    };
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    assert_eq!(take_json(json), json!([0, 1, 1]));

    // Another module has no such channels, a QTM has eight, and a setting must be one it has.
    let unknown = CString::new(json!({"no_such": 1}).to_string()).unwrap();
    for (slot, channel, changes, status) in [
        (
            QRM_SLOT,
            CHANNEL,
            &changes,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
        ),
        (
            QTM_SLOT,
            8,
            &changes,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
        ),
        (
            QTM_SLOT,
            CHANNEL,
            &unknown,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
        ),
    ] {
        // SAFETY: the handle is open and `changes` is a C string.
        let result = unsafe {
            qrace_control_qblox_update_io_channel_config(
                connection.cluster,
                slot,
                channel,
                changes.as_ptr(),
            )
        };
        assert_eq!(result, status, "slot {slot}, channel {channel}");
    }
    let mut json = ptr::null_mut();
    // SAFETY: the handle is open; a null `json` is refused.
    let status = unsafe {
        qrace_control_qblox_get_io_channel_scope_data(
            connection.cluster,
            QRM_SLOT,
            CHANNEL,
            &mut json,
        )
    };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(json.is_null());
    // SAFETY: as above.
    let status = unsafe {
        qrace_control_qblox_get_io_channel_config(
            connection.cluster,
            QTM_SLOT,
            CHANNEL,
            ptr::null_mut(),
        )
    };
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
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
