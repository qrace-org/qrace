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

//! What compilation to a timed schedule does that the comparison with the reference does not
//! show: what it refuses and how it says so, and where it differs from qblox-scheduler.

use qrace_control::schedule::{
    ConditionalOperation, GateOperation, HARDWARE_BUFFER_TIME, LoopOperation, PulseOperation,
    QuantumDevice, QubitGate, QubitsGate, ReferencePoint, Schedule, TRIGGER_DELAY, TimedSchedule,
    TriggerOperator, compile_to_device,
};
use qrace_control::{Error, ErrorKind};

const DEVICE: &str = include_str!("../../../../../tests/reference/devices/one_qubit.json");

fn get_device() -> QuantumDevice {
    QuantumDevice::from_json(DEVICE).unwrap()
}

/// The device with one text of its file replaced by another.
fn get_changed_device(from: &str, to: &str) -> QuantumDevice {
    assert!(DEVICE.contains(from), "the device file has no {from}");
    QuantumDevice::from_json(&DEVICE.replace(from, to)).unwrap()
}

fn compile(operations: &str) -> Result<TimedSchedule, Error> {
    compile_with(operations, &get_device())
}

fn compile_with(operations: &str, device: &QuantumDevice) -> Result<TimedSchedule, Error> {
    let schedule = Schedule::from_json(&format!(
        r#"{{"name": "test", "operations": {operations}}}"#
    ))?;
    compile_to_device(&schedule, device)
}

/// Asserts that compiling is refused as invalid input, with a message that has every part.
fn assert_refused(result: Result<TimedSchedule, Error>, parts: &[&str]) {
    let error = result.unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    for part in parts {
        assert!(error.message.contains(part), "no '{part}' in: {error}");
    }
}

#[test]
fn a_schedule_built_in_code_compiles_as_the_one_read_from_json() {
    let mut schedule = Schedule::new("test", 3);
    schedule.add(GateOperation::Reset(QubitsGate::new(&["q0"])));
    schedule.add(GateOperation::X90(QubitGate::new("q0"))).label = Some("first".to_owned());
    let pulse = schedule.add(PulseOperation::IdlePulse { duration: 2e-8 });
    pulse.ref_op = Some("first".to_owned());
    pulse.ref_pt = Some(ReferencePoint::Start);
    pulse.rel_time = 1e-7;
    schedule.add(GateOperation::Measure {
        qubits: vec!["q0".to_owned()],
        acq_label: Some("m".to_owned()),
        acq_protocol: None,
        average_segment_repetitions: true,
        feedback_trigger_label: None,
        device_overrides: Default::default(),
    });
    let json = r#"{"name": "test", "repetitions": 3, "operations": [
        {"name": "Reset", "qubits": ["q0"]},
        {"name": "X90", "qubit": "q0", "label": "first"},
        {"name": "IdlePulse", "duration": 2e-8, "ref_op": "first", "ref_pt": "start",
         "rel_time": 1e-7},
        {"name": "Measure", "qubits": ["q0"], "acq_label": "m"}
    ]}"#;

    let read = Schedule::from_json(json).unwrap();

    assert_eq!(read, schedule);
    let timed = compile_to_device(&schedule, &get_device()).unwrap();
    assert_eq!(timed, compile_to_device(&read, &get_device()).unwrap());
    assert_eq!(timed.repetitions, 3);
    let times: Vec<f64> = timed.operations.iter().map(|timed| timed.time).collect();
    assert_eq!(times[..3], [0.0, 2e-4, 2e-4 + 1e-7]);
}

#[test]
fn a_schedule_survives_a_round_trip_through_json() {
    let json = r#"{"name": "outer", "repetitions": 2, "clocks": {"extra": 1e9}, "operations": [
        {"name": "Rxy", "theta": 90, "phi": 45, "qubit": "q0", "device_overrides": {"amp180": 0.2}},
        {"name": "Rz", "theta": 10, "qubit": "q0"},
        {"name": "H", "qubits": ["q0"], "label": "h"},
        {"name": "SquarePulse", "amplitude": [0.1, 0.2], "duration": 1e-7, "port": "q0:fl"},
        {"name": "Schedule", "schedule": {"name": "inner", "operations": [
            {"name": "TDagger", "qubit": "q0"}]}, "ref_op": "h", "ref_pt_new": "center"},
        {"name": "Measure", "qubits": ["q0"], "acq_label": 3, "acq_protocol": "Trace",
         "average_segment_repetitions": false, "rel_time": -1e-8}
    ]}"#;

    let schedule = Schedule::from_json(json).unwrap();
    let written = serde_json::to_string(&schedule).unwrap();

    assert_eq!(Schedule::from_json(&written).unwrap(), schedule);
    let GateOperation::Measure { acq_label, .. } = (match &schedule.operations[5].operation {
        qrace_control::schedule::Operation::Gate(gate) => gate,
        other => panic!("{other:?} should be a gate"),
    }) else {
        panic!("operation 5 should be a Measure");
    };
    assert_eq!(acq_label.as_deref(), Some("3"));
}

#[test]
fn a_schedule_that_cannot_be_read_says_what_is_wrong() {
    for (operation, part) in [
        (
            r#"{"name": "Xx", "qubit": "q0"}"#,
            "no operation named 'Xx'",
        ),
        (r#"{"qubit": "q0"}"#, "'name'"),
        (r#"{"name": "X", "qubit": "q0", "theta": 1}"#, "theta"),
        (r#"{"name": "X", "qubits": ["q0"]}"#, "qubits"),
        (r#"{"name": "H", "qubit": "q0"}"#, "qubit"),
        (r#"{"name": "Rxy", "theta": 90, "qubit": "q0"}"#, "phi"),
        (
            r#"{"name": "X", "qubit": "q0", "ref_pt": "middle"}"#,
            "middle",
        ),
        (
            r#"{"name": "SquarePulse", "duration": 1e-7, "port": "p"}"#,
            "amplitude",
        ),
        (
            r#"{"name": "Schedule", "schedule": {"operations": []}, "x": 1}"#,
            "x",
        ),
        (
            r#"{"name": "Measure", "qubits": ["q0"], "coords": {"a": 1}}"#,
            "coords",
        ),
    ] {
        let error = Schedule::from_json(&format!(r#"{{"operations": [{operation}]}}"#))
            .expect_err(operation);

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains(part), "no '{part}' in: {error}");
    }
}

#[test]
fn t_is_a_rotation_by_45_degrees() {
    // qblox-scheduler 1.1.1 compiles T as Z.
    let timed =
        compile(r#"[{"name": "T", "qubit": "q0"}, {"name": "TDagger", "qubit": "q0"}]"#).unwrap();

    let shifts: Vec<f64> = timed
        .operations
        .iter()
        .map(|timed| match &timed.operation {
            PulseOperation::ShiftClockPhase { phase_shift, clock } => {
                assert_eq!(clock, "q0.01");
                *phase_shift
            }
            other => panic!("{other:?} should be a shift of a clock's phase"),
        })
        .collect();
    assert_eq!(shifts, [-45.0, 45.0]);
}

#[test]
fn a_gate_on_what_the_device_does_not_have_is_refused() {
    assert_refused(
        compile(r#"[{"name": "X", "qubit": "q9"}]"#),
        &["X", "'q9'", "q0"],
    );
    assert_refused(
        compile(r#"[{"name": "Measure", "qubits": ["q0", "q9"]}]"#),
        &["Measure", "'q9'"],
    );
    assert_refused(
        compile(r#"[{"name": "Reset", "qubits": []}]"#),
        &["Reset", "no qubit"],
    );
    assert_refused(
        compile(r#"[{"name": "H", "qubits": ["q0", "q0"]}]"#),
        &["H", "'q0'", "twice"],
    );
}

#[test]
fn a_value_the_device_does_not_set_is_refused_only_when_a_gate_needs_it() {
    let device = get_changed_device("\"amp180\": 0.1", "\"amp180\": NaN");
    let measure =
        r#"[{"name": "Measure", "qubits": ["q0"]}, {"name": "Rz", "theta": 1, "qubit": "q0"}]"#;

    assert!(compile_with(measure, &device).is_ok());
    assert_refused(
        compile_with(r#"[{"name": "Y90", "qubit": "q0"}]"#, &device),
        &["Y90", "'q0'", "'rxy.amp180'"],
    );
    assert_refused(
        compile_with(r#"[{"name": "H", "qubits": ["q0"]}]"#, &device),
        &["H", "'rxy.amp180'"],
    );
    let with_own = r#"[{"name": "Y90", "qubit": "q0", "device_overrides": {"amp180": 0.3}}]"#;
    assert!(compile_with(with_own, &device).is_ok());

    for (from, to, operations, path) in [
        (
            "\"duration\": 0.0002",
            "\"duration\": null",
            r#"[{"name": "Reset", "qubits": ["q0"]}]"#,
            "reset.duration",
        ),
        (
            "\"pulse_amp\": 0.05,",
            "",
            r#"[{"name": "Measure", "qubits": ["q0"]}]"#,
            "measure.pulse_amp",
        ),
        (
            "\"acq_delay\": 2e-7,",
            "",
            r#"[{"name": "Measure", "qubits": ["q0"]}]"#,
            "measure.acq_delay",
        ),
        (
            "\"integration_time\": 1.9e-6,",
            "",
            r#"[{"name": "Measure", "qubits": ["q0"]}]"#,
            "measure.integration_time",
        ),
        (
            "\"beta\": 1.25e-10,",
            "",
            r#"[{"name": "X", "qubit": "q0"}]"#,
            "rxy.beta",
        ),
    ] {
        assert_refused(
            compile_with(operations, &get_changed_device(from, to)),
            &[path, "'q0'"],
        );
    }
}

#[test]
fn an_override_a_gate_does_not_have_is_refused() {
    // qblox-scheduler ignores it.
    for (operation, parts) in [
        (
            r#"{"name": "X", "qubit": "q0", "device_overrides": {"nonsense": 1}}"#,
            vec!["X", "'nonsense'", "amp180"],
        ),
        (
            r#"{"name": "Rxy", "theta": 1, "phi": 0, "qubit": "q0", "device_overrides": {"theta": 1}}"#,
            vec!["Rxy", "'theta'"],
        ),
        (
            r#"{"name": "Rz", "theta": 1, "qubit": "q0", "device_overrides": {"amp180": 1}}"#,
            vec!["Rz", "'amp180'", "clock"],
        ),
        (
            r#"{"name": "Reset", "qubits": ["q0"], "device_overrides": {"clock": "c"}}"#,
            vec!["Reset", "'clock'", "duration"],
        ),
        (
            r#"{"name": "Measure", "qubits": ["q0"], "device_overrides": {"acq_channel": 1}}"#,
            vec!["Measure", "'acq_channel'", "acq_delay"],
        ),
        (
            r#"{"name": "X", "qubit": "q0", "device_overrides": {"amp180": "0.1"}}"#,
            vec!["'amp180'", "a number"],
        ),
        (
            r#"{"name": "X", "qubit": "q0", "device_overrides": {"port": 1}}"#,
            vec!["'port'", "text"],
        ),
        (
            r#"{"name": "Measure", "qubits": ["q0"], "device_overrides": {"reset_clock_phase": 1}}"#,
            vec!["'reset_clock_phase'", "true or false"],
        ),
    ] {
        assert_refused(compile(&format!("[{operation}]")), &parts);
    }
}

#[test]
fn a_measure_with_a_protocol_it_cannot_do_is_refused() {
    let get_measure = |protocol: &str| {
        format!(r#"[{{"name": "Measure", "qubits": ["q0"], "acq_protocol": "{protocol}"}}]"#)
    };

    assert_refused(compile(&get_measure("bogus")), &["Measure", "'bogus'"]);
    assert_refused(
        compile(&get_measure("NumericalSeparatedWeightedIntegration")),
        &["'measure.acq_weights_a'", "'q0'"],
    );
    for protocol in ["IQIntegrationMixed", "LongTimeTrace"] {
        let error = compile(&get_measure(protocol)).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Unsupported, "{error}");
        assert!(error.message.contains(protocol), "{error}");
    }
    for protocol in ["TriggerCount", "Timetag", "ThresholdedTriggerCount"] {
        assert_refused(
            compile(&get_measure(protocol)),
            &[protocol, "operation", "schedule itself"],
        );
    }
    let device = get_changed_device(
        "\"pulse_type\": \"SquarePulse\"",
        "\"pulse_type\": \"GaussPulse\"",
    );
    let error = compile_with(&get_measure("Trace"), &device).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Unsupported, "{error}");
    assert!(error.message.contains("GaussPulse"), "{error}");
}

#[test]
fn an_acquisition_of_triggers_is_placed_as_it_is() {
    let timed = compile(
        r#"[
            {"name": "X", "qubit": "q0"},
            {"name": "TriggerCount", "port": "q0:res", "clock": "q0.ro", "duration": 1e-6,
             "acq_label": "counts", "fine_end_delay": 5e-10},
            {"name": "Timetag", "port": "d0:in", "duration": 2e-6, "acq_label": "tag",
             "time_source": "last", "time_ref": "port", "time_ref_port": "d1:in"}
        ]"#,
    )
    .unwrap();

    assert_eq!(
        get_times(&timed)[1..],
        [(40, "acquisition"), (1040, "acquisition")]
    );
    let json = serde_json::to_value(&timed.operations[2].operation).unwrap();
    assert_eq!(json["clock"], "digital");
    assert_eq!(json["time_ref_port"], "d1:in");
    assert!(json.get("fine_start_delay").is_none());
}

#[test]
fn a_marker_pulse_is_placed_as_it_is_on_the_digital_clock() {
    let timed = compile(
        r#"[
            {"name": "X", "qubit": "q0"},
            {"name": "MarkerPulse", "port": "q0:switch", "duration": 1e-6, "ref_pt": "start"},
            {"name": "MarkerPulse", "port": "q0:switch", "clock": "q0.01", "duration": 4e-9}
        ]"#,
    )
    .unwrap();

    assert_eq!(get_times(&timed)[1..], [(0, "marker"), (1000, "marker")]);
    let json = serde_json::to_value(&timed.operations[1].operation).unwrap();
    assert_eq!(
        json,
        serde_json::json!({"name": "MarkerPulse", "duration": 1e-6, "port": "q0:switch", "clock": "digital"})
    );
    assert_refused(
        compile(
            r#"[{"name": "MarkerPulse", "port": "q0:switch", "duration": 1e-6, "fine_end_delay": -1e-9}]"#,
        ),
        &["'fine_end_delay'", "zero or more"],
    );
}

#[test]
fn an_acquisition_of_triggers_with_a_window_that_cannot_be_is_refused() {
    let get_tag = |fields: &str| {
        format!(
            r#"[{{"name": "Timetag", "port": "d0:in", "duration": 1e-6, "acq_label": "t"{fields}}}]"#
        )
    };

    assert_refused(
        compile(&get_tag(r#", "time_ref": "port""#)),
        &["'time_ref_port'"],
    );
    assert_refused(
        compile(&get_tag(r#", "time_ref_port": "d1:in""#)),
        &["'d1:in'", "'time_ref' port"],
    );
    assert_refused(
        compile(&get_tag(r#", "fine_start_delay": -1e-9"#)),
        &["'fine_start_delay'", "zero or more"],
    );
    assert_refused(
        compile(&get_tag(r#", "time_source": "third""#)),
        &["Timetag", "`third`", "`first`"],
    );
}

#[test]
fn operations_that_cannot_be_placed_are_refused() {
    assert_refused(compile("[]"), &["'test'", "no operations"]);
    assert_refused(
        compile(
            r#"[{"name": "X", "qubit": "q0"}, {"name": "Schedule", "schedule": {"name": "inner", "operations": []}}]"#,
        ),
        &["'inner'", "no operations"],
    );
    assert_refused(
        compile(r#"[{"name": "X", "qubit": "q0", "ref_op": "zzz"}]"#),
        &["'zzz'", "'test'"],
    );
    assert_refused(
        compile(
            r#"[{"name": "X", "qubit": "q0", "label": "a"}, {"name": "Y", "qubit": "q0", "label": "a"}]"#,
        ),
        &["'a'", "two operations"],
    );
    assert_refused(
        compile(
            r#"[{"name": "X", "qubit": "q0", "label": "a", "ref_op": "b"}, {"name": "Y", "qubit": "q0", "label": "b"}]"#,
        ),
        &["circle"],
    );
    assert_refused(
        compile(r#"[{"name": "X", "qubit": "q0", "label": "a", "ref_op": "a"}]"#),
        &["circle"],
    );
}

#[test]
fn a_clock_without_a_frequency_is_refused() {
    let get_pulse = |clock: &str| {
        format!(
            r#"[{{"name": "SquarePulse", "amplitude": 0.1, "duration": 1e-7, "port": "q0:mw", "clock": "{clock}"}}]"#
        )
    };

    assert_refused(compile(&get_pulse("q0.12")), &["'q0.12'", "not set"]);
    assert_refused(compile(&get_pulse("q7.01")), &["'q7.01'", "neither"]);
    assert!(compile(&get_pulse("cl0.baseband")).is_ok());
    assert!(compile(&get_pulse("digital")).is_ok());
    let device = get_changed_device("\"readout\": 7600000000.0", "\"readout\": NaN");
    assert_refused(
        compile_with(r#"[{"name": "Measure", "qubits": ["q0"]}]"#, &device),
        &["'q0.ro'", "not set"],
    );
    let schedule = Schedule::from_json(
        r#"{"clocks": {"c": 1e9}, "operations": [{"name": "Schedule", "schedule":
            {"clocks": {"c": 2e9}, "operations": [{"name": "IdlePulse", "duration": 1e-8}]}}]}"#,
    )
    .unwrap();
    let error = compile_to_device(&schedule, &get_device()).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(
        error.message.contains("'c'") && error.message.contains("two frequencies"),
        "{error}"
    );
}

fn get_late_device() -> QuantumDevice {
    get_changed_device(
        "\"scheduling_strategy\": \"asap\"",
        "\"scheduling_strategy\": \"alap\"",
    )
}

fn get_times(schedule: &TimedSchedule) -> Vec<(i64, &'static str)> {
    let get = |timed: &qrace_control::schedule::TimedOperation| {
        let name = match &timed.operation {
            PulseOperation::DragPulse { .. } => "drag",
            PulseOperation::SquarePulse { .. } => "square",
            PulseOperation::IdlePulse { .. } => "idle",
            PulseOperation::ResetClockPhase { .. } => "reset_phase",
            PulseOperation::ShiftClockPhase { .. } => "shift_phase",
            PulseOperation::LoopOperation { .. } => "loop",
            PulseOperation::MarkerPulse { .. } => "marker",
            _ => "acquisition",
        };
        ((timed.time * 1e9).round() as i64, name)
    };
    schedule.operations.iter().map(get).collect()
}

#[test]
fn as_late_as_possible_a_time_is_from_the_start_of_the_next_operation() {
    let late = get_late_device();
    let gates = r#"[{"name": "X", "qubit": "q0"}, {"name": "Measure", "qubits": ["q0"]},
        {"name": "Y", "qubit": "q0"}]"#;

    // Operations that follow one another without a gap are where they are as soon as possible,
    // and what a gate is made of is too: the reference refuses a Measure here.
    assert_eq!(
        get_times(&compile_with(gates, &late).unwrap()),
        get_times(&compile(gates).unwrap())
    );

    // The X ends 10 ns before the measurement starts, and the Y starts 20 ns before it ends.
    let apart = r#"[{"name": "X", "qubit": "q0", "rel_time": -1e-8},
        {"name": "Measure", "qubits": ["q0"], "rel_time": 2e-8}, {"name": "Y", "qubit": "q0"}]"#;
    let timed = compile_with(apart, &late).unwrap();
    assert_eq!(
        get_times(&timed),
        [
            (0, "drag"),
            (50, "reset_phase"),
            (50, "square"),
            (250, "acquisition"),
            (2130, "drag")
        ]
    );
}

#[test]
fn as_late_as_possible_a_schedule_of_a_given_length_ends_with_its_operations() {
    let boxed = r#"[{"name": "Schedule", "schedule": {"name": "box", "duration": 1e-7,
        "operations": [{"name": "X", "qubit": "q0"}]}}, {"name": "Y", "qubit": "q0"}]"#;

    let soon = compile(boxed).unwrap();
    let late = compile_with(boxed, &get_late_device()).unwrap();

    assert_eq!(get_times(&soon), [(0, "drag"), (100, "drag")]);
    assert_eq!(get_times(&late), [(60, "drag"), (100, "drag")]);
}

#[test]
fn as_late_as_possible_an_operation_placed_against_the_next_is_placed_in_one_place() {
    let late = get_late_device();
    let twice = r#"[{"name": "X", "qubit": "q0", "timing_constraints": [{"ref_schedulable": "b"}]},
        {"name": "Y", "qubit": "q0", "label": "b"}]"#;
    let error = compile_with(twice, &late).unwrap_err();
    assert_eq!(error.kind, ErrorKind::Unsupported, "{error}");
    assert_eq!(
        error.message,
        "an operation of the schedule 'test' has 'timing_constraints': with the scheduling \
         strategy 'alap' an operation that is placed against the one after it is placed in one \
         place"
    );

    // The first is placed against the second, which is placed against the first.
    let circle = r#"[{"name": "X", "qubit": "q0", "ref_op": "b", "label": "a"},
        {"name": "Y", "qubit": "q0", "label": "b", "ref_op": "c"},
        {"name": "Y", "qubit": "q0", "label": "c", "ref_op": "a", "ref_pt": "end"}]"#;
    assert!(compile_with(circle, &late).is_err());
}

#[test]
fn as_late_as_possible_a_schedule_in_order_is_timed_soon_and_then_each_moved_late() {
    let late = get_late_device();
    // The X is placed against the pulse before it, as a converted program places what
    // follows another: in order. Against its start, which is the start of the schedule.
    let in_order = r#"[{"name": "IdlePulse", "duration": 2e-7, "label": "b"},
        {"name": "X", "qubit": "q0", "label": "a", "ref_op": "b", "ref_pt": "start"},
        {"name": "Y", "qubit": "q0", "ref_op": "a"}]"#;

    assert_eq!(
        get_times(&compile(in_order).unwrap()),
        [(0, "idle"), (0, "drag"), (40, "drag")]
    );
    // Each ends where what follows it starts, the last with the schedule, which is as long.
    assert_eq!(
        get_times(&compile_with(in_order, &late).unwrap()),
        [(0, "idle"), (120, "drag"), (160, "drag")]
    );

    // One that names its own point stays where it is against what it is placed against.
    let exact = in_order.replace(
        r#""ref_pt": "start""#,
        r#""ref_pt": "start", "ref_pt_new": "start""#,
    );
    assert_eq!(
        get_times(&compile_with(&exact, &late).unwrap()),
        [(0, "idle"), (0, "drag"), (160, "drag")]
    );
}

#[test]
fn as_late_as_possible_an_operation_is_placed_against_the_next_or_in_order_and_not_both() {
    let mixed = r#"[{"name": "X", "qubit": "q0", "label": "a"},
        {"name": "Y", "qubit": "q0", "ref_op": "c"},
        {"name": "Y", "qubit": "q0", "label": "c", "ref_op": "a"}]"#;

    let error = compile_with(mixed, &get_late_device()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Unsupported, "{error}");
    assert!(
        error
            .message
            .contains("placed against one before it and another against one after it"),
        "{error}"
    );
    assert!(compile(mixed).is_ok());
}

#[test]
fn a_loop_is_its_body_pass_after_pass() {
    let looped = r#"[{"name": "X", "qubit": "q0"},
        {"name": "LoopOperation", "repetitions": 3, "rel_time": 1e-8, "label": "loop",
         "body": {"name": "Schedule", "schedule": {"name": "pass", "operations": [
            {"name": "X90", "qubit": "q0"},
            {"name": "LoopOperation", "repetitions": 2,
             "body": {"name": "IdlePulse", "duration": 2e-8}}]}}},
        {"name": "Y", "qubit": "q0"},
        {"name": "Y90", "qubit": "q0", "ref_op": "loop", "ref_pt": "center"}]"#;

    let timed = compile(looped).unwrap();

    // A pass is 80 ns; what follows the loop waits for all of it, and its center is that of
    // all its passes.
    assert_eq!(
        get_times(&timed),
        [
            (0, "drag"),
            (50, "drag"),
            (90, "idle"),
            (110, "idle"),
            (130, "drag"),
            (170, "idle"),
            (170, "drag"),
            (190, "idle"),
            (210, "drag"),
            (250, "idle"),
            (270, "idle"),
            (290, "drag"),
        ]
    );
}

/// A loop with a strategy around the body of the loop of the test above.
fn get_looped(strategy: &str) -> String {
    format!(
        r#"[{{"name": "X", "qubit": "q0"}},
        {{"name": "LoopOperation", "repetitions": 3, "rel_time": 1e-8, "label": "loop"{strategy},
         "body": {{"name": "Schedule", "schedule": {{"name": "pass", "operations": [
            {{"name": "X90", "qubit": "q0"}},
            {{"name": "Rz", "qubit": "q0", "theta": 40}},
            {{"name": "LoopOperation", "repetitions": 2{strategy},
             "body": {{"name": "IdlePulse", "duration": 2e-8}}}}]}}}}}},
        {{"name": "SetClockPhase", "clock": "q0.01", "phase": 0}},
        {{"name": "Y", "qubit": "q0"}},
        {{"name": "Y90", "qubit": "q0", "ref_op": "loop", "ref_pt": "center"}}]"#
    )
}

#[test]
fn a_loop_the_instrument_runs_is_one_operation_with_its_first_pass() {
    let unrolled = compile(&get_looped(r#", "strategy": "unrolled""#)).unwrap();
    let realtime = compile(&get_looped(r#", "strategy": "realtime""#)).unwrap();

    assert_eq!(compile(&get_looped("")).unwrap(), unrolled);
    assert_eq!(unrolled.operations.len(), 16);
    // What is around the loop is where it is with the loop written out.
    assert_eq!(
        get_times(&realtime),
        [
            (0, "drag"),
            (50, "loop"),
            (170, "drag"),
            (290, "shift_phase"),
            (290, "drag")
        ]
    );
    let PulseOperation::LoopOperation {
        repetitions,
        pass_duration,
        operations,
    } = &realtime.operations[1].operation
    else {
        panic!("{:?}", realtime.operations[1]);
    };
    assert_eq!((*repetitions, (pass_duration * 1e9).round()), (3, 80.0));
    let pass = TimedSchedule {
        operations: operations.clone(),
        ..realtime.clone()
    };
    assert_eq!(
        get_times(&pass),
        [(50, "drag"), (90, "shift_phase"), (90, "loop")]
    );
    // Three passes shifted the phase by -40 degrees each: setting it to 0 is a shift of 120,
    // with either strategy.
    for timed in [&unrolled, &realtime] {
        let shifts: Vec<f64> = timed
            .operations
            .iter()
            .filter_map(|timed| match &timed.operation {
                PulseOperation::ShiftClockPhase { phase_shift, .. } if timed.time > 2.8e-7 => {
                    Some(*phase_shift)
                }
                _ => None,
            })
            .collect();
        assert_eq!(shifts, [120.0]);
    }
    let json = serde_json::to_string(&realtime).unwrap();
    assert_eq!(TimedSchedule::from_json(&json).unwrap(), realtime);
}

#[test]
fn a_loop_the_instrument_runs_may_measure_and_play_on_the_result() {
    let get_loop = |shift: &str| {
        format!(
            r#"[{{"name": "LoopOperation", "repetitions": 3, "strategy": "realtime",
                "body": {{"name": "Schedule", "schedule": {{"name": "pass", "operations": [
                    {FEEDBACK_MEASURE},
                    {{"name": "ConditionalOperation", "feedback_trigger_label": "q0", "rel_time": 364e-9,
                      "body": {{"name": "{shift}", "qubit": "q0"}}}},
                    {{"name": "IdlePulse", "duration": 100e-9}}]}}}}}},
               {{"name": "SetClockPhase", "clock": "q0.01", "phase": 0}}]"#
        )
    };

    let timed = compile(&get_loop("X")).unwrap();
    // What the phase is after a conditional that shifts it depends on what is measured.
    let shifted = compile(&get_loop("Z")).unwrap_err();

    let PulseOperation::LoopOperation { operations, .. } = &timed.operations[0].operation else {
        panic!("{:?}", timed.operations[0]);
    };
    let pass = TimedSchedule {
        operations: operations.clone(),
        ..timed.clone()
    };
    let conditionals = get_conditionals(&pass);
    assert_eq!(conditionals.len(), 1, "{pass:?}");
    let (start, duration, played) = &conditionals[0];
    assert_eq!(
        (*duration, played.as_slice()),
        (44, &[(*start, "drag")][..])
    );
    let measured: Vec<bool> = operations
        .iter()
        .map(|inner| {
            qrace_control::schedule::get_feedback_trigger_label(&inner.operation).is_some()
        })
        .collect();
    assert!(measured.contains(&true), "{pass:?}");
    assert_eq!(shifted.kind, ErrorKind::InvalidInput, "{shifted}");
    assert!(
        shifted.message.contains(
            "a SetClockPhase of the clock 'q0.01' follows a ConditionalOperation that shifts \
             its phase"
        ),
        "{shifted}"
    );
}

#[test]
fn a_loop_the_instrument_cannot_run_is_refused() {
    let get_loop = |body: &str| {
        format!(
            r#"[{FEEDBACK_MEASURE},
                {{"name": "LoopOperation", "repetitions": 2, "strategy": "realtime", "rel_time": 364e-9,
                  "body": {body}}}]"#
        )
    };
    let cases = [
        (
            get_loop(r#"{"name": "SetClockPhase", "clock": "q0.01", "phase": 30}"#),
            ErrorKind::Unsupported,
            "a SetClockPhase of the clock 'q0.01' in a loop with the strategy 'realtime' is not \
             implemented",
        ),
        (
            get_loop(r#"{"name": "Rz", "qubit": "q0", "theta": 30}"#),
            ErrorKind::InvalidInput,
            "a pass of operation 3, a LoopOperation, lasts 0 s",
        ),
        (
            format!(
                r#"[{FEEDBACK_MEASURE},
                    {{"name": "ConditionalOperation", "feedback_trigger_label": "q0", "rel_time": 364e-9,
                      "body": {{"name": "LoopOperation", "repetitions": 2, "strategy": "realtime",
                                "body": {{"name": "X", "qubit": "q0"}}}}}}]"#
            ),
            ErrorKind::Unsupported,
            "operation 0 of operation 3 is a LoopOperation in a ConditionalOperation, which is \
             not implemented; a loop that is written out can be in one",
        ),
    ];

    for (operations, kind, part) in cases {
        let error = compile(&operations).unwrap_err();

        assert_eq!(error.kind, kind, "{error}");
        assert!(error.message.contains(part), "no {part:?} in: {error}");
    }
    // One pass is no loop, and neither is a schedule that is repeated.
    let once = r#"[{"name": "LoopOperation", "repetitions": 1, "strategy": "realtime",
        "body": {"name": "X", "qubit": "q0"}}]"#;
    assert_eq!(get_times(&compile(once).unwrap()), [(0, "drag")]);
}

#[test]
fn an_inner_schedule_with_repetitions_is_a_loop_of_it() {
    let get = |inner: &str| {
        format!(r#"[{{"name": "X", "qubit": "q0"}}, {inner}, {{"name": "Y", "qubit": "q0"}}]"#)
    };
    let schedule = r#"{"name": "inner", "duration": 1e-7, "operations": [{"name": "Measure", "qubits": ["q0"],
        "acq_label": "m", "device_overrides": {"pulse_duration": 4e-8, "acq_duration": 4e-8, "acq_delay": 0}}]}"#;
    let repeated = schedule.replacen('{', r#"{"repetitions": 3, "#, 1);
    let looped = format!(
        r#"{{"name": "LoopOperation", "repetitions": 3, "body": {{"name": "Schedule", "schedule": {schedule}}}}}"#
    );

    let timed = compile(&get(&format!(
        r#"{{"name": "Schedule", "schedule": {repeated}}}"#
    )))
    .unwrap();

    assert_eq!(timed, compile(&get(&looped)).unwrap());
    // Each pass lasts what the schedule is given, and has an acquisition of its own.
    assert_eq!(
        get_times(&timed),
        [
            (0, "drag"),
            (40, "reset_phase"),
            (40, "square"),
            (40, "acquisition"),
            (140, "reset_phase"),
            (140, "square"),
            (140, "acquisition"),
            (240, "reset_phase"),
            (240, "square"),
            (240, "acquisition"),
            (340, "drag"),
        ]
    );
}

#[test]
fn a_loop_that_cannot_be_done_is_refused() {
    assert_refused(
        compile(
            r#"[{"name": "LoopOperation", "repetitions": 0, "body": {"name": "X", "qubit": "q0"}}]"#,
        ),
        &["a LoopOperation is done at least once", "'repetitions' 0"],
    );
    assert_refused(
        compile(
            r#"[{"name": "Schedule", "schedule": {"name": "inner", "repetitions": 0,
            "operations": [{"name": "X", "qubit": "q0"}]}}]"#,
        ),
        &[
            "the schedule 'inner'",
            "run at least once; 'repetitions' is 0",
        ],
    );
    // Too long to write out, and refused before it is.
    let long = r#"[{"name": "LoopOperation", "repetitions": 4000000000, "body":
        {"name": "LoopOperation", "repetitions": 4000000000, "body": {"name": "X", "qubit": "q0"}}}]"#;
    assert_refused(
        compile(long),
        &["the schedule 'test' is more than 1000000 operations with its loops written out"],
    );
    let most = r#"[{"name": "LoopOperation", "repetitions": 1000000, "body": {"name": "X", "qubit": "q0"}}]"#;
    assert_eq!(compile(most).unwrap().operations.len(), 1_000_000);
    assert_refused(
        compile(&most.replace("1000000", "1000001")),
        &["more than 1000000"],
    );

    for (operations, part) in [
        (
            r#"[{"name": "LoopOperation", "body": {"name": "X", "qubit": "q0"}}]"#,
            "missing field `repetitions`",
        ),
        (
            r#"[{"name": "LoopOperation", "repetitions": 2}]"#,
            "missing field `body`",
        ),
        (
            r#"[{"name": "LoopOperation", "repetitions": -1, "body": {"name": "X", "qubit": "q0"}}]"#,
            "LoopOperation",
        ),
        (
            r#"[{"name": "LoopOperation", "repetitions": 2, "strategy": "sometimes", "body": {"name": "X", "qubit": "q0"}}]"#,
            "unknown variant `sometimes`",
        ),
        (
            r#"[{"name": "LoopOperation", "repetitions": 2, "body": {"name": "X9", "qubit": "q0"}}]"#,
            "there is no operation named 'X9'",
        ),
    ] {
        assert_refused(compile(operations), &[part]);
    }
}

#[test]
fn a_loop_survives_a_round_trip_through_json() {
    let mut inner = Schedule::new("inner", 2);
    inner.add(GateOperation::X(QubitGate::new("q0")));
    let mut schedule = Schedule::new("test", 1);
    schedule
        .add(LoopOperation::new(LoopOperation::new(inner, 3), 4))
        .rel_time = 1e-8;

    let json = serde_json::to_string(&schedule).unwrap();

    assert_eq!(Schedule::from_json(&json).unwrap(), schedule);
    assert!(
        json.contains(r#"{"rel_time":1e-8,"name":"LoopOperation","body":{"name":"LoopOperation","body":{"name":"Schedule","schedule":{"name":"inner","repetitions":2,"#),
        "{json}"
    );
    assert_eq!(
        compile_to_device(&schedule, &get_device())
            .unwrap()
            .operations
            .len(),
        24
    );
}

const FEEDBACK_MEASURE: &str = r#"{"name": "Measure", "qubits": ["q0"], "feedback_trigger_label": "q0",
    "acq_protocol": "ThresholdedIQIntegration"}"#;

/// The conditionals of a timed schedule: when each starts and how long it lasts, in
/// nanoseconds, and the times and names of what it plays.
#[allow(clippy::type_complexity)]
fn get_conditionals(schedule: &TimedSchedule) -> Vec<(i64, i64, Vec<(i64, &'static str)>)> {
    let conditionals = schedule.operations.iter().filter_map(|timed| {
        let PulseOperation::ConditionalOperation {
            duration,
            operations,
            ..
        } = &timed.operation
        else {
            return None;
        };
        let body = TimedSchedule {
            operations: operations.clone(),
            ..schedule.clone()
        };
        let as_nanoseconds = |seconds: f64| (seconds * 1e9).round() as i64;
        Some((
            as_nanoseconds(timed.time),
            as_nanoseconds(*duration),
            get_times(&body),
        ))
    });
    conditionals.collect()
}

#[test]
fn a_conditional_lasts_its_body_and_the_time_the_hardware_needs() {
    let operations = format!(
        r#"[{FEEDBACK_MEASURE},
            {{"name": "ConditionalOperation", "feedback_trigger_label": "q0", "rel_time": 364e-9,
              "body": {{"name": "Schedule", "schedule": {{"operations": [
                  {{"name": "X", "qubit": "q0"}},
                  {{"name": "IdlePulse", "duration": 12e-9}},
                  {{"name": "Rz", "qubit": "q0", "theta": 90}},
                  {{"name": "Y90", "qubit": "q0"}}]}}}}}},
            {{"name": "X", "qubit": "q0"}}]"#
    );

    let schedule = compile(&operations).unwrap();

    // The measurement is 2100 ns, each pulse 40 ns, and the conditional 4 ns more than its body.
    assert_eq!(
        get_conditionals(&schedule),
        [(
            2464,
            96,
            vec![
                (2464, "drag"),
                (2504, "idle"),
                (2516, "shift_phase"),
                (2516, "drag")
            ]
        )]
    );
    let times = get_times(&schedule);
    assert_eq!(times.last(), Some(&(2560, "drag")));
    let label =
        qrace_control::schedule::get_feedback_trigger_label(&schedule.operations[2].operation);
    assert_eq!(label, Some("q0"));
    assert_eq!((HARDWARE_BUFFER_TIME, TRIGGER_DELAY), (4e-9, 364e-9));
}

#[test]
fn a_conditional_reset_is_a_measurement_and_an_x_on_what_it_came_to() {
    let reset = r#"[{"name": "ConditionalReset", "qubit": "q0", "acq_label": "herald"}]"#;
    let written = format!(
        r#"[{{"name": "Measure", "qubits": ["q0"], "feedback_trigger_label": "q0",
              "acq_protocol": "ThresholdedIQIntegration", "acq_label": "herald"}},
            {{"name": "ConditionalOperation", "feedback_trigger_label": "q0", "rel_time": {TRIGGER_DELAY},
              "body": {{"name": "X", "qubit": "q0"}}}}]"#
    );

    let schedule = compile(reset).unwrap();

    assert_eq!(schedule.operations, compile(&written).unwrap().operations);
    assert_eq!(
        get_conditionals(&schedule),
        [(2464, 44, vec![(2464, "drag")])]
    );
    let in_loop = r#"[{"name": "LoopOperation", "repetitions": 3,
        "body": {"name": "ConditionalReset", "qubit": "q0"}}]"#;
    let starts: Vec<i64> = get_conditionals(&compile(in_loop).unwrap())
        .iter()
        .map(|(start, ..)| *start)
        .collect();
    assert_eq!(starts, [2464, 4972, 7480]);
}

#[test]
fn a_conditional_survives_a_round_trip_through_json() {
    let mut body = Schedule::new("body", 1);
    body.add(GateOperation::X(QubitGate::new("q0")));
    let mut schedule = Schedule::new("test", 1);
    schedule.add(GateOperation::ConditionalReset {
        qubit: "q0".to_owned(),
        acq_label: None,
        average_segment_repetitions: false,
    });
    schedule.add(ConditionalOperation::new(body, "q0")).rel_time = 1e-8;

    let json = serde_json::to_string(&schedule).unwrap();
    let timed = compile_to_device(&schedule, &get_device()).unwrap();
    let timed_json = serde_json::to_string(&timed).unwrap();

    assert_eq!(Schedule::from_json(&json).unwrap(), schedule);
    assert!(
        json.contains(r#"{"rel_time":1e-8,"name":"ConditionalOperation","body":{"name":"Schedule","schedule":{"name":"body","#),
        "{json}"
    );
    assert!(json.contains(r#""feedback_trigger_label":"q0"}"#), "{json}");
    assert_eq!(TimedSchedule::from_json(&timed_json).unwrap(), timed);
    assert!(
        timed_json
            .contains(r#""name":"ConditionalOperation","feedback_trigger_label":"q0","duration":"#),
        "{timed_json}"
    );
}

#[test]
fn a_conditional_on_several_labels_keeps_them_and_its_operator() {
    let both = ConditionalOperation::on(
        GateOperation::X(QubitGate::new("q0")),
        &["q0".to_owned(), "q1".to_owned()],
        TriggerOperator::And,
    );
    let mut schedule = Schedule::new("test", 1);
    schedule.add(GateOperation::ConditionalReset {
        qubit: "q0".to_owned(),
        acq_label: None,
        average_segment_repetitions: false,
    });
    schedule.add(both);

    let json = serde_json::to_string(&schedule).unwrap();
    let timed = compile_to_device(&schedule, &get_device()).unwrap();
    let timed_json = serde_json::to_string(&timed).unwrap();

    assert_eq!(Schedule::from_json(&json).unwrap(), schedule);
    let fields = r#""feedback_trigger_label":"q0","other_feedback_trigger_labels":["q1"],"feedback_trigger_operator":"and""#;
    assert!(json.contains(fields), "{json}");
    assert_eq!(TimedSchedule::from_json(&timed_json).unwrap(), timed);
    assert!(timed_json.contains(fields), "{timed_json}");
    // One on a single label that is 1 is written as qblox-scheduler writes it.
    assert_eq!(json.matches("feedback_trigger_operator").count(), 1);
    assert_eq!(timed_json.matches("feedback_trigger_operator").count(), 1);
}

#[test]
fn a_conditional_on_labels_its_operator_is_not_for_is_refused() {
    let conditional = |fields: &str| {
        format!(
            r#"[{FEEDBACK_MEASURE}, {{"name": "ConditionalOperation", "feedback_trigger_label": "q0",
                "body": {{"name": "X", "qubit": "q0"}}, {fields}}}]"#
        )
    };
    let cases = [
        (
            r#""other_feedback_trigger_labels": ["q1", "q0"]"#,
            "the label 'q0' twice",
        ),
        (
            r#""other_feedback_trigger_labels": ["q1", ""]"#,
            "an empty label among its 'other_feedback_trigger_labels'",
        ),
        (
            r#""feedback_trigger_operator": "xor""#,
            "the operator 'xor' or 'xnor' and one label in all; either is on two labels",
        ),
        (
            r#""feedback_trigger_operator": "xnor", "other_feedback_trigger_labels": ["q1", "q2"]"#,
            "the operator 'xor' or 'xnor' and 3 labels in all",
        ),
    ];
    for (fields, part) in cases {
        assert_refused(compile(&conditional(fields)), &[part]);
    }
    let unknown = compile(&conditional(r#""feedback_trigger_operator": "nxor""#)).unwrap_err();
    assert_eq!(unknown.kind, ErrorKind::InvalidInput, "{unknown}");
}

#[test]
fn a_conditional_that_cannot_be_is_refused() {
    let conditional = |fields: &str| {
        format!(r#"[{FEEDBACK_MEASURE}, {{"name": "ConditionalOperation", {fields}}}]"#)
    };
    let x = r#"{"name": "X", "qubit": "q0"}"#;
    let cases = [
        (
            conditional(&format!(r#""body": {x}"#)),
            &["ConditionalOperation", "`feedback_trigger_label`"][..],
        ),
        (
            conditional(&format!(r#""body": {x}, "feedback_trigger_label": """#)),
            &["ConditionalOperation with no 'feedback_trigger_label'"][..],
        ),
        (
            conditional(r#""feedback_trigger_label": "q0""#),
            &["ConditionalOperation", "`body`"][..],
        ),
        (
            conditional(&format!(
                r#""feedback_trigger_label": "q0", "duration": 2e-8, "operations": [{x}]"#
            )),
            &["'operations'", "not timed", "'body'"][..],
        ),
        (
            r#"[{"name": "Measure", "qubits": ["q0"], "feedback_trigger_label": "q0"}]"#.to_owned(),
            &[
                "Measure",
                "'feedback_trigger_label'",
                "ThresholdedIQIntegration",
            ][..],
        ),
        (
            conditional(&format!(
                r#""feedback_trigger_label": "q0", "body": {{"name": "Schedule", "schedule":
                   {{"operations": [{x}, {{"name": "ShiftClockPhase", "clock": "q0.01", "phase_shift": 90}}]}}}}}},
                   {{"name": "SetClockPhase", "clock": "q0.01", "phase": 0"#
            )),
            &[
                "SetClockPhase of the clock 'q0.01' follows a ConditionalOperation",
                "Reset the phase",
            ][..],
        ),
    ];
    for (operations, parts) in &cases {
        assert_refused(compile(operations), parts);
    }

    let unsupported = [
        (
            conditional(&format!(
                r#""feedback_trigger_label": "q0", "body": {{"name": "ConditionalOperation",
                   "feedback_trigger_label": "q0", "body": {x}}}"#
            )),
            "ConditionalOperation in a ConditionalOperation",
        ),
        (
            conditional(
                r#""feedback_trigger_label": "q0", "body":
                   {"name": "SetClockPhase", "clock": "q0.01", "phase": 0}"#,
            ),
            "SetClockPhase of the clock 'q0.01' in a ConditionalOperation",
        ),
    ];
    for (operations, part) in &unsupported {
        let error = compile(operations).unwrap_err();
        assert_eq!(error.kind, ErrorKind::Unsupported, "{error}");
        assert!(error.message.contains(part), "no '{part}' in: {error}");
    }
}

#[test]
fn the_phase_of_a_clock_is_set_after_a_conditional_once_it_is_reset() {
    let operations = format!(
        r#"[{FEEDBACK_MEASURE},
            {{"name": "ConditionalOperation", "feedback_trigger_label": "q0", "rel_time": 364e-9,
              "body": {{"name": "ShiftClockPhase", "clock": "q0.01", "phase_shift": 90}}}},
            {{"name": "ResetClockPhase", "clock": "q0.01"}},
            {{"name": "SetClockPhase", "clock": "q0.01", "phase": 30}}]"#
    );

    let schedule = compile(&operations).unwrap();

    let last = &schedule.operations.last().unwrap().operation;
    let PulseOperation::ShiftClockPhase { phase_shift, .. } = last else {
        panic!("{last:?}");
    };
    assert_eq!(*phase_shift, 30.0);
    // One that only sets a phase lasts the time the hardware needs.
    assert_eq!(
        get_conditionals(&schedule),
        [(2464, 4, vec![(2464, "shift_phase")])]
    );
}

#[test]
fn a_schedule_is_run_at_least_once() {
    let text = r#"{"repetitions": 0, "operations": [{"name": "X", "qubit": "q0"}]}"#;
    let mut schedule = Schedule::from_json(&text.replace("0,", "1,")).unwrap();
    schedule.repetitions = 0;

    // Refused when it is read, and when one built in code is compiled.
    for error in [
        Schedule::from_json(text).unwrap_err(),
        compile_to_device(&schedule, &get_device()).unwrap_err(),
    ] {
        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains("repetitions"), "{error}");
    }
}

#[test]
fn a_long_schedule_compiles() {
    let gates = vec![r#"{"name": "X90", "qubit": "q0"}"#; 20_000].join(",");

    let timed = compile(&format!("[{gates}]")).unwrap();

    assert_eq!(timed.operations.len(), 20_000);
    assert!(
        timed
            .operations
            .windows(2)
            .all(|pair| pair[0].time < pair[1].time)
    );
}

#[test]
fn a_number_that_is_not_finite_never_leaves_the_compiler() {
    // 1.7e308 times 180 is more than a number holds.
    let overflowing =
        compile(r#"[{"name": "X", "qubit": "q0", "device_overrides": {"amp180": 1.7e308}}]"#);
    assert_refused(
        overflowing,
        &["'amplitude' of operation 0", "not a finite number"],
    );

    let cases = [
        r#"[{"name": "Rxy", "theta": 1e308, "phi": 0, "qubit": "q0"}]"#,
        r#"[{"name": "Rz", "theta": 1e308, "qubit": "q0"}]"#,
        r#"[{"name": "X", "qubit": "q0", "rel_time": 1e300},
            {"name": "X", "qubit": "q0", "rel_time": -1e300}]"#,
        r#"[{"name": "X", "qubit": "q0", "device_overrides": {"beta": 1e308, "amp180": 1e308}}]"#,
    ];
    for operations in cases {
        let Ok(timed) = compile(operations) else {
            continue;
        };
        let text = serde_json::to_string(&timed).unwrap();
        // A number that is not finite is written as null.
        assert_eq!(
            TimedSchedule::from_json(&text).unwrap(),
            timed,
            "{operations}"
        );
    }
}

#[test]
fn a_refusal_says_what_is_wrong_and_what_to_do() {
    let wrong_type =
        compile(r#"[{"name": "X", "qubit": "q0", "device_overrides": {"amp180": "much"}}]"#);
    assert_refused(
        wrong_type,
        &["X on 'q0' overrides 'amp180' with \"much\", which is not a number"],
    );
    let no_name = compile(r#"[{"qubit": "q0"}]"#);
    assert_refused(
        no_name,
        &["an operation has no 'name', or one that is not text"],
    );
    for label in ["1.5", "true", "[1]"] {
        let operations =
            format!(r#"[{{"name": "Measure", "qubits": ["q0"], "acq_label": {label}}}]"#);
        assert_refused(
            compile(&operations),
            &["an acquisition label that is text or a whole number"],
        );
    }
    let timed = compile(r#"[{"name": "X", "qubit": "q0", "time": 0}]"#);
    assert_refused(
        timed,
        &[
            "unknown field `time`",
            "a timed schedule is not compiled with a device configuration",
        ],
    );
    let gates = TimedSchedule::from_json(r#"{"operations": [{"name": "X", "qubit": "q0"}]}"#);
    assert_refused(
        gates,
        &[
            "missing field `time`",
            "is compiled to a timed schedule with a device configuration first",
        ],
    );

    // A clock whose frequency is not set names the value that sets it.
    let device = get_changed_device("\"f01\": 5100000000.0", "\"f01\": NaN");
    let no_frequency = compile_with(r#"[{"name": "X", "qubit": "q0"}]"#, &device);
    assert_refused(
        no_frequency,
        &[
            "the clock 'q0.01'",
            "set 'clock_freqs.f01' of 'q0' in the device configuration",
        ],
    );

    // A schedule without a name is not called ''.
    let unnamed = |operations: &str| {
        let schedule = Schedule::from_json(&format!(r#"{{"operations": {operations}}}"#))?;
        compile_to_device(&schedule, &get_device())
    };
    assert_refused(unnamed("[]"), &["the schedule has no operations"]);
    let circle = r#"[{"name": "X", "qubit": "q0", "label": "a", "ref_op": "b"},
                     {"name": "X", "qubit": "q0", "label": "b", "ref_op": "a"}]"#;
    assert_refused(unnamed(circle), &["operations of the schedule are placed"]);
    assert_refused(
        compile(circle),
        &["operations of the schedule 'test' are placed"],
    );
}
