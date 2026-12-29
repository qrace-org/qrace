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

//! The twin, started through the C ABI.

use std::ffi::CString;
use std::ptr;

use crate::utils::{
    CLUSTER, Documents, borrow, get_message, get_run, read, read_document, try_read,
};
use qrace_tuner_ffi::*;

#[test]
fn a_twin_started_through_the_abi_is_tuned() {
    let chip = read_document(
        qrace_tuner_twin_chip_read,
        &read("chip.toml"),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
    );
    let wiring = read_document(
        qrace_tuner_twin_wiring_read,
        &read("wiring.toml"),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
    );
    let cluster = CString::new(CLUSTER).unwrap();
    let seed = 7u64;
    let options = QraceTunerTwinOptions {
        cluster: cluster.as_ptr(),
        port: 0,
        seed: &seed,
        modules: ptr::null(),
        module_count: 0,
        idn: ptr::null(),
    };
    let mut twin = ptr::dangling_mut();
    // SAFETY: each is a live handle or options, and `twin` can be written to.
    let status = unsafe { qrace_tuner_twin_start(chip, wiring, &options, &mut twin) };
    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    // SAFETY: each is live and freed once: the twin holds copies.
    unsafe {
        qrace_tuner_twin_chip_free(chip);
        qrace_tuner_twin_wiring_free(wiring);
    }
    let (mut address, mut count) = (ptr::null(), 0);
    let mut rack = QraceTunerRack {
        name: ptr::null(),
        port: ptr::null(),
    };
    // SAFETY: the twin runs, and the outputs can be written to.
    unsafe {
        assert_eq!(
            qrace_tuner_twin_get_cluster_address(twin, &mut address),
            QraceTunerStatus::QRACE_TUNER_OK
        );
        assert_eq!(
            qrace_tuner_twin_get_rack_count(twin, &mut count),
            QraceTunerStatus::QRACE_TUNER_OK
        );
        assert_eq!(
            qrace_tuner_twin_get_rack(twin, 0, &mut rack),
            QraceTunerStatus::QRACE_TUNER_OK
        );
    }
    assert_eq!(count, 1);
    assert_eq!(borrow(rack.name), "spi");
    assert!(borrow(rack.port).starts_with("socket://"));
    let documents = Documents::new(&["q06"], &borrow(address));
    let session = documents.open();
    let node = CString::new("resonator_spectroscopy").unwrap();
    let mut run = ptr::dangling_mut();
    // SAFETY: the session is open, `node` a string, and `run` can be written to.
    let status = unsafe { qrace_tuner_run_node(session, node.as_ptr(), &mut run) };
    assert_eq!(
        status,
        QraceTunerStatus::QRACE_TUNER_OK,
        "{}",
        get_message()
    );
    assert!(get_run(run).1["q06"].is_ok());
    // SAFETY: each is open, running or live, not in use, and not used again.
    unsafe {
        qrace_tuner_run_free(run);
        qrace_tuner_close(session);
        qrace_tuner_twin_stop(twin);
        qrace_tuner_twin_stop(ptr::null_mut());
    }
}

#[test]
fn a_twin_that_cannot_be_started_is_refused() {
    let chip = read_document(
        qrace_tuner_twin_chip_read,
        &read("chip.toml"),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
    );
    let wiring = read_document(
        qrace_tuner_twin_wiring_read,
        &read("wiring.toml"),
        QraceControlFormat::QRACE_CONTROL_FORMAT_TOML,
    );
    let modules = [QraceTunerModule {
        slot: 2,
        module_type: QraceTunerModuleType::QRACE_TUNER_QTM,
    }; 2];
    let options = QraceTunerTwinOptions {
        cluster: ptr::null(),
        port: 0,
        seed: ptr::null(),
        modules: modules.as_ptr(),
        module_count: 2,
        idn: ptr::null(),
    };
    let mut twin = ptr::dangling_mut();
    // SAFETY: each is a live handle or options, and `twin` can be written to.
    let statuses = unsafe {
        [
            qrace_tuner_twin_start(chip, wiring, &options, &mut twin),
            qrace_tuner_twin_start(chip, ptr::null(), ptr::null(), &mut twin),
        ]
    };
    assert_eq!(statuses, [QraceTunerStatus::QRACE_TUNER_INVALID_INPUT; 2]);
    assert!(twin.is_null());
    assert!(
        try_read(
            qrace_tuner_twin_chip_read,
            "transmons = 5",
            QraceControlFormat::QRACE_CONTROL_FORMAT_TOML
        )
        .is_err()
    );
    // SAFETY: each is live and freed once.
    unsafe {
        qrace_tuner_twin_chip_free(chip);
        qrace_tuner_twin_wiring_free(wiring);
    }
}
