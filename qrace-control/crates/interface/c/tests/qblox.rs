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

//! The C ABI as a C caller uses it, against an emulated cluster.

mod common;

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, c_char};
use std::ptr;

use common::{Handle, YAML, get_last_error, take, timed};

use qrace_control_emulator::qblox::{ClusterConfig, ClusterEmulator, ModuleType};
use qrace_control_ffi::*;

const TIMEOUT_MS: u32 = 5000;
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
const SEQUENCER: u32 = 0;
const SCHEDULE: &str = r#"{
    "name": "readout", "repetitions": 4, "clocks": {"q0.01": 5e7, "q0.ro": 3e7},
    "operations": [
        {"time": 0, "name": "DRAGPulse", "amplitude": 0.5, "beta": 1e-10, "duration": 2e-8, "port": "q0:mw", "clock": "q0.01"},
        {"time": 2e-8, "name": "SquarePulse", "amplitude": 0.25, "duration": 3e-7, "port": "q0:res", "clock": "q0.ro"},
        {"time": 1.2e-7, "name": "IQIntegration", "duration": 3e-7, "acq_label": "m0", "port": "q0:res", "clock": "q0.ro"}
    ]
}"#;
const HARDWARE_CONFIG_YAML: &str = "
hardware_description:
  cluster0:
    instrument_type: Cluster
    ref: internal
    modules:
      2: {instrument_type: QCM}
      4: {instrument_type: QRM}
hardware_options: {}
connectivity:
  graph:
    - [cluster0.module2.complex_output_0, 'q0:mw']
    - [cluster0.module4.complex_output_0, 'q0:res']
    - [cluster0.module4.complex_input_0, 'q0:res']
";

impl common::Document for QraceControlSequence {
    const FREE: unsafe extern "C" fn(*mut Self) = qrace_control_sequence_free;
}

/// Makes a sequence with one waveform, of index 0, and one acquisition.
fn new_sequence(program: &str, sample: f64) -> common::Outcome<QraceControlSequence> {
    let program = CString::new(program).unwrap();
    let samples = [sample; 4];
    let index = 0;
    let waveform = QraceControlWaveform {
        name: c"block".as_ptr(),
        data: samples.as_ptr(),
        length: samples.len(),
        index: &index,
    };
    let acquisition = QraceControlAcquisitionSpec {
        name: c"averaged".as_ptr(),
        num_bins: 3,
        index: &index,
    };
    let mut sequence = ptr::dangling_mut();
    // SAFETY: the strings are zero-terminated, each array has its count, and `sequence` can be
    // written to.
    let status = unsafe {
        qrace_control_sequence_new(
            program.as_ptr(),
            &waveform,
            1,
            ptr::null(),
            0,
            &acquisition,
            1,
            &mut sequence,
        )
    };
    take(status, sequence)
}

fn sequence() -> Handle<QraceControlSequence> {
    new_sequence("move 0, R0\nacquire 0, R0, 100\nstop", 0.5).unwrap()
}

/// The string at `text`, which is the library's.
fn get_string(text: *const c_char) -> String {
    assert!(!text.is_null());
    // SAFETY: the library returns zero-terminated strings.
    unsafe { CStr::from_ptr(text) }.to_str().unwrap().to_owned()
}

/// The state of a sequencer, after a call that writes a report of it.
fn get_state(
    action: impl FnOnce(*mut *mut QraceControlSequencerReport) -> QraceControlStatus,
) -> (QraceControlSequencerStatuses, QraceControlSequencerStates) {
    let mut report = ptr::null_mut();
    let status = action(&mut report);
    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
    let mut read = std::mem::MaybeUninit::<QraceControlSequencerStatus>::uninit();
    // SAFETY: the report is live until freed below, and `read` can be written to.
    unsafe {
        let status = qrace_control_sequencer_report_get(report, read.as_mut_ptr());
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_OK);
        let read = read.assume_init();
        assert_eq!(get_string(read.log), "");
        qrace_control_sequencer_report_free(report);
        (read.status, read.state)
    }
}

/// The average counts of the bins, and the length of the scope's trace, of the acquisition
/// `name` of a sequencer.
///
/// # Safety
///
/// `cluster` must be open.
unsafe fn get_acquired(cluster: *mut QraceControlQbloxCluster, name: &str) -> (Vec<u32>, usize) {
    let mut acquisitions = ptr::null_mut();
    // SAFETY: as the caller guarantees; the pointers of an entry are valid until the
    // acquisitions are freed, and each array has its length.
    unsafe {
        let status =
            qrace_control_qblox_get_acquisitions(cluster, QRM_SLOT, SEQUENCER, &mut acquisitions);
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        let mut count = 0;
        qrace_control_acquisitions_get_count(acquisitions, &mut count);
        let mut entry = std::mem::MaybeUninit::<QraceControlAcquisition>::uninit();
        let found = (0..count).find_map(|index| {
            let status = qrace_control_acquisitions_get(acquisitions, index, entry.as_mut_ptr());
            assert_eq!(status, QraceControlStatus::QRACE_CONTROL_OK);
            let entry = entry.assume_init_ref();
            (get_string(entry.name) == name).then(|| {
                let avg_cnt = std::slice::from_raw_parts(entry.avg_cnt, entry.avg_cnt_length);
                (avg_cnt.to_vec(), entry.scope_path0.length)
            })
        });
        let status = qrace_control_acquisitions_get(acquisitions, count, entry.as_mut_ptr());
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
        qrace_control_acquisitions_free(acquisitions);
        found.unwrap_or_else(|| panic!("no acquisition {name}"))
    }
}

fn start_emulator() -> ClusterEmulator {
    ClusterEmulator::start(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::Qcm), (QRM_SLOT, ModuleType::Qrm)]),
        ..ClusterConfig::default()
    })
    .unwrap()
}

fn connect(emulator: &ClusterEmulator) -> *mut QraceControlQbloxCluster {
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
    assert!(!cluster.is_null());
    cluster
}

#[test]
fn a_sequence_is_read_from_the_text_of_a_sequence_file() {
    let text = r#"{
        "program": "move 0, R0\nacquire 0, R0, 100\nstop",
        "waveforms": {"block": {"data": [0.5, -0.5], "index": null}},
        "acquisitions": {"averaged": {"num_bins": 3, "index": 0}}
    }"#;
    let sequence = common::read(
        qrace_control_sequence_read,
        text,
        QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
    )
    .unwrap();
    let emulator = start_emulator();
    let cluster = connect(&emulator);

    // SAFETY: the cluster is open until it is closed here, and the sequence until it is dropped.
    let status = unsafe {
        let status =
            qrace_control_qblox_upload_sequence(cluster, QRM_SLOT, SEQUENCER, sequence.get());
        qrace_control_qblox_close(cluster);
        status
    };

    assert_eq!(
        status,
        QraceControlStatus::QRACE_CONTROL_OK,
        "{}",
        get_last_error()
    );
}

#[test]
fn a_sequence_file_that_is_wrong_is_refused() {
    let cases = [
        (
            r#"{"program": "stop", "waveforms": {"a": {"data": []}, "a": {"data": []}}}"#,
            "waveforms: 'a' is given twice",
        ),
        (
            r#"{"program": "stop", "waveforms": {"a": {"data": [], "indx": 0}}}"#,
            "waveforms/a: there is no attribute 'indx'",
        ),
        (r#"["stop"]"#, "expected an object"),
    ];
    for (text, expected) in cases {
        let refused = common::read(
            qrace_control_sequence_read,
            text,
            QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
        );

        let (status, message) = refused.err().unwrap();

        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "{text}"
        );
        assert!(message.contains(expected), "{message}");
    }
    let yaml = common::read(qrace_control_sequence_read, "program: stop", YAML);
    assert!(yaml.err().unwrap().1.contains("JSON"));
}

#[test]
fn reading_a_sequence_into_or_from_nothing_is_invalid_input() {
    let text = CString::new(r#"{"program": "stop"}"#).unwrap();
    let mut sequence = ptr::dangling_mut();
    // SAFETY: each pointer is null or valid.
    unsafe {
        let status = qrace_control_sequence_read(
            ptr::null(),
            QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
            &mut sequence,
        );
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
        assert!(sequence.is_null());

        let status = qrace_control_sequence_read(
            text.as_ptr(),
            QraceControlFormat::QRACE_CONTROL_FORMAT_JSON,
            ptr::null_mut(),
        );
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    }
}

#[test]
fn a_sequence_runs_through_the_c_abi() {
    use QraceControlSequencerStates::*;
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let sequence = sequence();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        let mut identity = std::mem::MaybeUninit::<QraceControlIdentity>::uninit();
        assert_eq!(
            qrace_control_qblox_get_identity(cluster, identity.as_mut_ptr()),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        let identity = identity.assume_init();
        assert_eq!(get_string(identity.manufacturer), "Qblox");
        assert_eq!(identity.scpi_major, 1);

        let mut count = 0;
        qrace_control_qblox_get_module_count(cluster, &mut count);
        let mut module = std::mem::MaybeUninit::<QraceControlModule>::uninit();
        let modules: Vec<(u32, String)> = (0..count)
            .map(|index| {
                let status = qrace_control_qblox_get_module(cluster, index, module.as_mut_ptr());
                assert_eq!(status, QraceControlStatus::QRACE_CONTROL_OK);
                let module = module.assume_init_ref();
                (module.slot, get_string(module.model))
            })
            .collect();
        assert_eq!(
            modules,
            [
                (QCM_SLOT, "cluster_qcm".to_owned()),
                (QRM_SLOT, "cluster_qrm".to_owned())
            ]
        );
        assert_eq!(
            qrace_control_qblox_get_module(cluster, count, module.as_mut_ptr()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );

        let status =
            qrace_control_qblox_upload_sequence(cluster, QRM_SLOT, SEQUENCER, sequence.get());
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        assert_eq!(
            qrace_control_qblox_arm_sequencer(cluster, QRM_SLOT, SEQUENCER),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        let (_, state) = get_state(|report| {
            qrace_control_qblox_get_sequencer_status(cluster, QRM_SLOT, SEQUENCER, report)
        });
        assert_eq!(state, QRACE_CONTROL_SEQUENCER_STATE_ARMED);

        assert_eq!(
            qrace_control_qblox_start_sequencer(cluster, QRM_SLOT, SEQUENCER),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        let stopped = get_state(|report| {
            qrace_control_qblox_wait_for_sequencer(cluster, QRM_SLOT, SEQUENCER, TIMEOUT_MS, report)
        });
        assert_eq!(
            stopped,
            (
                QraceControlSequencerStatuses::QRACE_CONTROL_SEQUENCER_STATUS_OKAY,
                QRACE_CONTROL_SEQUENCER_STATE_STOPPED
            )
        );

        let (avg_cnt, _) = get_acquired(cluster, "averaged");
        assert_eq!(avg_cnt.len(), 3);

        assert_eq!(
            qrace_control_qblox_stop_sequencer(cluster, QRM_SLOT, SEQUENCER),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        assert_eq!(
            qrace_control_qblox_check_error_queue(cluster),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        qrace_control_qblox_close(cluster);
    }
}

#[test]
fn every_sequencer_is_started_and_stopped_and_a_scope_kept_through_the_c_abi() {
    use QraceControlSequencerStates::QRACE_CONTROL_SEQUENCER_STATE_STOPPED;
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let sequence = sequence();
    let name = CString::new("averaged").unwrap();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        let status =
            qrace_control_qblox_upload_sequence(cluster, QRM_SLOT, SEQUENCER, sequence.get());
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        qrace_control_qblox_arm_sequencer(cluster, QRM_SLOT, SEQUENCER);
        assert_eq!(
            qrace_control_qblox_start_all_sequencers(cluster),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        let (_, state) = get_state(|report| {
            qrace_control_qblox_wait_for_sequencer(cluster, QRM_SLOT, SEQUENCER, TIMEOUT_MS, report)
        });
        assert_eq!(state, QRACE_CONTROL_SEQUENCER_STATE_STOPPED);

        let status = qrace_control_qblox_store_scope_acquisition(
            cluster,
            QRM_SLOT,
            SEQUENCER,
            name.as_ptr(),
        );
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        let (_, scope_length) = get_acquired(cluster, "averaged");
        assert_eq!(scope_length, 16384);

        let status = qrace_control_qblox_delete_acquisition_data(cluster, QRM_SLOT, SEQUENCER);
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        let (avg_cnt, _) = get_acquired(cluster, "averaged");
        assert!(avg_cnt.iter().all(|count| *count == 0));

        qrace_control_qblox_arm_sequencer(cluster, QRM_SLOT, SEQUENCER);
        assert_eq!(
            qrace_control_qblox_stop_all_sequencers(cluster),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        let (_, state) = get_state(|report| {
            qrace_control_qblox_get_sequencer_status(cluster, QRM_SLOT, SEQUENCER, report)
        });
        assert_eq!(state, QRACE_CONTROL_SEQUENCER_STATE_STOPPED);
        assert_eq!(
            qrace_control_qblox_check_error_queue(cluster),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        qrace_control_qblox_close(cluster);
    }
}

#[test]
fn a_schedule_is_compiled_and_run_through_the_c_abi() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let (schedule, config) = (
        timed(SCHEDULE),
        common::hardware(HARDWARE_CONFIG_YAML, YAML),
    );
    let name = CString::new("cluster0").unwrap();
    let mut compiled = ptr::dangling_mut();
    let mut instructions = ptr::dangling_mut();

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        let status = qrace_control_qblox_compile(schedule.get(), config.get(), &mut compiled);
        let compiled = take(status, compiled).unwrap();
        let written = compiled.to_json();
        let program =
            &written["cluster0"]["modules"]["4"]["sequencers"]["0"]["sequence"]["program"];
        assert!(program.as_str().unwrap().contains("acquire"), "{program}");
        let status = qrace_control_compiled_instructions_get_cluster(
            compiled.get(),
            name.as_ptr(),
            &mut instructions,
        );
        let instructions = take(status, instructions).unwrap();

        let status = qrace_control_qblox_prepare(cluster, instructions.get());
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        let status = qrace_control_qblox_start(cluster, instructions.get());
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );
        let status = qrace_control_qblox_wait_done(cluster, instructions.get(), TIMEOUT_MS);
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_OK,
            "{}",
            get_last_error()
        );

        let (avg_cnt, _) = get_acquired(cluster, "0");
        assert_eq!(avg_cnt.len(), 1);

        let mut results = ptr::dangling_mut();
        let status = qrace_control_qblox_get_results(cluster, instructions.get(), &mut results);
        let results = take(status, results).unwrap();
        let mut count = 0;
        assert_eq!(
            qrace_control_results_get_count(results.get(), &mut count),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        assert_eq!(count, 1);
        let mut result = std::mem::MaybeUninit::<QraceControlAcquisitionResult>::uninit();
        assert_eq!(
            qrace_control_results_get(results.get(), 0, result.as_mut_ptr()),
            QraceControlStatus::QRACE_CONTROL_OK
        );
        let result = result.assume_init();
        assert_eq!(
            std::ffi::CStr::from_ptr(result.label).to_str().unwrap(),
            "m0"
        );
        assert_eq!(
            result.protocol,
            QraceControlAcquisitionProtocol::QRACE_CONTROL_SSB_INTEGRATION_COMPLEX
        );
        assert_eq!(
            result.bin_mode,
            QraceControlBinMode::QRACE_CONTROL_BIN_MODE_AVERAGE
        );
        assert_eq!(
            (result.repetitions, result.kind),
            (1, QraceControlValuesKind::QRACE_CONTROL_VALUES_IQ)
        );
        assert_eq!(result.length, 1);
        assert_eq!((*result.values, *result.imaginary), (0.0, 0.0));
        assert!(result.counts.is_null() && result.trace_ends.is_null());
        assert_eq!(result.distribution_length + result.trace_count, 0);

        let mut past = std::mem::MaybeUninit::<QraceControlAcquisitionResult>::uninit();
        assert_eq!(
            qrace_control_results_get(results.get(), 1, past.as_mut_ptr()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert!(get_last_error().contains("the index is 1, and the results hold 1"));
        qrace_control_qblox_close(cluster);
    }
}

/// A result of 0s and 1s, one for each repetition.
fn get_bit(label: &CStr, values: &[f64]) -> QraceControlAcquisitionResult {
    QraceControlAcquisitionResult {
        label: label.as_ptr(),
        protocol: QraceControlAcquisitionProtocol::QRACE_CONTROL_THRESHOLDED_IQ_INTEGRATION,
        bin_mode: QraceControlBinMode::QRACE_CONTROL_BIN_MODE_APPEND,
        repetitions: 3,
        kind: QraceControlValuesKind::QRACE_CONTROL_VALUES_THRESHOLDED,
        values: values.as_ptr(),
        imaginary: ptr::null(),
        length: values.len(),
        counts: ptr::null(),
        occurrences: ptr::null(),
        distribution_length: 0,
        trace_ends: ptr::null(),
        trace_count: 0,
    }
}

fn join(
    results: &[QraceControlAcquisitionResult],
    register: &str,
) -> Result<Vec<u64>, (QraceControlStatus, String)> {
    let register = CString::new(register).unwrap();
    let mut numbers = ptr::dangling_mut();
    // SAFETY: the results are what their fields say, the register is zero-terminated and
    // `numbers` can be written to.
    let status = unsafe {
        qrace_control_qblox_join_bits(
            results.as_ptr(),
            results.len(),
            register.as_ptr(),
            &mut numbers,
        )
    };
    if status != QraceControlStatus::QRACE_CONTROL_OK {
        assert!(numbers.is_null());
        return Err((status, get_last_error()));
    }
    let (mut values, mut length) = (ptr::null(), 0);
    // SAFETY: the numbers are live until freed below, and the array has its length.
    unsafe {
        let status = qrace_control_numbers_get(numbers, &mut values, &mut length);
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_OK);
        let joined = std::slice::from_raw_parts(values, length).to_vec();
        qrace_control_numbers_free(numbers);
        Ok(joined)
    }
}

#[test]
fn the_bits_of_a_register_are_joined_through_the_c_abi() {
    let points = [0.5];
    let iq = QraceControlAcquisitionResult {
        protocol: QraceControlAcquisitionProtocol::QRACE_CONTROL_SSB_INTEGRATION_COMPLEX,
        bin_mode: QraceControlBinMode::QRACE_CONTROL_BIN_MODE_AVERAGE,
        repetitions: 1,
        kind: QraceControlValuesKind::QRACE_CONTROL_VALUES_IQ,
        imaginary: points.as_ptr(),
        ..get_bit(c"iq", &points)
    };
    let results = [
        get_bit(c"c[0]", &[1.0, 0.0, 1.0]),
        get_bit(c"c[2]", &[0.0, 1.0, 1.0]),
        get_bit(c"c[63]", &[0.0, 0.0, 1.0]),
        get_bit(c"d", &[1.0, f64::NAN, 1.0]),
        iq,
    ];

    assert_eq!(join(&results, "c").unwrap(), [1, 4, (1 << 63) + 5]);
    assert_eq!(
        join(&results, "d").unwrap_err(),
        (
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "invalid input: 'd' is NaN in repetition 1, not 0 or 1: was it acquired?".to_owned()
        )
    );
    assert_eq!(
        join(&results, "iq").unwrap_err(),
        (
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "invalid input: 'iq' is not a bit: it is measured with the protocol \
             SSBIntegrationComplex, not with ThresholdedIQIntegration"
                .to_owned()
        )
    );
    let (status, message) = join(&results, "e").unwrap_err();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(
        message.starts_with("invalid input: the results have no bit of 'e'"),
        "{message}"
    );
    let twice = [get_bit(c"c", &[1.0]), get_bit(c"c", &[1.0])];
    assert!(join(&twice, "c").unwrap_err().1.contains("given twice"));
    let wrong = QraceControlAcquisitionResult {
        kind: QraceControlValuesKind::QRACE_CONTROL_VALUES_COUNTS,
        ..get_bit(c"c", &[1.0])
    };
    let (status, message) = join(&[wrong], "c").unwrap_err();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(
        message.contains("protocol and bin mode do not have"),
        "{message}"
    );

    let register = c"c".as_ptr();
    let mut numbers = ptr::null_mut();
    // SAFETY: null pointers are refused, not read.
    unsafe {
        for (results, register, numbers) in [
            (ptr::null(), register, &raw mut numbers),
            (results.as_ptr(), ptr::null(), &raw mut numbers),
            (results.as_ptr(), register, ptr::null_mut()),
        ] {
            assert_eq!(
                qrace_control_qblox_join_bits(results, 1, register, numbers),
                QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
            );
        }
    }
}

#[test]
fn a_schedule_that_cannot_be_compiled_gives_a_status_and_a_message_and_no_handle() {
    let config = common::hardware(HARDWARE_CONFIG_YAML, YAML);
    // The port is not in the hardware configuration.
    let schedule = timed(
        r#"{"name": "s", "repetitions": 1, "clocks": {"q1.01": 5e7}, "operations": [
            {"time": 0, "name": "SquarePulse", "amplitude": 0.5, "duration": 2e-8, "port": "q1:mw", "clock": "q1.01"}]}"#,
    );
    let mut compiled = ptr::dangling_mut();

    // SAFETY: every pointer passed is valid for the call.
    let status =
        unsafe { qrace_control_qblox_compile(schedule.get(), config.get(), &mut compiled) };

    let (status, message) = take(status, compiled).err().unwrap();
    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INVALID_INPUT);
    assert!(message.contains("q1:mw"), "{message}");
}

#[test]
fn instructions_that_are_null_are_invalid_input() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let mut results = ptr::null_mut();

    // SAFETY: `cluster` is open until closed below; null is what the calls are given on purpose.
    unsafe {
        for status in [
            qrace_control_qblox_prepare(cluster, ptr::null()),
            qrace_control_qblox_start(cluster, ptr::null()),
            qrace_control_qblox_wait_done(cluster, ptr::null(), TIMEOUT_MS),
            qrace_control_qblox_get_results(cluster, ptr::null(), &mut results),
        ] {
            assert_eq!(
                status,
                QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
                "{}",
                get_last_error()
            );
            assert!(get_last_error().contains("'instructions' is null"));
        }
        qrace_control_qblox_close(cluster);
    }
}

#[test]
fn a_failure_gives_a_status_and_a_message() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let mut bad_program = ptr::dangling_mut();
    // SAFETY: the string is zero-terminated, arrays of no elements may be null, and
    // `bad_program` can be written to.
    let status = unsafe {
        qrace_control_sequence_new(
            c"fly R0".as_ptr(),
            ptr::null(),
            0,
            ptr::null(),
            0,
            ptr::null(),
            0,
            &mut bad_program,
        )
    };
    let bad_program = take(status, bad_program).unwrap();
    for (program, sample, message) in [
        (
            "stop",
            2.0,
            "the waveform 'block' has a sample of 2, outside -1 to 1",
        ),
        ("stop # \u{2713}", 0.5, "ASCII"),
    ] {
        let (status, text) = new_sequence(program, sample).err().unwrap();
        assert_eq!(
            status,
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT,
            "{text}"
        );
        assert!(text.contains(message), "{text}");
    }

    // SAFETY: `cluster` is open until closed below; every pointer passed is valid for its call.
    unsafe {
        let status =
            qrace_control_qblox_upload_sequence(cluster, QCM_SLOT, SEQUENCER, bad_program.get());
        assert_eq!(status, QraceControlStatus::QRACE_CONTROL_INSTRUMENT_ERROR);
        assert!(get_last_error().contains("fly"), "{}", get_last_error());

        assert_eq!(
            qrace_control_qblox_arm_sequencer(cluster, 7, SEQUENCER),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert!(get_last_error().contains("slot 7"));
        emulator.push_error("Something broke.");
        assert_eq!(
            qrace_control_qblox_check_error_queue(cluster),
            QraceControlStatus::QRACE_CONTROL_INSTRUMENT_ERROR
        );
        assert_eq!(get_last_error(), "instrument error: Something broke.");
        qrace_control_qblox_close(cluster);
    }
}

#[test]
fn a_failed_connection_leaves_a_null_handle() {
    let unsupported = ClusterEmulator::start(&ClusterConfig {
        idn: "Acme,Cluster MM,1,swVersion=1.0.0".to_owned(),
        ..ClusterConfig::default()
    })
    .unwrap();
    let address = CString::new(unsupported.get_address()).unwrap();
    let mut cluster = ptr::dangling_mut();

    // SAFETY: `address` is a C string and `cluster` is a local the callee may write to.
    let status = unsafe { qrace_control_qblox_connect(address.as_ptr(), TIMEOUT_MS, &mut cluster) };

    assert_eq!(status, QraceControlStatus::QRACE_CONTROL_UNSUPPORTED);
    assert!(cluster.is_null());
    assert!(get_last_error().starts_with("unsupported: "));
}

#[test]
fn null_pointers_are_invalid_input_not_a_crash() {
    let emulator = start_emulator();
    let cluster = connect(&emulator);
    let mut identity = std::mem::MaybeUninit::<QraceControlIdentity>::uninit();
    let mut handle = ptr::null_mut();

    // SAFETY: null is what these calls are documented to reject; `cluster` is open until closed.
    unsafe {
        assert_eq!(
            qrace_control_qblox_connect(ptr::null(), TIMEOUT_MS, &mut handle),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert!(get_last_error().contains("'address' is null"));
        assert_eq!(
            qrace_control_qblox_get_identity(ptr::null(), identity.as_mut_ptr()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert_eq!(
            qrace_control_qblox_get_identity(cluster, ptr::null_mut()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert_eq!(
            qrace_control_qblox_upload_sequence(cluster, QCM_SLOT, SEQUENCER, ptr::null()),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        assert_eq!(
            qrace_control_qblox_arm_sequencer(ptr::null_mut(), QCM_SLOT, SEQUENCER),
            QraceControlStatus::QRACE_CONTROL_INVALID_INPUT
        );
        qrace_control_free_string(ptr::null_mut());
        qrace_control_qblox_close(ptr::null_mut());
        qrace_control_qblox_close(cluster);
    }
}

#[test]
fn the_last_error_message_is_empty_before_any_failure() {
    assert_eq!(get_last_error(), "");
}
