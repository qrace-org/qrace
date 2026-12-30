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

//! Gates on two qubits, and operations placed against several others.

use qrace_control_error::{Detail, Error, ErrorKind, Position};
use qrace_control_qasm::parse;
use qrace_control_schedule::{
    ConversionOptions, GateOperation, QuantumDevice, QubitGate, ReferencePoint, Schedule,
    TimedSchedule, TimingConstraint, TwoQubitGate, compile_to_device, convert_to_schedule_with,
};

const DEVICE: &str = include_str!("../../../../tests/reference/devices/two_qubits.json");

fn get_device() -> QuantumDevice {
    QuantumDevice::from_json(DEVICE).unwrap()
}

/// The device with one text of its file replaced by another.
fn get_changed_device(from: &str, to: &str) -> Result<QuantumDevice, Error> {
    assert!(DEVICE.contains(from), "the device file has no {from}");
    QuantumDevice::from_json(&DEVICE.replace(from, to))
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

fn assert_refused(result: Result<impl std::fmt::Debug, Error>, parts: &[&str]) {
    let error = result.unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    for part in parts {
        assert!(error.message.contains(part), "no '{part}' in: {error}");
    }
}

/// The start of each operation in nanoseconds, with its name.
fn get_starts(timed: &TimedSchedule) -> Vec<(i64, String)> {
    timed
        .operations
        .iter()
        .map(|timed| {
            let name = serde_json::to_value(&timed.operation).unwrap()["name"]
                .as_str()
                .unwrap()
                .to_owned();
            ((timed.time * 1e9).round() as i64, name)
        })
        .collect()
}

#[test]
fn a_cnot_is_a_cz_between_hadamards_on_the_target() {
    let cnot = compile(r#"[{"name": "CNOT", "qC": "q0", "qT": "q1"}]"#).unwrap();

    let by_hand = compile(
        r#"[{"name": "H", "qubits": ["q1"]},
            {"name": "CZ", "qC": "q0", "qT": "q1"},
            {"name": "H", "qubits": ["q1"]}]"#,
    )
    .unwrap();
    assert_eq!(cnot, by_hand);
    assert_eq!(
        get_starts(&cnot),
        [
            (0, "ShiftClockPhase".to_owned()),
            (0, "DRAGPulse".to_owned()),
            (20, "SquarePulse".to_owned()),
            (20, "ShiftClockPhase".to_owned()),
            (20, "ShiftClockPhase".to_owned()),
            (60, "ShiftClockPhase".to_owned()),
            (60, "DRAGPulse".to_owned()),
        ]
    );
}

#[test]
fn a_cnot_the_other_way_round_turns_the_other_qubit() {
    let timed = compile(
        r#"[{"name": "CNOT", "qC": "q1", "qT": "q0",
             "device_overrides": {"square_amp": 0.3}}]"#,
    )
    .unwrap();

    let operations = serde_json::to_value(&timed.operations).unwrap();
    // The Hadamards are on q0, and the flux pulse stays on the edge's parent, q0.
    assert_eq!(operations[1]["port"], "q0:mw");
    assert_eq!(operations[2]["port"], "q0:fl");
    assert_eq!(operations[2]["amplitude"], 0.3);
    assert_eq!(operations[6]["port"], "q0:mw");
}

#[test]
fn a_cz_uses_the_edge_whichever_way_it_is_written() {
    let device = get_changed_device(
        r#""parent_element_name": "q0",
      "child_element_name": "q1","#,
        r#""parent_element_name": "q1",
      "child_element_name": "q0","#,
    )
    .unwrap();

    let timed = compile_with(r#"[{"name": "CZ", "qC": "q0", "qT": "q1"}]"#, &device).unwrap();

    let operations = serde_json::to_value(&timed.operations).unwrap();
    assert_eq!(operations[0]["port"], "q1:fl");
    assert_eq!(operations[1]["clock"], "q1.01");
    assert_eq!(operations[1]["phase_shift"], 10.0);
    assert_eq!(operations[2]["clock"], "q0.01");
    assert_eq!(operations[2]["phase_shift"], 11.0);
}

/// The device with edges of these names, parents, children and amplitudes in place of its own.
fn get_device_with_edges(edges: &[(&str, &str, &str, f64)]) -> QuantumDevice {
    // The file has numbers that are not JSON, so it is changed as text.
    let start = DEVICE.find(r#""edges": {"#).unwrap();
    let end = DEVICE.find(r#""cfg_sched_repetitions""#).unwrap();
    let edges: Vec<String> = edges
        .iter()
        .map(|(name, parent, child, amplitude)| {
            format!(
                r#""{name}": {{"parent_element_name": "{parent}", "child_element_name": "{child}",
                "cz": {{"square_amp": {amplitude}, "square_duration": 4e-08, "name": "cz"}},
                "edge_type": "CompositeSquareEdge", "name": "{name}"}}"#
            )
        })
        .collect();
    let device = format!(
        r#"{}"edges": {{{}}}, {}"#,
        &DEVICE[..start],
        edges.join(", "),
        &DEVICE[end..]
    );
    QuantumDevice::from_json(&device).unwrap()
}

#[test]
fn of_several_edges_on_a_pair_the_one_named_after_it_is_used() {
    let cz = r#"[{"name": "CZ", "qC": "q0", "qT": "q1"}]"#;
    let get_amplitude = |device: &QuantumDevice, operations: &str| {
        let timed = compile_with(operations, device).unwrap();
        serde_json::to_value(&timed.operations).unwrap()[0]["amplitude"].clone()
    };

    // qblox-scheduler finds the edge of a gate by the name `<parent>_<child>`.
    let device = get_device_with_edges(&[("a", "q0", "q1", 0.5), ("q0_q1", "q0", "q1", 0.1)]);
    assert_eq!(get_amplitude(&device, cz), 0.1);

    // An edge from the control to the target is used before one the other way round.
    let device = get_device_with_edges(&[("q0_q1", "q0", "q1", 0.1), ("q1_q0", "q1", "q0", 0.3)]);
    assert_eq!(get_amplitude(&device, cz), 0.1);
    let reversed = r#"[{"name": "CZ", "qC": "q1", "qT": "q0"}]"#;
    assert_eq!(get_amplitude(&device, reversed), 0.3);

    // With no edge of that name, which of them is meant cannot be told.
    let device = get_device_with_edges(&[("a", "q0", "q1", 0.5), ("b", "q0", "q1", 0.1)]);
    assert_refused(
        compile_with(cz, &device),
        &["CZ is on 'q0' and 'q1'", "the edges a, b join", "'q0_q1'"],
    );
}

#[test]
fn a_phase_correction_the_edge_does_not_set_is_zero() {
    let device = get_changed_device(r#""parent_phase_correction": 10,"#, "").unwrap();

    let timed = compile_with(r#"[{"name": "CZ", "qC": "q0", "qT": "q1"}]"#, &device).unwrap();

    let operations = serde_json::to_value(&timed.operations).unwrap();
    assert_eq!(operations[1]["phase_shift"], 0.0);
    assert_eq!(operations[2]["phase_shift"], 11.0);
}

#[test]
fn a_gate_on_two_qubits_that_cannot_be_done_is_refused() {
    assert_refused(
        compile(r#"[{"name": "CZ", "qC": "q0", "qT": "q0"}]"#),
        &["the gate CZ on the qubit 'q0' twice"],
    );
    assert_refused(
        compile(r#"[{"name": "CNOT", "qC": "q0", "qT": "q7"}]"#),
        &["CNOT is on 'q7', which is not an element", "q0, q1"],
    );
    assert_refused(
        compile(r#"[{"name": "CZ", "qC": "q0", "qT": "q1", "device_overrides": {"amp180": 1}}]"#),
        &["CZ has no 'amp180' to override", "square_amp"],
    );
    assert_refused(
        compile(
            r#"[{"name": "CZ", "qC": "q0", "qT": "q1",
                 "device_overrides": {"square_amp": "much"}}]"#,
        ),
        &["CZ on 'q0_q1' overrides 'square_amp' with \"much\", which is not a number"],
    );
    assert_refused(
        compile(r#"[{"name": "CZ", "qC": "q0"}]"#),
        &["missing field `qT`"],
    );
    assert_refused(
        compile(r#"[{"name": "CZ", "qubits": ["q0", "q1"]}]"#),
        &["unknown field `qubits`"],
    );
}

#[test]
fn a_cz_needs_an_edge_with_an_amplitude_and_a_duration() {
    let without_edges = get_changed_device(r#""edges": {"#, r#""no_edges": {"#);
    assert_refused(without_edges, &["no_edges"]);

    let mut device = get_device();
    device.edges.clear();
    assert_refused(
        compile_with(r#"[{"name": "CZ", "qC": "q0", "qT": "q1"}]"#, &device),
        &["CZ is on 'q0' and 'q1', which no edge of the device configuration joins; it has none"],
    );

    for (value, path) in [
        (r#""square_amp": 0.1,"#, "cz.square_amp"),
        (r#""square_duration": 4e-08,"#, "cz.square_duration"),
    ] {
        let device = get_changed_device(value, "").unwrap();
        assert_refused(
            compile_with(r#"[{"name": "CNOT", "qC": "q1", "qT": "q0"}]"#, &device),
            &[&format!(
                "CNOT on 'q0_q1' needs '{path}', which the device configuration does not set"
            )],
        );
        // The gate's own value does instead.
        let key = path.trim_start_matches("cz.");
        let operations = format!(
            r#"[{{"name": "CZ", "qC": "q0", "qT": "q1", "device_overrides": {{"{key}": 6e-8}}}}]"#
        );
        compile_with(&operations, &device).unwrap();
    }
}

#[test]
fn a_gate_of_a_program_on_two_qubits_without_an_edge_is_refused_where_it_is() {
    let mut options = ConversionOptions::default();
    let mut device = get_device();
    device.edges.clear();
    options.device = Some(device);
    options.should_check_edges = true;
    let convert = |program: &str| convert_to_schedule_with(&parse(program).unwrap(), &options);

    for (program, gate, line, column) in [
        ("x $0;\n  cz $0, $1;", "CZ", 2, 3),
        ("cx $0, $1;", "CNOT", 1, 1),
        ("x $0;\nctrl @ y $0, $1;", "CNOT", 2, 1),
        ("gate g a, b {\n cz a, b; }\ng $0, $1;", "CZ", 3, 1),
        ("for int i in [0:1] {\ncz $0, $1; }", "CZ", 2, 1),
    ] {
        let error = convert(program).unwrap_err();

        assert_eq!(error.position, Some(Position { line, column }), "{program}");
        let detail = Detail::UncoupledQubits {
            gate: gate.to_owned(),
            qubits: ["q0".to_owned(), "q1".to_owned()],
        };
        assert_eq!(error.detail.as_deref(), Some(&detail));
    }
    // What a calibration does instead of the gate needs no edge.
    convert("defcalgrammar \"openpulse\";\ndefcal cz $0, $1 { }\ncz $0, $1;").unwrap();
}

#[test]
fn an_edge_that_joins_nothing_is_refused() {
    assert_refused(
        get_changed_device(
            r#""child_element_name": "q1""#,
            r#""child_element_name": "q5""#,
        ),
        &[
            "the edge 'q0_q1'",
            "joins 'q0' and 'q5', and 'q5' is not an element of it",
        ],
    );
    assert_refused(
        get_changed_device(
            r#""child_element_name": "q1""#,
            r#""child_element_name": "q0""#,
        ),
        &["the edge 'q0_q1'", "joins 'q0' to itself"],
    );
    assert_refused(
        get_changed_device(r#""name": "q0_q1""#, r#""name": "q1_q0""#),
        &["has the edge 'q1_q0' under 'q0_q1'"],
    );
}

#[test]
fn an_operation_starts_at_the_latest_of_the_places_it_may_go() {
    let mut schedule = Schedule::new("test", 1);
    schedule.add(GateOperation::X(QubitGate::new("q0"))).label = Some("a".to_owned());
    let other = schedule.add(GateOperation::X(QubitGate::new("q1")));
    other.label = Some("b".to_owned());
    other.ref_op = Some("a".to_owned());
    other.ref_pt = Some(ReferencePoint::Start);
    let both = schedule.add(GateOperation::Cz(TwoQubitGate::new("q0", "q1")));
    both.ref_op = Some("b".to_owned());
    both.timing_constraints.push(TimingConstraint {
        ref_schedulable: Some("a".to_owned()),
        ..TimingConstraint::default()
    });

    let timed = compile_to_device(&schedule, &get_device()).unwrap();

    // q0's X takes 40 ns and q1's 20 ns: the CZ waits for the longer.
    assert_eq!(
        get_starts(&timed)[..3],
        [
            (0, "DRAGPulse".to_owned()),
            (0, "DRAGPulse".to_owned()),
            (40, "SquarePulse".to_owned())
        ]
    );
    let json = serde_json::to_string(&schedule).unwrap();
    assert!(
        json.contains(r#""timing_constraints":[{"ref_schedulable":"a"}]"#),
        "{json}"
    );
    assert!(
        json.contains(r#""name":"CZ","qC":"q0","qT":"q1""#),
        "{json}"
    );
    assert_eq!(Schedule::from_json(&json).unwrap(), schedule);
}

#[test]
fn a_constraint_that_cannot_be_met_is_refused() {
    assert_refused(
        compile(
            r#"[{"name": "X", "qubit": "q0", "label": "a",
                 "timing_constraints": [{"ref_schedulable": "a"}]}]"#,
        ),
        &["placed against each other in a circle"],
    );
    assert_refused(
        compile(
            r#"[{"name": "X", "qubit": "q0", "timing_constraints": [{"ref_schedulable": "z"}]}]"#,
        ),
        &["placed against 'z', a label no operation of it has"],
    );
    assert_refused(
        compile(r#"[{"name": "X", "qubit": "q0", "timing_constraints": [{"ref_op": "a"}]}]"#),
        &["unknown field `ref_op`", "ref_schedulable"],
    );
    assert_refused(
        compile(r#"[{"name": "X", "qubit": "q0", "timing_constraints": {"rel_time": 1}}]"#),
        &["expected a sequence"],
    );
}
