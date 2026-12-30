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

//! Programs converted from OpenQASM 3 and compiled as late as possible: each gate ends where
//! the next on any of its qubits starts, and each qubit's last with the circuit.

use qrace_control::qasm::parse;
use qrace_control::schedule::device::{DeviceElement, SchedulingStrategy};
use qrace_control::schedule::{
    QuantumDevice, TimedSchedule, compile_to_device, convert_to_schedule,
};

const DEVICE: &str = include_str!("../../../../../tests/reference/devices/two_qubits.json");

/// Ports and frames of the first qubit: its drive, its readout, and what comes back on it.
const FRAMES: &str = r#"defcalgrammar "openpulse";
cal {
    port q0_mw; port q0_res;
    frame q0_01 = newframe(q0_mw, 5.1e9, 0.0);
    frame q0_ro = newframe(q0_res, 7.2e9, 0.0);
    @qrace.clock q0.ro
    frame q0_acquire = newframe(q0_res, 7.2e9, 0.0);
}
"#;

/// The device of two qubits, with a third as the second is, and the scheduling strategy.
///
/// q0: X 40 ns, reset 200 µs, measurement 2.1 µs. q1 and q2: X 20 ns, measurement 1.8 µs.
fn get_device(strategy: SchedulingStrategy) -> QuantumDevice {
    let mut device = QuantumDevice::from_json(DEVICE).unwrap();
    let DeviceElement::BasicTransmonElement(second) = &device.elements["q1"];
    let mut third = second.clone();
    third.name = Some("q2".to_owned());
    third.ports.microwave = Some("q2:mw".to_owned());
    third.ports.flux = Some("q2:fl".to_owned());
    third.ports.readout = Some("q2:res".to_owned());
    third.clock_freqs.f01 = Some(5.3e9);
    third.clock_freqs.readout = Some(7.8e9);
    device
        .elements
        .insert("q2".to_owned(), DeviceElement::BasicTransmonElement(third));
    device.scheduling_strategy = strategy;
    device
}

fn compile(program: &str, strategy: SchedulingStrategy) -> TimedSchedule {
    let program = format!("OPENQASM 3;\n{program}");
    let program = program.as_str();
    let tree = parse(program).unwrap_or_else(|error| panic!("{program}: {error}"));
    let schedule = convert_to_schedule(&tree).unwrap_or_else(|error| panic!("{program}: {error}"));
    compile_to_device(&schedule, &get_device(strategy))
        .unwrap_or_else(|error| panic!("{program}: {error}"))
}

/// The start of each operation in nanoseconds, with its name and the port or clock it is on.
fn get_starts(timed: &TimedSchedule) -> Vec<(i64, String)> {
    timed
        .operations
        .iter()
        .map(|timed| {
            let operation = serde_json::to_value(&timed.operation).unwrap();
            let name = operation["name"].as_str().unwrap();
            let place = operation["port"]
                .as_str()
                .or(operation["clock"].as_str())
                .unwrap_or_default();
            let start = (timed.time * 1e9).round() as i64;
            (start, format!("{name} {place}").trim_end().to_owned())
        })
        .collect()
}

fn get_late(program: &str) -> Vec<(i64, String)> {
    get_starts(&compile(program, SchedulingStrategy::Alap))
}

fn get_soon(program: &str) -> Vec<(i64, String)> {
    get_starts(&compile(program, SchedulingStrategy::Asap))
}

/// When the first operation of that name and place starts.
fn get_start(starts: &[(i64, String)], what: &str) -> i64 {
    let found = starts.iter().find(|(_, other)| other == what);
    found.unwrap_or_else(|| panic!("no {what} in {starts:?}")).0
}

fn at(start: i64, what: &str) -> (i64, String) {
    (start, what.to_owned())
}

#[test]
fn a_gate_ends_where_the_next_on_its_qubit_starts() {
    let program = "bit[3] c; rx(pi) $2; reset $0; c[0] = measure $0; c[2] = measure $2;";

    // The rx is not done before the reset of the other qubit, in which it would decay, but
    // right before the measurement of its own, which ends with the circuit.
    assert_eq!(
        get_late(program),
        [
            at(0, "IdlePulse"),
            at(200_000, "ResetClockPhase q0.ro"),
            at(200_000, "SquarePulse q0:res"),
            at(200_200, "ThresholdedIQIntegration q0:res"),
            at(200_280, "DRAGPulse q2:mw"),
            at(200_300, "ResetClockPhase q2.ro"),
            at(200_300, "SquarePulse q2:res"),
            at(200_400, "ThresholdedIQIntegration q2:res"),
        ]
    );
    assert_eq!(get_soon(program)[0], at(0, "DRAGPulse q2:mw"));
}

#[test]
fn a_gate_on_two_qubits_holds_both() {
    let late = get_late(
        "bit[2] c; x $1; x $1; x $1; x $0; cz $0, $1; c[0] = measure $0; c[1] = measure $1;",
    );

    // The x on q0 ends as the cz starts, after the three on q1; the measurement of q1, the
    // shorter, ends with that of q0.
    assert_eq!(
        late,
        [
            at(0, "DRAGPulse q1:mw"),
            at(20, "DRAGPulse q1:mw"),
            at(20, "DRAGPulse q0:mw"),
            at(40, "DRAGPulse q1:mw"),
            at(60, "SquarePulse q0:fl"),
            at(60, "ShiftClockPhase q0.01"),
            at(60, "ShiftClockPhase q1.01"),
            at(100, "ResetClockPhase q0.ro"),
            at(100, "SquarePulse q0:res"),
            at(300, "ThresholdedIQIntegration q0:res"),
            at(400, "ResetClockPhase q1.ro"),
            at(400, "SquarePulse q1:res"),
            at(500, "ThresholdedIQIntegration q1:res"),
        ]
    );
}

#[test]
fn a_barrier_lines_its_qubits_up() {
    let free = get_late("bit[2] c; x $1; x $0; x $0; c[0] = measure $0; c[1] = measure $1;");
    let lined_up = get_late(
        "bit[2] c; x $1; barrier $0, $1; x $0; x $0; c[0] = measure $0; c[1] = measure $1;",
    );

    // Alone, the x on q1 is done right before its measurement, which ends with the circuit.
    assert_eq!(get_start(&free, "DRAGPulse q1:mw"), 360);
    assert_eq!(get_start(&free, "SquarePulse q1:res"), 380);
    // After the barrier, the two on q0 start once it is done.
    assert_eq!(
        lined_up[..3],
        [
            at(0, "DRAGPulse q1:mw"),
            at(20, "DRAGPulse q0:mw"),
            at(60, "DRAGPulse q0:mw")
        ]
    );
}

#[test]
fn a_measurement_ends_where_the_next_on_its_qubit_starts_or_with_the_circuit() {
    let late = get_late("bit[2] c; c[1] = measure $1; c[0] = measure $0; x $0; x $0;");

    // That of q0 ends as the first x starts; that of q1, with nothing after it, with the
    // circuit.
    assert_eq!(
        late,
        [
            at(0, "ResetClockPhase q0.ro"),
            at(0, "SquarePulse q0:res"),
            at(200, "ThresholdedIQIntegration q0:res"),
            at(380, "ResetClockPhase q1.ro"),
            at(380, "SquarePulse q1:res"),
            at(480, "ThresholdedIQIntegration q1:res"),
            at(2100, "DRAGPulse q0:mw"),
            at(2140, "DRAGPulse q0:mw"),
        ]
    );
}

#[test]
fn a_delay_keeps_its_length() {
    let late = get_late("x $0; delay[100ns] $0; x $0; reset $1;");

    assert_eq!(
        late,
        [
            at(0, "IdlePulse"),
            at(199_820, "DRAGPulse q0:mw"),
            at(199_860, "IdlePulse"),
            at(199_960, "DRAGPulse q0:mw"),
        ]
    );
}

#[test]
fn a_calibration_keeps_its_times_and_moves_as_one() {
    let defcal = "defcal pulses $0 { play(q0_01, constant(0.1, 100ns)); delay[20ns] q0_ro; \
                  play(q0_ro, constant(0.1, 40ns)); } reset $1; pulses $0;";
    let measure = "defcal measure $0 -> bit { play(q0_ro, constant(0.2, 300ns)); \
                   delay[100ns] q0_acquire; return capture_v2(q0_acquire, 200ns); } \
                   bit c; reset $1; c = measure $0;";
    let cal = "reset $1; cal { play(q0_01, constant(0.1, 100ns)); \
               play(q0_ro, constant(0.1, 40ns)); }";

    // The frames of each start together, as soon as possible, and the last of them ends with
    // the circuit: the pulse on the readout 20 ns after that on the drive starts, not ending
    // with it.
    assert_eq!(
        get_late(&format!("{FRAMES}{defcal}")),
        [
            at(0, "IdlePulse"),
            at(199_900, "SquarePulse q0:mw"),
            at(199_900, "IdlePulse"),
            at(199_920, "SquarePulse q0:res"),
        ]
    );
    // The capture is still 100 ns into the readout pulse.
    assert_eq!(
        get_late(&format!("{FRAMES}{measure}")),
        [
            at(0, "IdlePulse"),
            at(199_700, "SquarePulse q0:res"),
            at(199_700, "IdlePulse"),
            at(199_800, "ThresholdedIQIntegration q0:res"),
        ]
    );
    assert_eq!(
        get_late(&format!("{FRAMES}{cal}")),
        [
            at(0, "IdlePulse"),
            at(199_900, "SquarePulse q0:mw"),
            at(199_900, "SquarePulse q0:res"),
        ]
    );
    // As soon as possible, they are where they always were.
    assert_eq!(
        get_soon(&format!("{FRAMES}{defcal}")),
        [
            at(0, "IdlePulse"),
            at(0, "SquarePulse q0:mw"),
            at(0, "IdlePulse"),
            at(20, "SquarePulse q0:res"),
        ]
    );
}

#[test]
fn a_conditional_keeps_its_distance_from_its_measurement() {
    let late = get_late("bit c; reset $1; c = measure $0; if (c) { x $0; }");

    // 364 ns from the end of the acquisition, which takes 2.1 µs, to the conditional, which
    // ends with the circuit.
    assert_eq!(
        late,
        [
            at(0, "IdlePulse"),
            at(197_492, "ResetClockPhase q0.ro"),
            at(197_492, "SquarePulse q0:res"),
            at(197_692, "ThresholdedIQIntegration q0:res"),
            at(199_956, "ConditionalOperation"),
        ]
    );
}

#[test]
fn a_circuit_is_as_long_as_soon_as_possible() {
    let program =
        "qubit[3] q; bit[3] c; h q[0]; cx q[0], q[1]; rx(0.3) q[2]; barrier q; c = measure q;";
    let soon = compile(program, SchedulingStrategy::Asap);
    let late = compile(program, SchedulingStrategy::Alap);

    let get_end = |timed: &TimedSchedule| {
        timed.operations.iter().fold(0.0_f64, |end, timed| {
            let duration = serde_json::to_value(&timed.operation).unwrap()["duration"]
                .as_f64()
                .unwrap_or(0.0);
            end.max(timed.time + duration)
        })
    };
    assert!((get_end(&soon) - get_end(&late)).abs() < 1e-12);
    // The rx waits for the others at the barrier, which the cx ends.
    let rx = get_start(&get_starts(&late), "DRAGPulse q2:mw");
    let measured = get_start(&get_starts(&late), "SquarePulse q2:res");
    assert_eq!(get_start(&get_starts(&soon), "DRAGPulse q2:mw"), 0);
    assert_eq!(rx + 20, measured);
}
