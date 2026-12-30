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

//! Loops of which a parameter steps in a register: each is compiled, and run on the emulator,
//! against the same loop written out.

use std::sync::{Arc, Mutex};

use crate::utils::{
    QCM_SLOT, QRM_SLOT, TIMEOUT, TestCluster, connect, get_cluster_config, start_emulator,
};
use qrace_control::ErrorKind;
use qrace_control::qasm::parse;
use qrace_control::qblox::{AcquisitionValues, ClusterInstructions, HardwareConfig, compile};
use qrace_control::schedule::{
    ConversionOptions, LoopStrategy, Operation, QuantumDevice, Schedule, TimedSchedule,
    compile_to_device, convert_to_schedule_with,
};
use qrace_control_emulator::qblox::{Cable, Cables, Link, Outputs, Port, Tone};
use serde_json::{Value, json};

const DEVICE: &str = include_str!("../../examples/data/device_config.yaml");
/// Nanoseconds of output that are compared.
const HEARD: i64 = 1_200_000;

/// What an output played, a sample per nanosecond.
type Signal = Vec<(f64, f64)>;

/// What the outputs played in the last run.
type Signals = Arc<Mutex<Vec<Signal>>>;

/// Cables from the control module to the readout module, which also keeps what is played.
struct Recorder {
    cables: Cables,
    signals: Signals,
}

impl Link for Recorder {
    fn get_arriving(
        &mut self,
        outputs: &dyn Outputs,
        input: Port,
        start: i64,
        stop: i64,
    ) -> Vec<Tone> {
        let ports = (0..4)
            .map(|index| (QCM_SLOT, index))
            .chain((0..2).map(|index| (QRM_SLOT, index)));
        *self.signals.lock().unwrap() = ports
            .map(|(slot, index)| {
                get_signal(
                    outputs,
                    Port {
                        cluster: 0,
                        slot,
                        index,
                    },
                )
            })
            .collect();
        self.cables.get_arriving(outputs, input, start, stop)
    }
}

fn get_signal(outputs: &dyn Outputs, port: Port) -> Signal {
    let mut signal = Vec::new();
    for tone in outputs.get_tones(port, 0, HEARD) {
        for (offset, sample) in tone.envelope.iter().enumerate() {
            let time = tone.start + offset as i64;
            let at = usize::try_from(time).unwrap();
            if signal.len() <= at {
                signal.resize(at + 1, (0.0, 0.0));
            }
            let value = sample * tone.get_carrier(time, 0.0);
            signal[at].0 += value.re;
            signal[at].1 += value.im;
        }
    }
    while signal
        .last()
        .is_some_and(|(re, im)| re.abs() + im.abs() < 1e-9)
    {
        signal.pop();
    }
    signal
}

/// A schedule that does `body` in a loop of `passes`, with the strategy.
fn get_schedule(body: &[Value], passes: u32, strategy: &str) -> qrace_control::Result<Schedule> {
    Schedule::from_json(
        &json!({
            "name": "sweep", "repetitions": 2, "clocks": {"q0.01": 5e7, "q0.ro": 3e7},
            "operations": [{
                "name": "LoopOperation", "repetitions": passes, "strategy": strategy,
                "body": {"name": "Schedule", "schedule": {"operations": body}}
            }]
        })
        .to_string(),
    )
}

fn try_compile(
    body: &[Value],
    passes: u32,
    strategy: &str,
) -> qrace_control::Result<ClusterInstructions> {
    let device = QuantumDevice::from_yaml(DEVICE)?;
    let timed = compile_to_device(&get_schedule(body, passes, strategy)?, &device)?;
    compile_timed(&timed, "{}")
}

fn compile_timed(
    timed: &TimedSchedule,
    options: &str,
) -> qrace_control::Result<ClusterInstructions> {
    let config = HardwareConfig::from_json(&format!(
        r#"{{
            "hardware_description": {{"cluster0": {{"instrument_type": "Cluster", "ref": "internal", "modules": {{
                "{QCM_SLOT}": {{"instrument_type": "QCM"}}, "{QRM_SLOT}": {{"instrument_type": "QRM"}}
            }}}}}},
            "hardware_options": {options},
            "connectivity": {{"graph": [
                ["cluster0.module{QCM_SLOT}.complex_output_0", "q0:mw"],
                ["cluster0.module{QRM_SLOT}.complex_output_0", "q0:res"],
                ["cluster0.module{QRM_SLOT}.complex_input_0", "q0:res"]
            ]}}
        }}"#
    ))?;
    Ok(compile(timed, &config)?
        .clusters
        .remove("cluster0")
        .unwrap())
}

/// The signals the outputs played, and the integrated values, of the instructions.
fn run(instructions: &ClusterInstructions) -> (Vec<Signal>, Vec<(f64, f64)>) {
    let emulator = start_emulator(&get_cluster_config());
    let signals = Signals::default();
    let cables = [(0, 0), (1, 1)]
        .map(|(output, input)| Cable {
            output: Port {
                cluster: 0,
                slot: QCM_SLOT,
                index: output,
            },
            input: Port {
                cluster: 0,
                slot: QRM_SLOT,
                index: input,
            },
            gain: 1.0,
            delay: 0,
        })
        .to_vec();
    emulator.set_link(Box::new(Recorder {
        cables: Cables(cables),
        signals: signals.clone(),
    }));
    let test_cluster = TestCluster::at(emulator.get_address());
    let mut cluster = connect(&test_cluster);
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();
    let values = results
        .values()
        .flat_map(|result| match &result.values {
            AcquisitionValues::Iq(points) => {
                points.iter().map(|point| (point.re, point.im)).collect()
            }
            AcquisitionValues::Thresholded(values) => {
                values.iter().map(|value| (*value, 0.0)).collect::<Vec<_>>()
            }
            other => panic!("{other:?}"),
        })
        .collect();
    let signals = signals.lock().unwrap().clone();
    (signals, values)
}

fn get_instruction_count(instructions: &ClusterInstructions) -> usize {
    instructions
        .modules
        .values()
        .flat_map(|module| module.sequencers.values())
        .map(|sequencer| {
            sequencer
                .sequence
                .program
                .lines()
                .filter(|line| !line.trim().is_empty())
                .count()
        })
        .sum()
}

/// Runs `body` as a loop of the instrument and written out, and checks that the same is
/// played and acquired, and that the program of the loop is shorter.
fn check_is_as_written_out(body: &[Value], passes: u32) {
    let looped = try_compile(body, passes, "realtime").unwrap();
    let written = try_compile(body, passes, "unrolled").unwrap();
    check_runs_alike(&looped, &written);
}

fn check_runs_alike(looped: &ClusterInstructions, written: &ClusterInstructions) {
    let (looped_count, written_count) = (
        get_instruction_count(looped),
        get_instruction_count(written),
    );
    assert!(
        looped_count < written_count,
        "{looped_count} instructions as a loop, {written_count} written out"
    );
    let (looped_signals, looped_values) = run(looped);
    let (written_signals, written_values) = run(written);
    let programs: Vec<&str> = looped
        .modules
        .values()
        .flat_map(|module| module.sequencers.values())
        .map(|sequencer| sequencer.sequence.program.as_str())
        .collect();
    for (port, (looped, written)) in looped_signals.iter().zip(&written_signals).enumerate() {
        assert_eq!(looped.len(), written.len(), "port {port}: {programs:#?}");
        for (time, (a, b)) in looped.iter().zip(written).enumerate() {
            assert!(
                (a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4,
                "port {port} at {time} ns: {a:?}, written out {b:?}: {programs:#?}"
            );
        }
    }
    assert!(looped_signals.iter().any(|signal| !signal.is_empty()));
    assert_eq!(looped_values.len(), written_values.len());
    for (a, b) in looped_values.iter().zip(&written_values) {
        assert!(
            (a.0 - b.0).abs() < 1e-2 && (a.1 - b.1).abs() < 1e-2,
            "{looped_values:?}, written out {written_values:?}"
        );
    }
}

fn pulse(name: &str, amplitude: f64, duration: f64, extra: &[(&str, Value)]) -> Value {
    let mut pulse = json!({"name": name, "amplitude": amplitude, "duration": duration,
        "port": "q0:mw", "clock": "q0.01"});
    for (key, value) in extra {
        pulse[*key] = value.clone();
    }
    pulse
}

fn stepped(step: f64, operation: Value) -> Value {
    json!({"name": "SteppedOperation", "step": step, "operation": operation})
}

fn delay(duration: f64) -> Value {
    json!({"name": "IdlePulse", "duration": duration})
}

/// A readout of the drive line.
fn measure() -> Value {
    json!({"name": "IQIntegration", "port": "q0:res", "clock": "q0.ro", "duration": 3e-7,
        "acq_label": "m0"})
}

#[test]
fn an_amplitude_that_steps_is_played_as_written_out() {
    check_is_as_written_out(
        &[
            stepped(0.05, pulse("GaussPulse", -0.4, 2e-8, &[])),
            stepped(
                -0.03,
                pulse("DRAGPulse", 0.5, 4e-8, &[("beta", json!(1e-9))]),
            ),
            stepped(0.0125, pulse("SquarePulse", 0.0, 4e-8, &[])),
            stepped(0.02, pulse("RampPulse", 0.1, 4e-8, &[("phase", json!(90))])),
            stepped(0.025, pulse("SoftSquarePulse", 0.0, 4e-8, &[])),
            measure(),
            delay(1e-6),
        ],
        21,
    );
}

#[test]
fn the_amplitude_of_a_long_square_pulse_steps_in_its_offset() {
    check_is_as_written_out(
        &[
            stepped(
                0.04,
                pulse("SquarePulse", -0.3, 3e-7, &[("phase", json!(45))]),
            ),
            measure(),
            delay(1e-6),
        ],
        16,
    );
}

#[test]
fn a_frequency_that_steps_is_played_as_written_out() {
    check_is_as_written_out(
        &[
            stepped(
                1.5e6,
                json!({"name": "SetClockFrequency", "clock": "q0.01", "frequency": 4e7}),
            ),
            pulse("SquarePulse", 0.25, 4e-8, &[]),
            measure(),
            delay(1e-6),
        ],
        20,
    );
}

#[test]
fn a_phase_shift_that_steps_is_played_as_written_out() {
    check_is_as_written_out(
        &[
            stepped(
                37.0,
                json!({"name": "ShiftClockPhase", "clock": "q0.01", "phase_shift": 10}),
            ),
            pulse("SquarePulse", 0.25, 2e-8, &[("phase", json!(30))]),
            pulse("GaussPulse", 0.25, 2e-8, &[]),
            measure(),
            delay(1e-6),
        ],
        25,
    );
}

#[test]
fn a_delay_that_steps_moves_what_is_after_it() {
    // Up from a short delay, and down to one.
    for (first, step) in [(2e-8, 4e-8), (5e-7, -2e-8)] {
        check_is_as_written_out(
            &[
                pulse("GaussPulse", 0.25, 2e-8, &[]),
                stepped(step, delay(first)),
                pulse("GaussPulse", 0.25, 2e-8, &[]),
                measure(),
                delay(1e-6),
            ],
            20,
        );
    }
}

#[test]
fn a_delay_longer_than_a_wait_instruction_is_split() {
    check_is_as_written_out(
        &[
            pulse("GaussPulse", 0.25, 2e-8, &[]),
            stepped(3e-5, delay(4e-8)),
            pulse("GaussPulse", 0.25, 2e-8, &[]),
            measure(),
            delay(1e-6),
        ],
        7,
    );
    let program = try_compile(
        &[
            stepped(1e-4, delay(4e-8)),
            pulse("GaussPulse", 0.25, 2e-8, &[]),
        ],
        4,
        "realtime",
    )
    .unwrap();
    let text = serde_json::to_string(&program).unwrap();
    assert!(text.contains("jlt") && text.contains("jge"), "{text}");
}

#[test]
fn a_parameter_after_a_delay_that_steps_takes_effect_after_it() {
    check_is_as_written_out(
        &[
            stepped(
                20.0,
                json!({"name": "ShiftClockPhase", "clock": "q0.01", "phase_shift": 0}),
            ),
            stepped(4e-8, delay(2e-8)),
            stepped(0.05, pulse("GaussPulse", 0.0, 2e-8, &[])),
            measure(),
            delay(1e-6),
        ],
        10,
    );
}

#[test]
fn a_loop_of_many_passes_takes_the_instructions_of_one() {
    let body = [
        stepped(0.001, pulse("GaussPulse", 0.0, 2e-8, &[])),
        measure(),
        delay(1e-6),
    ];
    let looped = try_compile(&body, 500, "realtime").unwrap();
    let written = try_compile(&body, 500, "unrolled").unwrap();
    let (looped, written) = (
        get_instruction_count(&looped),
        get_instruction_count(&written),
    );
    assert!(looped < 70 && written > 2000, "{looped} and {written}");
}

#[test]
fn what_a_register_cannot_step_is_refused() {
    let square = |amplitude: f64| pulse("SquarePulse", amplitude, 2e-8, &[]);
    let frequency = json!({"name": "SetClockFrequency", "clock": "q0.01", "frequency": 4e7});
    let cases = [
        // Past full scale in the last pass.
        (vec![stepped(0.2, square(0.5))], 8, "amplitude of"),
        // Less than a quarter of a hertz.
        (
            vec![stepped(0.1, frequency.clone()), square(0.5)],
            8,
            "quarters of a hertz",
        ),
        (vec![stepped(1e8, frequency), square(0.5)], 8, "it reaches"),
        // Less than nothing in the last pass, and less than an instruction waits.
        (
            vec![square(0.5), stepped(-2e-8, delay(3e-8)), square(0.5)],
            4,
            "lasts",
        ),
        (
            vec![square(0.5), stepped(1e-9, delay(2e-9)), square(0.5)],
            4,
            "every pass waits",
        ),
        (
            vec![stepped(1e-6, square(0.0)), delay(1e-6)],
            100_000,
            "steps over",
        ),
        // No parameter of it steps.
        (vec![stepped(0.1, measure())], 4, "no parameter"),
        // Added to another pulse as samples, which a gain in a register cannot be.
        (
            vec![
                stepped(0.01, square(0.1)),
                json!({"name": "IdlePulse", "duration": 2e-8}),
            ],
            4,
            "",
        ),
    ];
    for (body, passes, expected) in cases {
        let result = try_compile(&body, passes, "realtime");
        if expected.is_empty() {
            result.unwrap();
            continue;
        }
        let error = result.unwrap_err();
        assert!(error.message.contains(expected), "{expected}: {error}");
        assert_ne!(error.kind, ErrorKind::Instrument, "{error}");
    }
    // A step is of a loop.
    let outside = Schedule::from_json(
        &json!({"operations": [stepped(0.1, square(0.1))],
            "clocks": {"q0.01": 5e7}})
        .to_string(),
    )
    .unwrap();
    let device = QuantumDevice::from_yaml(DEVICE).unwrap();
    let error = compile_to_device(&outside, &device).unwrap_err();
    assert!(error.message.contains("in no LoopOperation"), "{error}");
}

/// Frames on the drive line, and gates that play, set and shift by what they are given.
const PROGRAM: &str = r#"defcalgrammar "openpulse";
cal {
    port q0_mw;
    frame q0_01 = newframe(q0_mw, 5e7, 0.0);
}
defcal amplitude(float a) $0 { play(q0_01, gaussian(a, 40ns, 10ns)); }
defcal level(float a) $0 { play(q0_01, constant(a, 300ns)); }
defcal frequency(float f) $0 { set_frequency(q0_01, f); }
defcal detune(float f) $0 { shift_frequency(q0_01, f); }
defcal turn(angle a) $0 { shift_phase(q0_01, a); }
"#;

/// The schedule of a program, and whether it has a loop.
fn convert(body: &str, strategy: Option<LoopStrategy>) -> (Schedule, bool) {
    let tree = parse(&format!("{PROGRAM}{body}")).unwrap();
    let mut options = ConversionOptions::default();
    options.loop_strategy = strategy;
    let mut schedule = convert_to_schedule_with(&tree, &options).unwrap();
    schedule.repetitions = 2;
    schedule.clocks.insert("q0.ro".to_owned(), 3e7);
    let has_loop = schedule
        .operations
        .iter()
        .any(|schedulable| matches!(schedulable.operation, Operation::Loop(_)));
    (schedule, has_loop)
}

fn compile_schedule(schedule: &Schedule) -> ClusterInstructions {
    let device = QuantumDevice::from_yaml(DEVICE).unwrap();
    let timed = compile_to_device(schedule, &device).unwrap();
    compile_timed(&timed, "{}").unwrap()
}

/// Checks that a program is converted to a loop that runs as the program written out does.
fn check_is_looped(body: &str) {
    let (looped, has_loop) = convert(body, None);
    assert!(has_loop, "{body}: {looped:?}");
    let (written, has_loop) = convert(body, Some(LoopStrategy::Unrolled));
    assert!(!has_loop, "{body}");
    check_runs_alike(&compile_schedule(&looped), &compile_schedule(&written));
}

fn get_sweep(statements: &str) -> String {
    format!("bit c;\nfor int i in [0:15] {{ {statements} c = measure $0; delay[1us] $0; }}")
}

#[test]
fn a_sweep_of_a_program_is_a_loop_that_runs_as_written_out() {
    for statements in [
        "amplitude(i * 0.06 - 0.45) $0;",
        "level(0.02 * i) $0;",
        "frequency(4e7 + i * 1.25e6) $0; level(0.2) $0;",
        "detune(2.5e5) $0; level(0.2) $0;",
        "turn(i * pi / 7) $0; level(0.2) $0;",
        "level(0.2) $0; delay[i * 20ns + 40ns] $0; level(0.2) $0;",
        "level(0.2) $0; delay[1us - i * 40ns] $0; level(0.2) $0;",
        "delay[i * 40ns + 20ns] $0; sx $0;",
        // A variable that the body steps.
        "amplitude(i * i * 0.0 + i / 20.0) $0; turn(0.0) $0; amplitude(0.1) $0;",
    ] {
        check_is_looped(&get_sweep(statements));
    }
}

#[test]
fn a_loop_that_does_not_step_linearly_is_written_out() {
    for statements in [
        // Not linear, a gate of another size, no delay at first, part of a nanosecond.
        "amplitude(i * i * 0.004) $0;",
        "rx(i * 0.1) $0;",
        "delay[i * 20ns] $0; level(0.2) $0;",
        "delay[8ns + i * 0.5ns] $0; level(0.2) $0;",
        // Nothing steps, and a phase is shifted as a pass ends.
        "level(0.2) $0;",
    ] {
        let (schedule, has_loop) = convert(&get_sweep(statements), None);
        assert!(!has_loop, "{statements}: {schedule:?}");
    }
    let (_, has_loop) = convert(
        "for int i in [1:4] { level(0.1) $0; turn(i * 0.1) $0; }",
        None,
    );
    assert!(!has_loop);
    // A bit of the loop is played on after it, which it cannot be from within.
    let body = format!(
        "{}\nif (c) {{ level(0.1) $0; }}",
        get_sweep("level(0.02 * i) $0;")
    );
    let (_, has_loop) = convert(&body, None);
    assert!(!has_loop);
}

#[test]
fn a_sweep_is_followed_by_what_comes_after_it() {
    check_is_looped(&format!(
        "{}\nlevel(0.3) $0;",
        get_sweep("amplitude(i * 0.05) $0;")
    ));
}

#[test]
fn a_loop_that_the_hardware_cannot_step_is_written_out() {
    let device = QuantumDevice::from_yaml(DEVICE).unwrap();
    // A filtered pulse is played from samples, which a gain in a register cannot step.
    let get_program = |options: &str| {
        let config = HardwareConfig::from_json(&format!(
            r#"{{
                "hardware_description": {{"cluster0": {{"instrument_type": "Cluster",
                    "ref": "internal", "modules": {{"2": {{"instrument_type": "QCM"}}}}}}}},
                "hardware_options": {options},
                "connectivity": {{"graph": [["cluster0.module2.complex_output_0", "q0:mw"]]}}
            }}"#
        ))
        .unwrap();
        let sweep = "for int i in [0:7] { amplitude(i * 0.1) $0; delay[100ns] $0; }";
        let program = format!("{PROGRAM}{sweep}");
        let mut compiled = qrace_control::compile(&program, 1, &device, &config).unwrap();
        let cluster = compiled.clusters.remove("cluster0").unwrap();
        serde_json::to_string(&cluster).unwrap()
    };
    assert!(get_program("{}").contains("set_awg_gain R"));
    let filtered = r#"{"distortion_corrections": {"q0:mw-q0.01": {
        "filter_func": "scipy.signal.lfilter", "input_var_name": "x",
        "kwargs": {"b": [1.0], "a": [1.0]}}}}"#;
    assert!(!get_program(filtered).contains("set_awg_gain R"));
}
