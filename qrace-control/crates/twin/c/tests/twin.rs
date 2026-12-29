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

//! A twin started, read and stopped through the C ABI, as another language does.

use std::ffi::{CStr, CString, c_char};
use std::ptr;
use std::time::Duration;

use qrace_control::qblox::Cluster;
use qrace_control::spirack::SpiRack;
use qrace_twin_ffi::*;
use serde_json::Value;

const CHIP: &str = include_str!("../../twin/tests/data/pair_chip.toml");
const WIRING: &str = include_str!("../../twin/tests/data/pair_wiring.toml");
const TIMEOUT: Duration = Duration::from_secs(5);
const TOML: QraceControlFormat = QraceControlFormat::QRACE_CONTROL_FORMAT_TOML;
const JSON: QraceControlFormat = QraceControlFormat::QRACE_CONTROL_FORMAT_JSON;

fn get_last_error() -> String {
    // SAFETY: the library returns a zero-terminated string it owns, never null.
    unsafe { CStr::from_ptr(qrace_twin_last_error_message()) }
        .to_string_lossy()
        .into_owned()
}

/// Reads and frees a JSON string the library returned.
fn take_json(json: *mut c_char) -> Value {
    assert!(!json.is_null());
    // SAFETY: the library returned a zero-terminated string, freed once below.
    let text = unsafe { CStr::from_ptr(json) }.to_str().unwrap().to_owned();
    // SAFETY: as above.
    unsafe { qrace_twin_free_string(json) };
    serde_json::from_str(&text).unwrap()
}

/// A chip read by the library, freed when dropped.
#[derive(Debug)]
struct Chip(*mut QraceTwinChip);

impl Drop for Chip {
    fn drop(&mut self) {
        // SAFETY: the handle came from the library and is freed once.
        unsafe { qrace_twin_chip_free(self.0) };
    }
}

impl Chip {
    fn to_json(&self) -> Value {
        let mut json = ptr::null_mut();
        // SAFETY: the handle is live, and `json` can be written to.
        let status = unsafe { qrace_twin_chip_to_json(self.0, &mut json) };
        assert_eq!(
            status,
            QraceTwinStatus::QRACE_TWIN_OK,
            "{}",
            get_last_error()
        );
        take_json(json)
    }
}

/// A wiring read by the library, freed when dropped.
#[derive(Debug)]
struct Wiring(*mut QraceTwinWiring);

impl Drop for Wiring {
    fn drop(&mut self) {
        // SAFETY: the handle came from the library and is freed once.
        unsafe { qrace_twin_wiring_free(self.0) };
    }
}

impl Wiring {
    fn to_json(&self) -> Value {
        let mut json = ptr::null_mut();
        // SAFETY: the handle is live, and `json` can be written to.
        let status = unsafe { qrace_twin_wiring_to_json(self.0, &mut json) };
        assert_eq!(
            status,
            QraceTwinStatus::QRACE_TWIN_OK,
            "{}",
            get_last_error()
        );
        take_json(json)
    }
}

type Reader<H> =
    unsafe extern "C" fn(*const c_char, QraceControlFormat, *mut *mut H) -> QraceTwinStatus;

/// Reads text with a reader of the library: its handle, or the message of its failure, which
/// leaves none.
fn read<H>(reader: Reader<H>, text: &str, format: QraceControlFormat) -> Result<*mut H, String> {
    let text = CString::new(text).unwrap();
    let mut handle = ptr::dangling_mut();
    // SAFETY: `text` is a C string, and `handle` a local the callee may write to.
    let status = unsafe { reader(text.as_ptr(), format, &mut handle) };
    if status == QraceTwinStatus::QRACE_TWIN_OK {
        assert!(!handle.is_null());
        Ok(handle)
    } else {
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        assert!(handle.is_null());
        Err(get_last_error())
    }
}

fn read_chip(text: &str, format: QraceControlFormat) -> Result<Chip, String> {
    read(qrace_twin_chip_read, text, format).map(Chip)
}

fn read_wiring(text: &str, format: QraceControlFormat) -> Result<Wiring, String> {
    read(qrace_twin_wiring_read, text, format).map(Wiring)
}

fn start(
    chip: &Chip,
    wiring: &Wiring,
    options: Option<&QraceTwinOptions>,
) -> (QraceTwinStatus, *mut QraceControlTwin) {
    let options = options.map_or(ptr::null(), ptr::from_ref);
    let mut twin = ptr::dangling_mut();
    // SAFETY: the handles are live, `options` null or valid, and `twin` a local the callee may
    // write to.
    let status = unsafe { qrace_twin_start(chip.0, wiring.0, options, &mut twin) };
    (status, twin)
}

fn get_options() -> QraceTwinOptions {
    QraceTwinOptions {
        cluster: ptr::null(),
        port: 0,
        seed: ptr::null(),
        modules: ptr::null(),
        module_count: 0,
        idn: ptr::null(),
        other_clusters: ptr::null(),
        other_cluster_count: 0,
    }
}

fn get_string(text: *const c_char) -> String {
    // SAFETY: the library returns a zero-terminated string it owns.
    unsafe { CStr::from_ptr(text) }.to_str().unwrap().to_owned()
}

/// The addresses of a running twin: the cluster's, and each rack's by name.
fn get_addresses(twin: *const QraceControlTwin) -> (String, Vec<(String, String)>) {
    let mut addresses = QraceTwinAddresses {
        cluster: ptr::null(),
        racks: ptr::null(),
        rack_count: 0,
        other_clusters: ptr::null(),
        other_cluster_count: 0,
    };
    // SAFETY: `twin` is running, and `addresses` a local the callee may write to.
    let status = unsafe { qrace_twin_get_addresses(twin, &mut addresses) };
    assert_eq!(
        status,
        QraceTwinStatus::QRACE_TWIN_OK,
        "{}",
        get_last_error()
    );
    // SAFETY: the library gives `rack_count` racks, which last until the twin is stopped.
    let racks = unsafe { std::slice::from_raw_parts(addresses.racks, addresses.rack_count) };
    let racks = racks
        .iter()
        .map(|rack| (get_string(rack.name), get_string(rack.address)))
        .collect();
    (get_string(addresses.cluster), racks)
}

#[test]
fn a_twin_is_started_read_and_stopped() {
    let (chip, wiring) = (
        read_chip(CHIP, TOML).unwrap(),
        read_wiring(WIRING, TOML).unwrap(),
    );
    let seed = 7;
    let qcm = [QraceTwinModule {
        slot: 6,
        module_type: QraceTwinModuleType::QRACE_TWIN_QCM,
    }];
    let options = QraceTwinOptions {
        seed: &seed,
        modules: qcm.as_ptr(),
        module_count: qcm.len(),
        ..get_options()
    };
    let (status, twin) = start(&chip, &wiring, Some(&options));
    assert_eq!(
        status,
        QraceTwinStatus::QRACE_TWIN_OK,
        "{}",
        get_last_error()
    );
    // The twin keeps copies: what it was started from may be freed.
    drop((chip, wiring));

    let (address, racks) = get_addresses(twin);
    let cluster = Cluster::connect(&address, TIMEOUT).unwrap();
    let modules = cluster.get_modules();
    assert_eq!(modules.keys().copied().collect::<Vec<_>>(), [2, 4, 6]);
    assert!(modules[&4].is_rf);
    assert!(!modules[&6].is_rf);
    assert_eq!(racks.len(), 1);
    assert_eq!(racks[0].0, "spi");
    SpiRack::connect(&racks[0].1, TIMEOUT).unwrap();
    drop(cluster);

    // SAFETY: `twin` is running and not used again.
    unsafe { qrace_twin_stop(twin) };
    assert!(Cluster::connect(&address, TIMEOUT).is_err());
}

#[test]
fn a_twin_of_two_clusters_listens_on_each() {
    let split = WIRING.replace(
        r#"component = "cluster", slot = 4"#,
        r#"component = "readout", slot = 4"#,
    );
    let split = format!("synq = [\"cluster\", \"readout\"]\n{split}");
    let (chip, wiring) = (
        read_chip(CHIP, TOML).unwrap(),
        read_wiring(&split, TOML).unwrap(),
    );
    assert_eq!(
        wiring.to_json()["synq"],
        serde_json::json!(["cluster", "readout"])
    );
    let name = CString::new("readout").unwrap();
    let others = [QraceTwinCluster {
        name: name.as_ptr(),
        port: 0,
        modules: ptr::null(),
        module_count: 0,
    }];
    let options = QraceTwinOptions {
        other_clusters: others.as_ptr(),
        other_cluster_count: others.len(),
        ..get_options()
    };

    let (status, twin) = start(&chip, &wiring, Some(&options));

    assert_eq!(
        status,
        QraceTwinStatus::QRACE_TWIN_OK,
        "{}",
        get_last_error()
    );
    let mut addresses = QraceTwinAddresses {
        cluster: ptr::null(),
        racks: ptr::null(),
        rack_count: 0,
        other_clusters: ptr::null(),
        other_cluster_count: 0,
    };
    // SAFETY: `twin` is running, and `addresses` a local the callee may write to.
    let status = unsafe { qrace_twin_get_addresses(twin, &mut addresses) };
    assert_eq!(
        status,
        QraceTwinStatus::QRACE_TWIN_OK,
        "{}",
        get_last_error()
    );
    assert_eq!(addresses.other_cluster_count, 1);
    // SAFETY: the library gives that many clusters, which last until the twin is stopped.
    let readout = unsafe { &*addresses.other_clusters };
    assert_eq!(get_string(readout.name), "readout");
    let first = Cluster::connect(&get_string(addresses.cluster), TIMEOUT).unwrap();
    let second = Cluster::connect(&get_string(readout.address), TIMEOUT).unwrap();
    assert!(!first.get_modules().contains_key(&4));
    assert!(second.get_modules()[&4].is_rf);
    drop((first, second));
    // SAFETY: `twin` is running and not used again.
    unsafe { qrace_twin_stop(twin) };
}

#[test]
fn a_twin_that_is_refused_gives_a_status_a_message_and_no_handle() {
    let (chip, wiring) = (
        read_chip(CHIP, TOML).unwrap(),
        read_wiring(WIRING, TOML).unwrap(),
    );
    let qcm = [QraceTwinModule {
        slot: 4,
        module_type: QraceTwinModuleType::QRACE_TWIN_QCM,
    }];
    let twice = [
        qcm[0],
        QraceTwinModule {
            slot: 4,
            module_type: QraceTwinModuleType::QRACE_TWIN_QRM,
        },
    ];
    let cluster = CString::new("other").unwrap();
    let idn = CString::new("a\nb").unwrap();
    let cases = [
        (
            QraceTwinOptions {
                modules: qcm.as_ptr(),
                module_count: 1,
                ..get_options()
            },
            "slot 4",
        ),
        (
            QraceTwinOptions {
                modules: twice.as_ptr(),
                module_count: 2,
                ..get_options()
            },
            "slot 4 is given two modules",
        ),
        (
            QraceTwinOptions {
                module_count: 1,
                ..get_options()
            },
            "'modules' is null",
        ),
        (
            QraceTwinOptions {
                cluster: cluster.as_ptr(),
                ..get_options()
            },
            "other",
        ),
        (
            QraceTwinOptions {
                idn: idn.as_ptr(),
                ..get_options()
            },
            "control character",
        ),
    ];
    for (options, expected) in cases {
        let (status, twin) = start(&chip, &wiring, Some(&options));

        assert_eq!(
            status,
            QraceTwinStatus::QRACE_TWIN_INVALID_INPUT,
            "{expected}"
        );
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
    assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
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
        let status = qrace_twin_start(chip.0, ptr::null(), ptr::null(), &mut twin);
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        assert!(twin.is_null());
        assert!(get_last_error().contains("'wiring' is null"));
        let status = qrace_twin_start(chip.0, ptr::null(), ptr::null(), ptr::null_mut());
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        let status = qrace_twin_get_addresses(ptr::null(), ptr::null_mut());
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        let status = qrace_twin_chip_to_json(ptr::null(), &mut json);
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        let status = qrace_twin_chip_read(ptr::null(), TOML, &mut ptr::null_mut());
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        let status = qrace_twin_chip_new(ptr::null(), &mut ptr::null_mut());
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        assert!(get_last_error().contains("'values' is null"));
        let status = qrace_twin_wiring_get_values(ptr::null(), ptr::null_mut());
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        qrace_twin_stop(ptr::null_mut());
        qrace_twin_chip_free(ptr::null_mut());
        qrace_twin_wiring_free(ptr::null_mut());
        qrace_twin_free_string(ptr::null_mut());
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
    assert!(read_chip("{", QraceControlFormat::QRACE_CONTROL_FORMAT_YAML).is_err());
}

/// The values of a chip with a transmon and its resonator, each right.
fn get_chip_values(
    transmons: &[QraceTwinTransmon],
    resonators: &[QraceTwinResonator],
) -> QraceTwinChipValues {
    QraceTwinChipValues {
        transmons: transmons.as_ptr(),
        transmon_count: transmons.len(),
        resonators: resonators.as_ptr(),
        resonator_count: resonators.len(),
        couplers: ptr::null(),
        coupler_count: 0,
        static_zz: ptr::null(),
        noise_seed: ptr::null(),
        flux_phase_bins: ptr::null(),
    }
}

fn new_chip(values: &QraceTwinChipValues) -> Result<Chip, String> {
    let mut handle = ptr::dangling_mut();
    // SAFETY: the arrays and strings of `values` live through the call, and `handle` is a local
    // the callee may write to.
    let status = unsafe { qrace_twin_chip_new(values, &mut handle) };
    if status == QraceTwinStatus::QRACE_TWIN_OK {
        Ok(Chip(handle))
    } else {
        assert!(handle.is_null());
        Err(get_last_error())
    }
}

#[test]
fn a_chip_is_made_of_values_checked_and_read_back() {
    let name = CString::new("q0").unwrap();
    let transmon = QraceTwinTransmon {
        name: name.as_ptr(),
        frequency: 4.8e9,
        anharmonicity: -230e6,
        rabi_frequency: 25e6,
        t1: 60e-6,
        t2: 50e-6,
        phase_direction: QraceTwinPhaseDirection::QRACE_TWIN_PHASE_AHEAD,
        residual_population: 0.02,
        frequency_drift: 1e3,
    };
    let resonator = QraceTwinResonator {
        name: name.as_ptr(),
        frequency: 6.5e9,
        dispersive_shift: -1e6,
        bare_frequency: 6.502e9,
        critical_amplitude: 0.5,
        internal_quality: 1e6,
        coupling_quality: 2e4,
    };
    let chip = new_chip(&get_chip_values(&[transmon], &[resonator])).unwrap();

    let mut values = get_chip_values(&[], &[]);
    // SAFETY: the chip is live, and `values` can be written to.
    let status = unsafe { qrace_twin_chip_get_values(chip.0, &mut values) };
    assert_eq!(
        status,
        QraceTwinStatus::QRACE_TWIN_OK,
        "{}",
        get_last_error()
    );
    assert_eq!(values.transmon_count, 1);
    // SAFETY: the values point into the chip, which is live.
    unsafe {
        let read = *values.transmons;
        assert_eq!(get_string(read.name), "q0");
        assert_eq!((read.frequency, read.t2), (4.8e9, 50e-6));
        assert_eq!(
            read.phase_direction,
            QraceTwinPhaseDirection::QRACE_TWIN_PHASE_AHEAD
        );
        assert!(*values.static_zz);
    }
    assert!(values.couplers.is_null());
    assert!(values.noise_seed.is_null());

    let slow = QraceTwinTransmon {
        t2: 1.0,
        ..transmon
    };
    // The arrays outlive the values that point into them.
    let (slow, twice, once, resonators) = ([slow], [transmon, transmon], [transmon], [resonator]);
    let cases = [
        (
            get_chip_values(&slow, &resonators),
            "longer than twice its t1",
        ),
        (
            get_chip_values(&twice, &resonators),
            "two transmons are named q0",
        ),
        (get_chip_values(&once, &[]), "the same names"),
    ];
    for (values, expected) in cases {
        let message = new_chip(&values).unwrap_err();
        assert!(message.contains(expected), "{message:?} lacks {expected:?}");
    }
}

#[test]
fn the_version_is_that_of_the_crate() {
    let mut version = ptr::null_mut();
    // SAFETY: `version` can be written to, and what it is given is read and freed once.
    unsafe {
        assert_eq!(
            qrace_twin_get_version(&mut version),
            QraceTwinStatus::QRACE_TWIN_OK
        );
        let text = CStr::from_ptr(version).to_str().unwrap().to_owned();
        qrace_twin_free_string(version);
        assert_eq!(text, env!("CARGO_PKG_VERSION"));

        let status = qrace_twin_get_version(ptr::null_mut());
        assert_eq!(status, QraceTwinStatus::QRACE_TWIN_INVALID_INPUT);
        assert!(get_last_error().contains("'version' is null"));
    }
}
