# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

import math
from pathlib import Path

import pytest
import rfqontrol
from rfqontrol import (
    DeviceConfig,
    ErrorKind,
    RfqontrolError,
    Schedule,
    OutputType,
    compile_to_device,
    compute_outputs,
    convert_to_schedule,
)
from rfqontrol.operations import LoopStrategy
from rfqontrol.qblox import (
    AcquisitionProtocol,
    AcquisitionResult,
    BinMode,
    Cluster,
    HardwareConfig,
)

TIMEOUT = 5.0
DATA = Path(__file__).resolve().parents[3] / "crates/interface/rust/examples/data"
PROGRAM = (DATA / "program.qasm").read_text()
CALIBRATED = (DATA / "calibrated.qasm").read_text()
FEEDBACK = (DATA / "feedback.qasm").read_text()
DEVICE = DeviceConfig.from_file(DATA / "device_config.yaml")
HARDWARE = HardwareConfig.from_file(DATA / "hardware_config.json")
SHOTS = 16


def test_a_program_is_converted_to_a_schedule():
    schedule = convert_to_schedule(PROGRAM).to_dict()

    assert schedule["repetitions"] == 1
    assert schedule["operations"] == [
        {"name": "Reset", "qubits": ["q0"]},
        {"name": "H", "qubits": ["q0"]},
        {
            "name": "Measure",
            "qubits": ["q0"],
            "acq_label": "c",
            "acq_protocol": "ThresholdedIQIntegration",
            "average_segment_repetitions": False,
        },
    ]
    # The schedule is one the next stage takes, once it says how often to run.
    schedule["repetitions"] = SHOTS
    timed = compile_to_device(Schedule.from_dict(schedule), DEVICE).to_dict()
    assert timed["repetitions"] == SHOTS
    assert timed["operations"][-1]["name"] == "ThresholdedIQIntegration"


def test_a_program_that_computes_is_converted_as_the_one_written_out():
    computed = """
        qubit[2] q;
        let pair = q[0] ++ q[1];
        float theta = pi;
        int turn = 0;
        while (turn < 3) {
            switch (turn) {
                case 0 { rx(theta) pair[0]; }
                default { rz(theta) pair[turn - 1]; }
            }
            theta /= 2;
            turn += 1;
        }
    """
    written = "qubit[2] q; rx(pi) q[0]; rz(pi / 2) q[0]; rz(pi / 4) q[1];"

    assert convert_to_schedule(computed) == convert_to_schedule(written)


def test_a_gate_of_the_old_library_and_a_gate_with_many_controls_are_few_gates():
    def count(program):
        operations = convert_to_schedule(program).to_dict()["operations"]
        return sum(operation["name"] == "CNOT" for operation in operations)

    qubits = ", ".join(f"q[{index}]" for index in range(9))
    assert count(f"qubit[9] q; ctrl(8) @ x {qubits};") == 734
    assert count('include "qelib1.inc"; qubit[5] q; c4x q[0], q[1], q[2], q[3], q[4];') == 58
    assert count("qubit[2] q; rzz(0.7) q[0], q[1];") == 2
    # A root of a gate on two qubits, and what the library makes in one rotation.
    assert count("qubit[2] q; pow(0.5) @ swap q[0], q[1];") == 3
    root = convert_to_schedule("qubit q; pow(0.5) @ x q;").to_dict()["operations"]
    assert [operation["name"] for operation in root] == ["Rxy"]
    assert root[0]["theta"] == pytest.approx(90.0)
    assert root[0]["phi"] == pytest.approx(0.0)


def test_a_box_and_a_gate_of_a_given_length_are_schedules_of_that_length():
    schedule = convert_to_schedule("qubit q;\nbox[100ns] { x q; }\ny[60ns] q;").to_dict()

    box, gate = (operation["schedule"] for operation in schedule["operations"])
    assert (box["name"], box["duration"]) == ("box at line 2, column 1", 100e-9)
    assert (gate["name"], gate["duration"]) == ("gate at line 3, column 1", 60e-9)
    timed = compile_to_device(Schedule.from_dict(schedule), DEVICE).to_dict()
    starts = [
        round(operation["time"] * 1e9)
        for operation in timed["operations"]
        if operation["name"] == "DRAGPulse"
    ]
    assert starts == [0, 100]

    with pytest.raises(RfqontrolError) as raised:
        rfqontrol.compile("qubit q;\nbox[30ns] { x q; x q; }", DEVICE, HARDWARE, SHOTS)
    assert raised.value.kind == ErrorKind.INVALID_INPUT
    assert "is given 30 ns and its operations take" in str(raised.value)


def test_a_sweep_is_a_loop_unless_loops_are_written_out():
    program = "qubit q; for int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }"

    looped = convert_to_schedule(program).to_dict()["operations"]
    written = convert_to_schedule(program, loop_strategy=LoopStrategy.UNROLLED).to_dict()["operations"]

    assert [operation["name"] for operation in looped] == ["LoopOperation"]
    assert len(written) == 8


def test_dt_is_as_long_as_the_time_step_that_is_given():
    program = "qubit q; delay[25dt] q; x q;"

    schedule = convert_to_schedule(program, time_step=4e-9).to_dict()

    assert schedule == convert_to_schedule("qubit q; delay[100ns] q; x q;").to_dict()
    compiled = rfqontrol.compile(program, DEVICE, HARDWARE, SHOTS, time_step=4e-9)
    assert compiled == rfqontrol.compile("qubit q; delay[100ns] q; x q;", DEVICE, HARDWARE, SHOTS)
    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(program)
    assert (raised.value.kind, raised.value.line) == (ErrorKind.UNSUPPORTED, 1)
    assert "the unit 'dt' has no length here" in str(raised.value)
    with pytest.raises(RfqontrolError, match="the time step is a number of seconds above 0") as raised:
        convert_to_schedule(program, time_step=0.0)
    assert raised.value.kind == ErrorKind.INVALID_INPUT
    for time_step in (math.nan, math.inf):
        with pytest.raises(RfqontrolError, match="the time step is a number of seconds above 0") as raised:
            convert_to_schedule(program, time_step=time_step)
        assert raised.value.kind == ErrorKind.INVALID_INPUT
    # True is the number 1 to Python, and is no length of time.
    with pytest.raises(TypeError, match="'time_step' must be a number, not bool"):
        convert_to_schedule(program, time_step=True)


def test_a_program_is_given_its_inputs_and_the_files_it_includes():
    program = """
        include "mygates.inc";
        input angle theta;
        input int n;
        input bool flip;
        input duration wait;
        qubit[4] q;
        turn(theta) q[n];
        if (flip) x q[0];
        delay[wait] q[0];
    """
    includes = {"mygates.inc": "gate turn(a) q { rx(a) q; }"}
    inputs = {"theta": math.pi / 2, "n": 3, "flip": True, "wait": 40e-9}

    schedule = convert_to_schedule(program, inputs=inputs, includes=includes).to_dict()

    written = "qubit[4] q; rx(pi / 2) q[3]; x q[0]; delay[40ns] q[0];"
    assert schedule == convert_to_schedule(written).to_dict()

    one_qubit = "input float theta; qubit q; bit c; rx(theta) q; c = measure q;"
    compiled = rfqontrol.compile(one_qubit, DEVICE, HARDWARE, SHOTS, inputs={"theta": math.pi})
    assert compiled == rfqontrol.compile("qubit q; bit c; x q; c = measure q;", DEVICE, HARDWARE, SHOTS)


@pytest.mark.parametrize(
    ("inputs", "includes", "text", "place"),
    [
        ({}, {}, "the input 'theta' is given no value", (1, 13)),
        ({"theta": 1.0, "phi": 2.0}, {"a.inc": ""}, "the program has no input 'phi'", (None, None)),
        ({"theta": True}, {}, "the value of the input 'theta' is true or false", (1, 13)),
        ({"theta": 1.0}, {}, "the file 'a.inc' is included and was not given", (1, 20)),
        ({"theta": 1.0}, {"a.inc": "foo $0;"}, "in 'a.inc', line 1, column 1: there is no gate", (1, 20)),
    ],
)
def test_what_a_program_is_given_wrongly_is_refused(inputs, includes, text, place):
    program = "input float theta; include \"a.inc\";"

    with pytest.raises(RfqontrolError) as raised:
        convert_to_schedule(program, inputs=inputs, includes=includes)

    assert raised.value.kind == ErrorKind.INVALID_INPUT
    assert text in str(raised.value)
    assert (raised.value.line, raised.value.column) == place


def test_a_program_with_calibrations_is_converted_to_pulses():
    schedule = convert_to_schedule(CALIBRATED).to_dict()

    assert schedule["clocks"] == {"q0.01": 5.1e9, "q0.ro": 7.2e9}
    assert [operation["name"] for operation in schedule["operations"]] == [
        "Reset",
        "DRAGPulse",
        "SquarePulse",
        "IdlePulse",
        "ThresholdedIQIntegration",
    ]
    assert schedule["operations"][1] == {
        "name": "DRAGPulse",
        "amplitude": 0.4,
        "beta": 1e-10,
        "duration": 2e-8,
        "port": "q0:mw",
        "clock": "q0.01",
        "sigma": 5e-9,
        "phase": 0.0,
        "label": "1",
    }
    compiled = rfqontrol.compile(CALIBRATED, DEVICE, HARDWARE, repetitions=SHOTS)
    readout = compiled.clusters["cluster0"].to_dict()["modules"][4]["sequencers"][0]
    assert readout["acq_hardware_mapping"][0]["acq_label"] == "c"


def test_a_calibration_that_computes_its_pulses_compiles_as_the_one_written_out():
    frames = """defcalgrammar "openpulse";
        cal { port q0_mw; frame q0_01 = newframe(q0_mw, 5.1e9, 0.0); }
        """
    computed = frames + """
        def get_amplitude(int turn) -> float { return 0.1 * turn; }
        defcal x $0 { play(q0_01, constant(0.2, 20ns)); }
        rz(pi / 2) $0;
        cal {
            set_phase(q0_01, pi / 4);
            set_scale(q0_01, 0.5);
            for int turn in [1:2] { play(q0_01, constant(2 * get_amplitude(turn), 20ns)); }
        }
        gate twice a { x a; x a; }
        inv @ twice $0;"""
    # The device does rz(pi / 2) by a shift of the clock of -90 degrees. The scale of the frame
    # stays: the gates after it are played at half too.
    written = frames + """
        rz(pi / 2) $0;
        cal {
            shift_phase(q0_01, 3 * pi / 4);
            play(q0_01, constant(0.1, 20ns));
            play(q0_01, constant(0.2, 20ns));
            play(q0_01, constant(0.1, 20ns));
            play(q0_01, constant(0.1, 20ns));
        }"""

    schedule = convert_to_schedule(computed).to_dict()

    names = [operation["name"] for operation in schedule["operations"]]
    assert names == ["Rz", "SetClockPhase"] + ["SquarePulse"] * 4
    compiled = rfqontrol.compile(computed, DEVICE, HARDWARE, SHOTS)
    assert compiled == rfqontrol.compile(written, DEVICE, HARDWARE, SHOTS)


def test_a_program_is_compiled_in_one_call_as_in_its_stages():
    schedule = convert_to_schedule(PROGRAM).to_dict()
    schedule["repetitions"] = SHOTS
    in_stages = rfqontrol.qblox.compile(compile_to_device(Schedule.from_dict(schedule), DEVICE), HARDWARE)

    compiled = rfqontrol.compile(PROGRAM, DEVICE, HARDWARE, repetitions=SHOTS)

    assert compiled == in_stages
    assert compiled.clusters["cluster0"].to_dict()["repetitions"] == SHOTS
    assert rfqontrol.compile(PROGRAM, DEVICE, HARDWARE).clusters["cluster0"].to_dict()["repetitions"] == 1


def test_a_program_runs_and_a_value_comes_back_for_every_shot(start_emulator):
    address = start_emulator("--module", "2=qcm-rf", "--module", "4=qrm-rf")
    instructions = rfqontrol.compile(PROGRAM, DEVICE, HARDWARE, SHOTS).clusters["cluster0"]

    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        results = cluster.get_results(instructions)

    assert list(results) == ["c"]
    assert results["c"].protocol.value == "ThresholdedIQIntegration"
    assert results["c"].bin_mode.value == "append"
    assert len(results["c"].values) == SHOTS


def test_a_program_plays_on_what_it_measured(start_emulator):
    address = start_emulator("--module", "2=qcm-rf", "--module", "4=qrm-rf")
    schedule = convert_to_schedule(FEEDBACK).to_dict()

    instructions = rfqontrol.compile(FEEDBACK, DEVICE, HARDWARE, SHOTS).clusters["cluster0"]
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        results = cluster.get_results(instructions)
        sent = cluster.get_sequencer_config(4, 0)
        counted = cluster.get_sequencer_config(2, 0)

    names = [operation["name"] for operation in schedule["operations"]]
    assert names == ["Reset", "H", "Measure", "ConditionalOperation", "Measure"]
    conditional = schedule["operations"][3]
    assert conditional["feedback_trigger_label"] == "q0"
    assert conditional["rel_time"] == 364e-9
    assert [op["name"] for op in conditional["body"]["schedule"]["operations"]] == ["X"]
    assert schedule["operations"][2]["feedback_trigger_label"] == "q0"
    assert "feedback_trigger_label" not in schedule["operations"][4]
    drive = instructions.to_dict()["modules"][2]["sequencers"][0]
    readout = instructions.to_dict()["modules"][4]["sequencers"][0]
    program = drive["sequence"]["program"]
    for line in ("set_latch_en 1,4", "latch_rst", "set_cond 1,1,0,4", "set_cond 0,0,0,0"):
        assert program.count(line) == 1, program
    assert drive["settings"]["thresholded_acq_trigger_read_settings"] == {
        1: {"thresholded_acq_trigger_invert": False, "thresholded_acq_trigger_count": 1}
    }
    assert readout["settings"]["thresholded_acq_trigger_write_address"] == 1
    assert sent["acq"][0]["th_acq_trg_map"] == {"en": True, "addr": 1, "inv": False}
    assert counted["seq_proc"]["trg"][0]["count_threshold"] == 1
    assert list(results) == ["c[0]", "c[1]"]
    assert len(results["c[1]"].values) == SHOTS


def test_a_program_plays_on_a_bit_that_is_0_and_on_what_is_left_after_an_if():
    program = "qubit q; bit c; c = measure q; if (!c) { x q; } else { y q; }"

    schedule = convert_to_schedule(program).to_dict()
    instructions = rfqontrol.compile(program, DEVICE, HARDWARE, SHOTS).clusters["cluster0"]

    conditionals = schedule["operations"][1:]
    assert [op["name"] for op in conditionals] == ["ConditionalOperation"] * 2
    assert conditionals[0]["feedback_trigger_operator"] == "nor"
    assert "feedback_trigger_operator" not in conditionals[1]
    drive = instructions.to_dict()["modules"][2]["sequencers"][0]["sequence"]["program"]
    lines = [line.split("#")[0].strip() for line in drive.splitlines()]
    assert [line for line in lines if line.startswith("set_cond 1,")] == [
        "set_cond 1,1,1,4",
        "set_cond 1,1,0,4",
        "set_cond 1,1,0,4",
        "set_cond 1,1,1,4",
    ]


@pytest.mark.parametrize(
    ("program", "kind", "text", "place"),
    [
        ("qubit q;\nh q", ErrorKind.INVALID_INPUT, "line 2, column 4: expected ';'", (2, 4)),
        (
            "qubit q;\nfoo q;",
            ErrorKind.INVALID_INPUT,
            "line 2, column 1: there is no gate named 'foo'",
            (2, 1),
        ),
        ("qubit q;\noutput float t;", ErrorKind.INVALID_INPUT, "the output 't' is given no value", (2, 14)),
        ("qubit q; extern f(int) -> int;", ErrorKind.UNSUPPORTED, "'extern f' is not of a built-in function", (1, 10)),
        ("qubit q; int n; rx(n) q;", ErrorKind.INVALID_INPUT, "'n' has no value yet", (1, 20)),
        # What the program asks of the device is found after it is converted: it has no place.
        ("qubit[2] q; x q[1];", ErrorKind.INVALID_INPUT, "'q1'", (None, None)),
    ],
)
def test_a_program_that_is_refused_says_where(program, kind, text, place):
    with pytest.raises(RfqontrolError) as raised:
        rfqontrol.compile(program, DEVICE, HARDWARE)

    assert raised.value.kind == kind
    assert text in str(raised.value)
    assert (raised.value.line, raised.value.column) == place


def test_an_error_of_a_wrong_argument_has_no_place():
    with pytest.raises(RfqontrolError) as raised:
        rfqontrol.compile(PROGRAM, DEVICE, HARDWARE, repetitions=0)

    assert (raised.value.kind, raised.value.line, raised.value.column) == (
        ErrorKind.INVALID_INPUT,
        None,
        None,
    )


def test_arguments_of_the_wrong_type_are_type_errors():
    with pytest.raises(TypeError):
        convert_to_schedule(None)
    with pytest.raises(TypeError):
        rfqontrol.compile(PROGRAM, 3, HARDWARE)
    with pytest.raises(TypeError):
        rfqontrol.compile(PROGRAM, DEVICE, HARDWARE, repetitions="many")
    for value in ("1", None, object()):
        with pytest.raises(TypeError, match="'inputs'\\['theta'\\] must be a bool, an int, a float"):
            convert_to_schedule("input float theta;", inputs={"theta": value})
    for repetitions in (-1, 0):
        with pytest.raises(RfqontrolError, match="repetitions") as raised:
            rfqontrol.compile(PROGRAM, DEVICE, HARDWARE, repetitions=repetitions)
        assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_an_input_that_is_an_array_is_given_a_list():
    program = "input array[int, 2, 2] places; qubit[4] q; x q[places[1, 0]];"

    schedule = convert_to_schedule(program, inputs={"places": [[0, 1], [3, 2]]}).to_dict()

    assert schedule["operations"] == [{"name": "X", "qubit": "q3"}]
    with pytest.raises(RfqontrolError, match="the input 'places' has 2 here, and is given 1") as raised:
        convert_to_schedule(program, inputs={"places": [[0, 1]]})
    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_a_calibration_declares_bits_and_names_a_frame_again():
    program = """defcalgrammar "openpulse";
cal {
    port q0_mw;
    frame q0_01 = newframe(q0_mw, 5.1e9, 0);
    let drive = q0_01;
    bit[2] flags = "01";
    if (flags[0]) play(drive, constant(0.1, 20ns));
    if (flags[1]) play(drive, constant(0.9, 20ns));
}
"""

    schedule = convert_to_schedule(program).to_dict()

    assert [op["name"] for op in schedule["operations"]] == ["SquarePulse"]
    assert schedule["operations"][0]["port"] == "q0:mw"
    with pytest.raises(RfqontrolError, match="'flags' is declared in a 'cal'") as raised:
        convert_to_schedule(program + "qubit q; if (flags[0]) x q;")
    assert raised.value.kind == ErrorKind.INVALID_INPUT


def test_a_program_plays_on_a_bit_that_was_measured_in_a_box():
    program = "qubit q; bit[2] c; c[1] = 1; box[2us] { c[0] = measure q; } if (c == 3) x q;"

    conditional = convert_to_schedule(program).to_dict()["operations"][1]
    instructions = rfqontrol.compile(program, DEVICE, HARDWARE, SHOTS).clusters["cluster0"]

    assert conditional["name"] == "ConditionalOperation"
    assert conditional["feedback_trigger_label"] == "q0"
    drive = instructions.to_dict()["modules"][2]["sequencers"][0]["sequence"]["program"]
    assert "set_cond 1,1,0,4" in drive


def test_a_program_compiled_as_late_as_possible_does_each_gate_right_before_the_next_on_its_qubit():
    device_json = (Path(__file__).resolve().parents[3] / "tests/reference/devices/two_qubits.json").read_text()
    soon = DeviceConfig.from_json(device_json)
    late = DeviceConfig.from_json(device_json.replace('"asap"', '"alap"'))
    assert late.scheduling_strategy == rfqontrol.SchedulingStrategy.ALAP
    schedule = convert_to_schedule("bit[2] c; rx(pi) $1; reset $0; c[0] = measure $0; c[1] = measure $1;")

    def get_starts(device):
        operations = compile_to_device(schedule, device).to_dict()["operations"]
        return {(operation["name"], operation.get("port")): round(operation["time"] * 1e9) for operation in operations}

    # The rx is not done at the start, beside the 200 µs reset of the other qubit, but right
    # before the measurement of its own, which ends with that of q0 (2.1 µs; that of q1 is 1.8 µs).
    assert get_starts(soon)[("DRAGPulse", "q1:mw")] == 0
    starts = get_starts(late)
    assert starts[("DRAGPulse", "q1:mw")] == 200_280
    assert starts[("SquarePulse", "q1:res")] == 200_300
    assert starts[("SquarePulse", "q0:res")] == 200_000


def test_a_calibration_compiled_as_late_as_possible_keeps_its_times():
    device_json = (Path(__file__).resolve().parents[3] / "tests/reference/devices/two_qubits.json").read_text()
    late = DeviceConfig.from_json(device_json.replace('"asap"', '"alap"'))
    program = """defcalgrammar "openpulse";
        cal { port q0_mw; port q0_res;
              frame q0_01 = newframe(q0_mw, 5.1e9, 0.0); frame q0_ro = newframe(q0_res, 7.2e9, 0.0); }
        defcal pulses $0 {
            play(q0_01, constant(0.1, 100ns)); delay[20ns] q0_ro; play(q0_ro, constant(0.1, 40ns));
        }
        reset $1;
        pulses $0;"""

    operations = compile_to_device(convert_to_schedule(program), late).to_dict()["operations"]

    # The pulses move as one, to end with the reset: the one on the readout still 20 ns after
    # the one on the drive starts.
    starts = {operation.get("port"): round(operation["time"] * 1e9) for operation in operations}
    assert (starts["q0:mw"], starts["q0:res"]) == (199_900, 199_920)


def test_a_program_runs_and_its_outputs_are_worked_out_from_the_bits_of_each_shot(start_emulator):
    address = start_emulator("--module", "2=qcm-rf", "--module", "4=qrm-rf")
    program = """
        qubit q; bit c; c = measure q;
        output int[8] sign; sign = 1 - 2 * int(c);
        output float angle_; angle_ = pi * float(int(c));
        output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
        output bit copy; copy = c;
    """
    instructions = rfqontrol.compile(program, DEVICE, HARDWARE, SHOTS).clusters["cluster0"]
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        results = cluster.get_results(instructions)
    bits = [int(value) for value in results["c"].values]

    outputs = compute_outputs(program, results, SHOTS)

    assert outputs["sign"].kind is OutputType.INT
    assert outputs["sign"].width == 8
    assert outputs["sign"].values == tuple(1 - 2 * bit for bit in bits)
    assert outputs["angle_"].values == tuple(math.pi * bit for bit in bits)
    assert outputs["pair"].shape == (2,)
    assert outputs["pair"].values == tuple(value for bit in bits for value in (bit, 2))
    assert outputs["copy"].values == tuple(bool(bit) for bit in bits)
    with pytest.raises(RfqontrolError, match="no bit 'c'") as raised:
        compute_outputs(program, {}, SHOTS)
    assert raised.value.kind is ErrorKind.INVALID_INPUT


def test_a_duration_of_a_gate_is_converted_for_a_device() -> None:
    program = (
        "qubit q; bit c; output int n; "
        "delay[durationof({ x q; })] q; n = 1; c = measure q;"
    )

    schedule = convert_to_schedule(program, device=DEVICE)
    assert "IdlePulse" in str(schedule.to_dict())
    with pytest.raises(RfqontrolError, match="without the device") as raised:
        convert_to_schedule(program)
    assert raised.value.kind is ErrorKind.UNSUPPORTED

    results = {
        "c": AcquisitionResult(
            protocol=AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION,
            bin_mode=BinMode.APPEND,
            repetitions=1,
            values=[0.0],
        )
    }
    assert compute_outputs(program, results, 1, device=DEVICE)["n"].values == (1,)
    with pytest.raises(RfqontrolError, match="without the device"):
        compute_outputs(program, results, 1)
