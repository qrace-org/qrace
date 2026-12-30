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

//! An OpenQASM 3 program, from its text to the bits a cluster measured.

use std::collections::BTreeMap;

use crate::utils::{TIMEOUT, start_emulator};
use qrace_control::qblox::{
    AcquisitionValues, BinMode, Cluster, CompiledInstructions, HardwareConfig,
};
use qrace_control::schedule::{ConversionOptions, OutputValues, QuantumDevice};
use qrace_control::{ErrorKind, compile, compute_outputs};
use qrace_control_emulator::qblox::{ClusterConfig, ModuleType, RawBin};

const PROGRAM: &str = include_str!("../../examples/data/program.qasm");
const CALIBRATED: &str = include_str!("../../examples/data/calibrated.qasm");
const FEEDBACK: &str = include_str!("../../examples/data/feedback.qasm");
const DEVICE: &str = include_str!("../../examples/data/device_config.yaml");
const HARDWARE: &str = include_str!("../../examples/data/hardware_config.json");
const QCM_SLOT: u32 = 2;
const QRM_SLOT: u32 = 4;
const SHOTS: u32 = 8;

fn get_device() -> QuantumDevice {
    QuantumDevice::from_json_or_yaml(DEVICE).unwrap()
}

fn get_hardware() -> HardwareConfig {
    HardwareConfig::from_json_or_yaml(HARDWARE).unwrap()
}

#[test]
fn a_program_runs_and_its_bit_comes_back_for_every_shot() {
    let compiled = compile(PROGRAM, SHOTS, &get_device(), &get_hardware()).unwrap();

    let instructions = &compiled.clusters["cluster0"];
    assert_eq!(instructions.repetitions, SHOTS);
    let drive = &instructions.modules[&QCM_SLOT].sequencers[&0]
        .sequence
        .program;
    let count = |instruction: &str| {
        let lines = drive.lines().map(str::trim_start);
        lines.filter(|line| line.starts_with(instruction)).count()
    };
    // H is a phase shift and a pulse.
    assert_eq!((count("play "), count("set_ph_delta ")), (1, 1), "{drive}");

    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    let shots = [0, 1, 1, 0, 1, 0, 0, 1];
    let bins = shots.map(|threshold| RawBin {
        is_valid: true,
        path0: 0,
        path1: 0,
        threshold,
        avg_cnt: 1,
    });
    emulator.set_next_bins(QRM_SLOT, 0, "0", bins.to_vec());
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();

    let results = cluster.get_results(instructions).unwrap();

    assert_eq!(results.keys().collect::<Vec<_>>(), ["c"]);
    assert_eq!(results["c"].repetitions, SHOTS);
    assert_eq!(
        results["c"].values,
        AcquisitionValues::Thresholded(shots.map(f64::from).to_vec())
    );
}

#[test]
fn a_program_runs_and_its_outputs_are_worked_out_from_the_bits_of_each_shot() {
    let program = "OPENQASM 3; qubit q; bit c; output int ones; ones = 0;
        output bit[2] both; for int i in [0:1] { c = measure q; ones += int(c); both[i] = c; }
        output float share; share = ones / 2.0; output bool any; any = ones > 0;";
    let compiled = compile(program, SHOTS, &get_device(), &get_hardware()).unwrap();
    let instructions = &compiled.clusters["cluster0"];
    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    // Two acquisitions in each shot, one after the other.
    let measured: [u32; 16] = [0, 0, 0, 1, 1, 0, 1, 1, 0, 0, 1, 1, 0, 1, 1, 0];
    let bins = measured.map(|threshold| RawBin {
        is_valid: true,
        path0: 0,
        path1: 0,
        threshold,
        avg_cnt: 1,
    });
    emulator.set_next_bins(QRM_SLOT, 0, "0", bins.to_vec());
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let mut results = cluster.get_results(instructions).unwrap();
    let options = ConversionOptions::default();

    let outputs = compute_outputs(program, &results, SHOTS, &options).unwrap();

    let AcquisitionValues::Thresholded(bits) = &results["c"].values else {
        panic!("{:?}", results["c"]);
    };
    let shots = bits.chunks(2);
    let ones: Vec<i64> = shots
        .clone()
        .map(|shot| (shot[0] + shot[1]) as i64)
        .collect();
    assert_eq!(ones, [0, 1, 1, 2, 0, 2, 1, 1]);
    assert_eq!(outputs["ones"].values, OutputValues::Int(ones.clone()));
    assert_eq!(
        outputs["both"].values,
        OutputValues::Bool(bits.iter().map(|bit| *bit == 1.0).collect())
    );
    assert_eq!(outputs["both"].shape, [2]);
    let share = ones.iter().map(|ones| *ones as f64 / 2.0).collect();
    assert_eq!(outputs["share"].values, OutputValues::Float(share));
    let any = ones.iter().map(|ones| *ones > 0).collect();
    assert_eq!(outputs["any"].values, OutputValues::Bool(any));

    // An average over the shots has no bit of each, and other numbers of shots do not fit.
    let refused = compute_outputs(program, &results, SHOTS + 1, &options).unwrap_err();
    assert_eq!(refused.kind, ErrorKind::InvalidInput, "{refused}");
    results.get_mut("c").unwrap().bin_mode = BinMode::Average;
    let refused = compute_outputs(program, &results, SHOTS, &options).unwrap_err();
    assert!(refused.message.contains("averaged"), "{refused}");
    let refused = compute_outputs(program, &BTreeMap::new(), SHOTS, &options).unwrap_err();
    assert!(refused.message.contains("no bit 'c'"), "{refused}");
}

/// A sweep that the instrument runs as a loop gives the bits of each pass, as one written out.
#[test]
fn the_outputs_of_a_sweep_run_as_a_loop_are_worked_out_from_each_pass() {
    let program = "OPENQASM 3; qubit q; bit c; output int ones; ones = 0;
        for int i in [0:3] { x q; delay[i * 20ns + 40ns] q; c = measure q; ones += int(c); }";
    let tree = qrace_control::qasm::parse(program).unwrap();
    let schedule = qrace_control::schedule::convert_to_schedule(&tree).unwrap();
    let json = serde_json::to_string(&schedule).unwrap();
    assert!(json.contains("LoopOperation"), "{json}");
    let compiled = compile(program, SHOTS, &get_device(), &get_hardware()).unwrap();
    let instructions = &compiled.clusters["cluster0"];
    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    let measured: Vec<u32> = (0..4 * SHOTS).map(|bin| (bin * 7 / 3) % 2).collect();
    let bins = measured.iter().map(|threshold| RawBin {
        is_valid: true,
        path0: 0,
        path1: 0,
        threshold: *threshold,
        avg_cnt: 1,
    });
    emulator.set_next_bins(QRM_SLOT, 0, "0", bins.collect());
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    let outputs = compute_outputs(program, &results, SHOTS, &ConversionOptions::default()).unwrap();

    let ones: Vec<i64> = measured
        .chunks(4)
        .map(|shot| shot.iter().map(|bit| i64::from(*bit)).sum())
        .collect();
    assert_eq!(outputs["ones"].values, OutputValues::Int(ones));
}

#[test]
fn a_program_plays_on_what_it_measured() {
    let compiled = compile(FEEDBACK, SHOTS, &get_device(), &get_hardware()).unwrap();

    let instructions = &compiled.clusters["cluster0"];
    let drive = &instructions.modules[&QCM_SLOT].sequencers[&0];
    let readout = &instructions.modules[&QRM_SLOT].sequencers[&0];
    let get_lines = |instruction: &str| -> Vec<&str> {
        let lines = drive.sequence.program.lines().map(str::trim);
        lines
            .filter(|line| line.starts_with(instruction))
            .map(|line| line.split('#').next().unwrap_or_default().trim())
            .collect()
    };
    // The X is played if a trigger was counted at address 1, and waited out if none was.
    assert_eq!(get_lines("set_latch_en"), ["set_latch_en 1,4"]);
    assert_eq!(get_lines("latch_rst").len(), 1);
    assert_eq!(
        get_lines("set_cond"),
        ["set_cond 1,1,0,4", "set_cond 1,1,1,4", "set_cond 0,0,0,0"]
    );
    assert_eq!(get_lines("play").len(), 2);
    assert!(readout.settings.thresholded_acq_trigger_write_en);
    assert_eq!(
        readout.settings.thresholded_acq_trigger_write_address,
        Some(1)
    );
    let read: Vec<&u32> = drive
        .settings
        .thresholded_acq_trigger_read_settings
        .keys()
        .collect();
    assert_eq!(read, [&1]);

    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();

    // The cluster was told who sends a result to the trigger network and who counts it.
    let sent = cluster.get_sequencer_config(QRM_SLOT, 0).unwrap();
    assert_eq!(sent["acq"][0]["th_acq_trg_map"]["en"], true);
    assert_eq!(sent["acq"][0]["th_acq_trg_map"]["addr"], 1);
    let counted = cluster.get_sequencer_config(QCM_SLOT, 0).unwrap();
    assert_eq!(counted["seq_proc"]["trg"][0]["count_threshold"], 1);
    assert_eq!(counted["seq_proc"]["trg"][0]["threshold_invert"], false);
    assert_eq!(results.keys().collect::<Vec<_>>(), ["c[0]", "c[1]"]);
    assert_eq!(results["c[0]"].repetitions, SHOTS);
}

#[test]
fn a_program_plays_on_a_bit_that_is_0_and_on_what_is_left_after_an_if() {
    let program = "OPENQASM 3; qubit q; bit[3] c; c[0] = measure q;
        switch (c[0]) { case 0 { z q; } default { x q; } }
        if (!c[0]) { x q; } else { y q; c[1] = measure q; }";

    let compiled = compile(program, SHOTS, &get_device(), &get_hardware()).unwrap();

    let instructions = &compiled.clusters["cluster0"];
    let get_conditions = |slot: u32| -> Vec<String> {
        let program = &instructions.modules[&slot].sequencers[&0].sequence.program;
        let lines = program.lines().map(str::trim);
        lines
            .filter(|line| line.starts_with("set_cond 1,"))
            .map(|line| line.split('#').next().unwrap_or_default().trim().to_owned())
            .collect()
    };
    // Each is played on its operator and waited out on the other: none, any, none, any.
    assert_eq!(
        get_conditions(QCM_SLOT),
        [
            "set_cond 1,1,1,4",
            "set_cond 1,1,0,4",
            "set_cond 1,1,0,4",
            "set_cond 1,1,1,4",
            "set_cond 1,1,1,4",
            "set_cond 1,1,0,4",
            "set_cond 1,1,0,4",
            "set_cond 1,1,1,4",
        ]
    );
    // The readout of the 'else' is acquired on the condition.
    assert_eq!(
        get_conditions(QRM_SLOT),
        ["set_cond 1,1,0,4", "set_cond 1,1,1,4"]
    );

    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();
    assert_eq!(results.keys().collect::<Vec<_>>(), ["c[0]", "c[1]"]);
}

#[test]
fn a_program_plays_on_what_a_calibration_captured_and_on_what_a_box_measured() {
    let get_conditions = |program: &str| -> Vec<String> {
        let compiled = compile(program, SHOTS, &get_device(), &get_hardware()).unwrap();
        let instructions = &compiled.clusters["cluster0"];
        let program = &instructions.modules[&QCM_SLOT].sequencers[&0]
            .sequence
            .program;
        let lines = program.lines().map(str::trim);
        lines
            .filter(|line| line.starts_with("set_cond 1,"))
            .map(|line| line.split('#').next().unwrap_or_default().trim().to_owned())
            .collect()
    };

    // The capture that the 'defcal measure' of the example returns is what the drive plays on.
    let captured = format!("{CALIBRATED}\nif (c) x q;");
    assert_eq!(
        get_conditions(&captured),
        ["set_cond 1,1,0,4", "set_cond 1,1,1,4"]
    );
    // A bit that is 1 beside the one that is measured leaves an 'if' on the measured one.
    let boxed = "OPENQASM 3; qubit q; bit[2] c; c[1] = 1;
        box[4us] { box[2us] { c[0] = measure q; } }
        if (c == 2) x q;";
    assert_eq!(
        get_conditions(boxed),
        ["set_cond 1,1,1,4", "set_cond 1,1,0,4"]
    );
}

#[test]
fn a_program_that_computes_its_gates_compiles_as_the_one_written_out() {
    let computed = "
        qubit q; bit c;
        let target = q;
        float theta = pi;
        int turn = 0;
        while (true) {
            turn += 1;
            if (turn > 3) break;
            switch (turn) {
                case 1 { rx(theta) target; }
                default { ry(theta) target; }
            }
            theta /= 2;
        }
        c = measure target;";
    let written = "qubit q; bit c; rx(pi) q; ry(pi / 2) q; ry(pi / 4) q; c = measure q;";
    let (device, hardware) = (get_device(), get_hardware());

    let computed = compile(computed, SHOTS, &device, &hardware).unwrap();
    let written = compile(written, SHOTS, &device, &hardware).unwrap();

    for slot in [QCM_SLOT, QRM_SLOT] {
        let get_program = |compiled: &CompiledInstructions| {
            let module = &compiled.clusters["cluster0"].modules[&slot];
            module.sequencers[&0].sequence.program.clone()
        };
        let program = get_program(&computed);
        assert_eq!(program, get_program(&written));
        assert!(program.contains("play "), "{program}");
    }
}

#[test]
fn a_program_with_stretches_and_durations_compiles_as_the_one_written_out() {
    // An x takes 20 ns: the stretch centres it in the box, and the wait after it is as long
    // as two of them.
    let computed = "qubit q; bit c; stretch a;
        box[200ns] { delay[a] q; x q; delay[a] q; }
        delay[durationof({ x q; x q; })] q;
        c = measure q;";
    let written = "qubit q; bit c;
        box[200ns] { delay[90ns] q; x q; delay[90ns] q; }
        delay[40ns] q;
        c = measure q;";
    let (device, hardware) = (get_device(), get_hardware());

    let computed = compile(computed, SHOTS, &device, &hardware);
    let computed = computed.unwrap_or_else(|error| panic!("{error}"));
    let written = compile(written, SHOTS, &device, &hardware);
    let written = written.unwrap_or_else(|error| panic!("{error}"));

    for slot in [QCM_SLOT, QRM_SLOT] {
        let get_program = |compiled: &CompiledInstructions| {
            let module = &compiled.clusters["cluster0"].modules[&slot];
            module.sequencers[&0].sequence.program.clone()
        };
        assert_eq!(get_program(&computed), get_program(&written));
    }
}

#[test]
fn a_calibration_that_computes_its_pulses_compiles_as_the_one_written_out() {
    let frames = "defcalgrammar \"openpulse\";
        cal { port q0_mw; frame q0_01 = newframe(q0_mw, 5.1e9, 0.0); }";
    // A loop, a variable, a subroutine, the scale of the frame, a phase that is set after a
    // gate of the device shifted it, and a gate with a modifier that is done by a 'defcal'.
    let computed = format!(
        "{frames}
        def get_amplitude(int turn) -> float {{ return 0.1 * turn; }}
        defcal x $0 {{ play(q0_01, sum(constant(0.1, 20ns), constant(0.1, 20ns))); }}
        rz(pi / 2) $0;
        cal {{
            set_phase(q0_01, pi / 4);
            set_scale(q0_01, 0.5);
            for int turn in [1:2] {{ play(q0_01, constant(2 * get_amplitude(turn), 20ns)); }}
        }}
        gate twice a {{ x a; x a; }}
        inv @ twice $0;"
    );
    // The device does rz(pi / 2) by a shift of the clock of -90 degrees.
    let written = format!(
        "{frames}
        cal {{ waveform both = {{0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1,
            0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1}}; }}
        rz(pi / 2) $0;
        cal {{
            shift_phase(q0_01, 3 * pi / 4);
            play(q0_01, constant(0.1, 20ns));
            play(q0_01, constant(0.2, 20ns));
            play(q0_01, both);
            play(q0_01, both);
        }}"
    );
    let (device, hardware) = (get_device(), get_hardware());

    let computed = compile(&computed, SHOTS, &device, &hardware);
    let computed = computed.unwrap_or_else(|error| panic!("{error}"));
    let written = compile(&written, SHOTS, &device, &hardware);
    let written = written.unwrap_or_else(|error| panic!("{error}"));

    let get_sequence = |compiled: &CompiledInstructions| {
        let module = &compiled.clusters["cluster0"].modules[&QCM_SLOT];
        module.sequencers[&0].sequence.clone()
    };
    let (computed, written) = (get_sequence(&computed), get_sequence(&written));
    assert_eq!(computed.program, written.program);
    let lines = computed.program.lines().map(str::trim_start);
    let plays = lines.filter(|line| line.starts_with("play ")).count();
    assert_eq!(plays, 4, "{}", computed.program);
}

#[test]
fn a_program_is_refused_at_the_stage_that_cannot_take_it() {
    let (device, hardware) = (get_device(), get_hardware());
    let cases = [
        // The parser.
        (
            "qubit q;\nh q",
            ErrorKind::InvalidInput,
            "line 2, column 4: expected ';'",
        ),
        // The conversion to a schedule.
        (
            "qubit q;\nfoo q;",
            ErrorKind::InvalidInput,
            "line 2, column 1: there is no gate named 'foo'",
        ),
        (
            "qubit q;\noutput float t;",
            ErrorKind::InvalidInput,
            "line 2, column 14: the output 't' is given no value",
        ),
        (
            "qubit q;\nint n;\nwhile (n < 2) x q;",
            ErrorKind::InvalidInput,
            "line 3, column 8: 'n' has no value yet",
        ),
        // The same, for this device: its configuration has one qubit and no edge.
        (
            "qubit[2] q;\ncx q[0], q[1];",
            ErrorKind::InvalidInput,
            "line 2, column 1: CNOT is on 'q1', which is not an element",
        ),
        // The compilation to device: the device configuration has one qubit.
        ("qubit[2] q;\nx q[1];", ErrorKind::InvalidInput, "'q1'"),
        // A program that does nothing.
        ("OPENQASM 3;", ErrorKind::InvalidInput, "nothing to run"),
        (
            "qubit q; id q; delay[0ns] q;",
            ErrorKind::InvalidInput,
            "nothing to run",
        ),
        // The compilation to hardware: what a cluster cannot play.
        (
            "defcalgrammar \"openpulse\";\ncal { port q0_mw; frame q0_01 = newframe(q0_mw, 5.1e9, 0);\nplay(q0_01, constant(0.1, 3ns)); }",
            ErrorKind::InvalidInput,
            "port 'q0:mw', clock 'q0.01': a pulse that starts at 0 ns lasts 3 ns",
        ),
        (
            "defcalgrammar \"openpulse\";\ncal { port q0_mw; frame q0_01 = newframe(q0_mw, 5.1e9, 0);\nset_frequency(q0_01, 5e9); shift_frequency(q0_01, 1e6); play(q0_01, constant(0.1, 20ns)); }",
            ErrorKind::InvalidInput,
            "the frequency of the clock 'q0.01' is updated at 0 ns and again at 0 ns",
        ),
        // A program that only waits.
        (
            "qubit q; delay[100ns] q;",
            ErrorKind::InvalidInput,
            "nothing to run: it plays no pulse",
        ),
    ];
    for (program, kind, text) in cases {
        let result = compile(program, SHOTS, &device, &hardware);
        let error = result.expect_err(program);

        assert_eq!(error.kind, kind, "{program}: {error}");
        assert!(error.to_string().contains(text), "{program}: {error}");
    }
    let no_shots = compile(PROGRAM, 0, &device, &hardware).unwrap_err();
    assert_eq!(no_shots.kind, ErrorKind::InvalidInput, "{no_shots}");
}

#[test]
fn a_program_that_calibrates_its_gates_runs_as_it_says() {
    let compiled = compile(CALIBRATED, SHOTS, &get_device(), &get_hardware()).unwrap();

    let instructions = &compiled.clusters["cluster0"];
    let get_lines = |slot: u32, instruction: &str| -> Vec<String> {
        let program = &instructions.modules[&slot].sequencers[&0].sequence.program;
        let lines = program.lines().map(str::trim);
        let found = lines.filter(|line| line.starts_with(instruction));
        found.map(str::to_owned).collect()
    };
    // The X of the program: one pulse of 20 ns, and not the 40 ns of the device.
    let drive = &instructions.modules[&QCM_SLOT].sequencers[&0].sequence;
    assert_eq!(get_lines(QCM_SLOT, "play ").len(), 1);
    assert!(
        drive
            .waveforms
            .values()
            .all(|waveform| waveform.data.len() == 20)
    );
    // The readout: a tone, and an acquisition of 200 ns that starts 100 ns into it.
    let readout = &instructions.modules[&QRM_SLOT].sequencers[&0];
    assert_eq!(get_lines(QRM_SLOT, "acquire ").len(), 1);
    assert_eq!(readout.settings.integration_length_acq, Some(200));
    let between: Vec<String> = instructions.modules[&QRM_SLOT].sequencers[&0]
        .sequence
        .program
        .lines()
        .map(str::trim)
        .skip_while(|line| !line.starts_with("set_awg_offs") && !line.starts_with("play"))
        .take_while(|line| !line.starts_with("acquire"))
        .filter(|line| line.starts_with("upd_param") || line.starts_with("wait"))
        .map(str::to_owned)
        .collect();
    let waited: u32 = between
        .iter()
        .map(|line| {
            let number = line.split_whitespace().nth(1).unwrap_or_default();
            number.parse::<u32>().unwrap_or_default()
        })
        .sum();
    assert_eq!(waited, 100, "{between:?}");

    let emulator = start_emulator(&ClusterConfig {
        modules: BTreeMap::from([(QCM_SLOT, ModuleType::QcmRf), (QRM_SLOT, ModuleType::QrmRf)]),
        ..ClusterConfig::default()
    });
    let mut cluster = Cluster::connect(&emulator.get_address(), TIMEOUT).unwrap();
    cluster.prepare(instructions).unwrap();
    cluster.start(instructions).unwrap();
    cluster.wait_done(instructions, TIMEOUT).unwrap();
    let results = cluster.get_results(instructions).unwrap();
    let AcquisitionValues::Thresholded(values) = &results["c"].values else {
        panic!("{:?}", results["c"]);
    };
    assert_eq!(values.len(), SHOTS as usize);
}
