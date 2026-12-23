# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Tests of reading the OpenQASM 3 circuits of gate-level and pulse-level jobs: what the
device takes, where their acquisitions go and what their pulses do"""

import math

import numpy as np
import pytest
import rfqontrol
import toml
from rfqontrol.operations import LoopStrategy

from libs.device_parameters import BackendConfig
from libs.quantum_executor.base.circuits import (
    CircuitReadout,
    Measurement,
    QasmCircuit,
)
from libs.quantum_executor.base.pulses import (
    Capture,
    FrameUse,
    FrequencySetting,
    Play,
)
from libs.quantum_executor.rfqontrol.circuits import (
    MAX_OPERATIONS,
    GateNeed,
    ReadCircuit,
    read_circuit,
)
from libs.quantum_executor.rfqontrol.configuration import get_reading_config
from tests.utils.circuits import (
    get_gate_level_seed,
    get_operator,
    get_qasm,
    get_unitary,
    is_equal_up_to_phase,
)
from tests.utils.env import TEST_BACKEND_SETTINGS_FILE
from utils.exc import UnsupportedCircuitError

_DT = 1e-9
_HALF_PI = math.pi / 2


# the middle of each of the sample times of 40 ns
_TIMES = (np.arange(40) + 0.5) * _DT
_D = 40e-9


def _u(theta: float, phi: float, lam: float) -> np.ndarray:
    """OpenQASM's U, which defines its single-qubit gates"""
    cos, sin = math.cos(theta / 2), math.sin(theta / 2)
    return np.array(
        [
            [cos, -np.exp(1j * lam) * sin],
            [np.exp(1j * phi) * sin, np.exp(1j * (phi + lam)) * cos],
        ]
    )


def _rz(theta: float) -> np.ndarray:
    return np.diag([np.exp(-0.5j * theta), np.exp(0.5j * theta)])


def _p(lam: float) -> np.ndarray:
    return np.diag([1, np.exp(1j * lam)])


def _rx(theta: float) -> np.ndarray:
    return _u(theta, -_HALF_PI, _HALF_PI)


def _ry(theta: float) -> np.ndarray:
    return _u(theta, 0.0, 0.0)


def _controlled(matrix: np.ndarray) -> np.ndarray:
    """The matrix controlled by one more qubit, the first"""
    size = len(matrix)
    return np.block(
        [[np.eye(size), np.zeros((size, size))], [np.zeros((size, size)), matrix]]
    )


_X = np.array([[0, 1], [1, 0]])
_Y = np.array([[0, -1j], [1j, 0]])
_Z = np.diag([1, -1])
_H = np.array([[1, 1], [1, -1]]) / math.sqrt(2)
_SX = np.array([[1 + 1j, 1 - 1j], [1 - 1j, 1 + 1j]]) / 2
_SWAP = np.array([[1, 0, 0, 0], [0, 0, 1, 0], [0, 1, 0, 0], [0, 0, 0, 1]])

# (OpenQASM statements, the textbook matrices of their gates and the qubits of each)
_UNITARIES = [
    ("rz(0.7) $0;", [(_rz(0.7), (0,))]),
    ("p(-1.2) $1;", [(_p(-1.2), (1,))]),
    ("z $0;", [(_Z, (0,))]),
    ("s $0;", [(_p(_HALF_PI), (0,))]),
    ("sdg $1;", [(_p(-_HALF_PI), (1,))]),
    ("t $0;", [(_p(math.pi / 4), (0,))]),
    ("tdg $0;", [(_p(-math.pi / 4), (0,))]),
    ("rx(0.7) $0;", [(_rx(0.7), (0,))]),
    ("ry(-0.4) $1;", [(_ry(-0.4), (1,))]),
    ("x $0;", [(_X, (0,))]),
    ("y $1;", [(_Y, (1,))]),
    ("sx $0;", [(_SX, (0,))]),
    ("id $0;", [(np.eye(2), (0,))]),
    ("i $0;", [(np.eye(2), (0,))]),
    ("h $0;", [(_H, (0,))]),
    ("U(0.1, 0.2, 0.3) $1;", [(_u(0.1, 0.2, 0.3), (1,))]),
    ("cz $0, $1;", [(_controlled(_Z), (0, 1))]),
    ("cx $0, $1;", [(_controlled(_X), (0, 1))]),
    ("cx $1, $0;", [(_controlled(_X), (1, 0))]),
    ("swap $0, $1;", [(_SWAP, (0, 1))]),
    ("cy $0, $1;", [(_controlled(_Y), (0, 1))]),
    ("cp(0.4) $0, $1;", [(_controlled(_p(0.4)), (0, 1))]),
    ("cphase(0.4) $1, $0;", [(_controlled(_p(0.4)), (1, 0))]),
    ("crx(0.4) $0, $1;", [(_controlled(_rx(0.4)), (0, 1))]),
    ("cry(0.4) $1, $0;", [(_controlled(_ry(0.4)), (1, 0))]),
    ("crz(0.4) $1, $0;", [(_controlled(_rz(0.4)), (1, 0))]),
    ("ch $0, $1;", [(_controlled(_H), (0, 1))]),
    ("ccx $0, $1, $2;", [(_controlled(_controlled(_X)), (0, 1, 2))]),
    ("cswap $2, $0, $1;", [(_controlled(_SWAP), (2, 0, 1))]),
    (
        "cu(0.1, 0.2, 0.3, 0.4) $0, $1;",
        [(_controlled(np.exp(0.4j) * _u(0.1, 0.2, 0.3)), (0, 1))],
    ),
    ("u2(0.2, 0.3) $0;", [(_u(_HALF_PI, 0.2, 0.3), (0,))]),
    (
        "rx(-pi/2) $0; rz(-pi/2) $0; cz $0, $1; rz(pi/2) $1; sx $1;",
        [
            (_rx(-_HALF_PI), (0,)),
            (_rz(-_HALF_PI), (0,)),
            (_controlled(_Z), (0, 1)),
            (_rz(_HALF_PI), (1,)),
            (_SX, (1,)),
        ],
    ),
    (
        "rz(2 * π / 8 - sin(0.5) ** 2) $0;",
        [(_rz(math.pi / 4 - math.sin(0.5) ** 2), (0,))],
    ),
    ("gate sxdg _q { s _q; h _q; s _q; }\nsxdg $1;", [(_SX.conj().T, (1,))]),
    (
        "gate entangle _a, _b { h _a; cx _a, _b; rz(0.3) _b; }\nentangle $1, $0;",
        [(_H, (1,)), (_controlled(_X), (1, 0)), (_rz(0.3), (0,))],
    ),
    (
        "gate twice(theta) _q { rz(theta) _q; rz(theta) _q; gphase(theta); }\n"
        "twice(0.2) $0;",
        [(_rz(0.4), (0,))],
    ),
    ("qubit[2] q;\nh q[1];\ncx q[1], q[0];", [(_H, (1,)), (_controlled(_X), (1, 0))]),
    ("qubit[2] q;\nx q;", [(_X, (0,)), (_X, (1,))]),
]

# (OpenQASM statements, classical bits, (qubit, clbit, channel) of each measurement)
_MEASUREMENTS = [
    ("x $0;\nc[0] = measure $0;", 1, [(0, 0, 0)]),
    ("x $1;\nc[0] = measure $1;", 1, [(1, 0, 0)]),
    ("c[1] = measure $0;\nc[0] = measure $1;", 2, [(0, 1, 0), (1, 0, 1)]),
    ("c[0] = measure $0;\nc[0] = measure $0;", 1, [(0, 0, 0), (0, 0, 1)]),
    ("c[0] = measure $2;", 3, [(2, 0, 0)]),
    ("measure $1 -> c[0];", 1, [(1, 0, 0)]),
    ("qubit[2] q;\nc = measure q;", 2, [(0, 0, 0), (1, 1, 1)]),
]


# (waveform, its samples by its definition)
_WAVEFORMS = [
    ("constant(0.2, 40ns)", np.full(40, 0.2)),
    (
        "gaussian(0.5, 40ns, 10ns)",
        0.5 * np.exp(-((_TIMES - _D / 2) ** 2) / (2 * 1e-8**2)),
    ),
    ("sech(0.5im, 40ns, 10ns)", 0.5j / np.cosh((_TIMES - _D / 2) / 1e-8)),
    (
        "gaussian_square(0.4, 40ns, 20ns, 4ns)",
        0.4
        * np.exp(-(np.maximum(np.abs(_TIMES - _D / 2) - 1e-8, 0) ** 2) / (2 * 4e-9**2)),
    ),
    (
        "drag(0.5, 40ns, 10ns, 2e-9)",
        0.5
        * np.exp(-((_TIMES - _D / 2) ** 2) / (2 * 1e-8**2))
        * (1 - 1j * 2e-9 * (_TIMES - _D / 2) / 1e-8**2),
    ),
    (
        "sine(0.3, 40ns, 50e6, pi/2)",
        0.3 * np.sin(2 * math.pi * 50e6 * _TIMES + math.pi / 2),
    ),
]


@pytest.fixture(scope="module")
def backend_config(tmp_path_factory) -> BackendConfig:
    """The test backend config, of q12, q13 and q14, q12 coupled to both others, with the
    seed the gate-level jobs run on"""
    seed_file = tmp_path_factory.mktemp("reading") / "seed.toml"
    seed_file.write_text(toml.dumps(get_gate_level_seed()))
    return BackendConfig.from_toml(TEST_BACKEND_SETTINGS_FILE, seed_file=str(seed_file))


@pytest.mark.parametrize("statements, matrices", _UNITARIES)
def test_the_gates_make_the_circuit_unitary(backend_config, statements, matrices):
    device = backend_config.device_config
    config = get_reading_config(
        device.qubit_numbers, [pair for pair, _ in device.qubit_ids_coupler_map], []
    )
    schedule = rfqontrol.convert_to_schedule(
        get_qasm(statements, num_clbits=0),
        device=config,
        loop_strategy=LoopStrategy.UNROLLED,
    )

    expected = np.eye(2**3)
    for matrix, qubits in matrices:
        expected = get_operator(matrix, qubits, 3) @ expected
    unitary = get_unitary(schedule.to_dict()["operations"], ["q12", "q13", "q14"])
    assert is_equal_up_to_phase(unitary, expected)


@pytest.mark.parametrize("statements, num_clbits, expected", _MEASUREMENTS)
def test_measurements_are_acquired_on_channels_in_order(
    backend_config, statements, num_clbits, expected
):
    got = _read(backend_config, statements, num_clbits=num_clbits)

    measurements = tuple(
        Measurement(qubit_id=12 + qubit, clbit=clbit) for qubit, clbit, _ in expected
    )
    assert got.readout == CircuitReadout("test", num_clbits, measurements)
    assert got.labels == tuple(f"m[{channel}]" for _, _, channel in expected)


def test_physical_qubits_keep_their_index(backend_config):
    got = _read(backend_config, "x $2;\nc[0] = measure $2;", num_clbits=1)

    assert got.readout.measurements == (Measurement(qubit_id=14, clbit=0),)
    assert got.needs == (GateNeed("drive", (14,)), GateNeed("read", (14,)))


def test_registers_are_numbered_in_the_order_they_are_declared_in(backend_config):
    got = _read(
        backend_config,
        "qubit[1] a;\nqubit[2] b;\nbit d;\nbit[2] e;\n"
        "e[1] = measure b[1];\nd = measure a[0];",
        num_clbits=0,
    )

    assert got.readout == CircuitReadout(
        "test", 3, (Measurement(14, 2), Measurement(12, 0))
    )


def test_readout_round_trips_through_its_dict():
    readout = CircuitReadout(
        name="bell",
        num_clbits=2,
        measurements=(Measurement(12, 1), Measurement(13, 0)),
    )

    assert CircuitReadout.from_dict(readout.to_dict()) == readout


@pytest.mark.parametrize(
    "statements, message",
    [
        (
            "c[0] = measure $0;\nif (c[0]) { x $0; }",
            "rfqontrol refuses the circuit: an 'if' on 'c\\[0\\]' needs the measurement",
        ),
        ("ccz $0, $1, $2;", "gate ccz is not supported"),
        ("gate loop _q { loop _q; }\nloop $0;", "gate loop is not supported"),
        ("input float theta;\nrz(theta) $0;", "inputs and outputs are not supported"),
        ("measure $0;", "a measurement that keeps no result is not supported"),
        (
            "def f(qubit q) -> bit { bit b = measure q; return b; }\nc[0] = f($0);",
            "a measurement that keeps no result is not supported",
        ),
        ("c[0] = measure $0;\nc[0] = false;", "an assignment to a classical bit"),
        ("bit d;\nc[0] = measure $0;\nd = c[0];", "an assignment to a classical bit"),
        ('include "other.inc";\nx $0;', "include other.inc is not supported"),
        ("cz $1, $2;", "qubits q13 and q14 have no coupler"),
        ("c[1] = measure $0;", "classical bit c is indexed by other than one number"),
        ("h q;", "qubit q is not declared"),
        ("rz(k) $0;", "gate rz has a parameter that is not a number"),
        (
            f"for int i in [0:{MAX_OPERATIONS}] {{ x $0; }}",
            f"more than {MAX_OPERATIONS} operations",
        ),
        ("while (true) { }", "rfqontrol refuses the circuit"),
        ("cz $0, $0;", "qubits q12 and q12 have no coupler"),
        ("cx $1, $1;", "qubits q13 and q13 have no coupler"),
        ("rz(1 / 0) $0;", "gate rz has a parameter that cannot be computed: division"),
        ("float a = 1 / 0;", "an expression cannot be computed: division by zero"),
        ("d = measure $0;", "classical bit d is not declared"),
        ("qubit[2] q;\nc = measure q;", "a measurement of 2 qubits into 1 classical"),
        ("delay[5] $0;", "a duration of other than a number and a unit"),
    ],
    ids=[
        "if-on-a-measurement",
        "unknown-gate",
        "self-defined",
        "input",
        "no-result",
        "result-kept-in-a-local-bit",
        "bit-assigned",
        "bit-copied",
        "include",
        "uncoupled",
        "bit-beyond-its-register",
        "undeclared",
        "parameter-not-a-number",
        "too-many-operations",
        "endless-loop",
        "one-qubit-twice",
        "one-qubit-twice-by-a-cnot",
        "gate-parameter-not-computable",
        "expression-not-computable",
        "undeclared-bit",
        "registers-of-other-sizes",
        "duration-without-a-unit",
    ],
)
def test_what_the_device_does_not_take_is_refused(backend_config, statements, message):
    with pytest.raises(UnsupportedCircuitError, match=message):
        _read(backend_config, statements, num_clbits=1)


@pytest.mark.parametrize(
    "statements, num_rotations",
    [
        ("for int i in [0:2] { x $0; }", 3),
        ("int n = 0;\nwhile (n < 2) { x $0; n += 1; }", 2),
        ("const int n = 1;\nif (n == 1) { x $0; } else { x $0; x $0; }", 1),
        ("switch (2) { case 1 { x $0; x $0; } default { x $0; } }", 1),
        ("def twice(qubit q) { x q; x q; }\ntwice($0);", 2),
        ("inv @ x $0;", 1),
        ("pow(3) @ x $0;", None),
        ('include "qelib1.inc";\nx $0;', 1),
        ("let a = $0;\nx a;", 1),
    ],
    ids=[
        "for",
        "while",
        "if",
        "switch",
        "subroutine",
        "inverse",
        "power",
        "qelib1",
        "alias",
    ],
)
def test_control_flow_modifiers_and_subroutines_are_taken(
    backend_config, statements, num_rotations
):
    got = _read(backend_config, f"{statements}\nc[0] = measure $0;", num_clbits=1)

    assert got.readout.measurements == (Measurement(12, 0),)
    assert got.needs[-1] == GateNeed("read", (12,))


def test_a_loop_of_measurements_is_acquired_pass_by_pass(backend_config):
    got = _read(
        backend_config, "for int i in [0:1] { c[i] = measure $0; }", num_clbits=2
    )

    assert got.readout.measurements == (Measurement(12, 0), Measurement(12, 1))


def test_a_controlled_gate_needs_its_coupler(backend_config):
    got = _read(backend_config, "ctrl @ x $0, $1;", num_clbits=0)

    assert GateNeed("coupler", (12, 13)) in got.needs


@pytest.mark.parametrize(
    "statements, message",
    [
        ("rx $0;", "gate rx takes 1 parameter and 1 qubit, but got 0 parameters"),
        ("x(0.5) $0;", "gate x takes 0 parameters and 1 qubit, but got 1 parameter"),
        ("cx $0;", "gate cx takes 0 parameters and 2 qubits, but got 1 qubit"),
        (
            "cx(0.1) $0;",
            "gate cx takes 0 parameters and 2 qubits, but got 1 parameter and 1 qubit",
        ),
        (
            "U(0.1, 0.2) $0;",
            "gate U takes 3 parameters and 1 qubit, but got 2 parameters",
        ),
        ("cp $0, $1;", "gate cp takes 1 parameter and 2 qubits, but got 0 parameters"),
        (
            "gate g(a) q { rx(a) q; }\ng $0;",
            "gate g takes 1 parameter and 1 qubit, but got 0 parameters",
        ),
        (
            'defcalgrammar "openpulse";\ndefcal pulse(angle a) $0 { }\npulse $0;',
            "gate pulse takes 1 parameter and 1 qubit, but got 0 parameters",
        ),
    ],
    ids=[
        "native-parameter-missing",
        "native-extra-parameter",
        "native-qubit-missing",
        "native-both-wrong",
        "native-too-few-parameters",
        "standard-definition",
        "own-definition",
        "defcal",
    ],
)
def test_a_gate_of_the_wrong_arity_is_refused_saying_what_it_takes(
    backend_config, statements, message
):
    with pytest.raises(UnsupportedCircuitError) as error:
        _read(backend_config, f"{statements}\nc[0] = measure $0;", num_clbits=1)

    assert f"{error.value}" == message


def test_circuit_whose_clbits_differ_from_its_qasm_is_refused(backend_config):
    qasm = get_qasm("c[0] = measure $0;", 1)
    circuit = QasmCircuit(name="test", qasm=qasm, num_clbits=2)

    with pytest.raises(UnsupportedCircuitError, match="declares 2 classical bits"):
        read_circuit(circuit, backend_config)


def test_circuit_without_num_clbits_has_those_its_qasm_declares(backend_config):
    circuit = QasmCircuit(name="test", qasm=get_qasm("c[0] = measure $0;", 3))

    got = read_circuit(circuit, backend_config)

    assert got.readout.num_clbits == 3


@pytest.mark.parametrize(
    "qasm, message, line, column",
    [
        (
            "OPENQASM 3.0;\nqubit[2] q;\nh q[0]\ncx q[0], q[1];",
            "line 4, column 0: expected ';' after a gate, found 'cx'",
            4,
            0,
        ),
        (
            'OPENQASM 3.0;\ndefcalgrammar "openpulse";\ncal { play( }\n',
            "line 3, column 12: expected an expression, found the end of the calibration",
            3,
            12,
        ),
    ],
    ids=["qasm", "openpulse"],
)
def test_invalid_qasm_is_refused_naming_where_its_error_is(
    backend_config, qasm, message, line, column
):
    circuit = QasmCircuit(name="broken", qasm=qasm, num_clbits=0)

    with pytest.raises(UnsupportedCircuitError) as error:
        read_circuit(circuit, backend_config)

    assert f"{error.value}" == f"circuit broken is not valid OpenQASM 3: {message}"
    assert (error.value.line, error.value.column) == (line, column)


@pytest.mark.parametrize("waveform, expected", _WAVEFORMS, ids=lambda w: str(w)[:10])
def test_waveform_generators_are_sampled_at_the_middle_of_each_sample_time(
    backend_config, waveform, expected
):
    got = _read_pulses(backend_config, f"cal {{ play(q12_drive, {waveform}); }}")

    (play,) = got.pulses.operations
    assert (play.frame, play.num_samples) == ("q12_drive", 40)
    assert play.peak == pytest.approx(np.max(np.abs(expected)))
    assert play.energy == pytest.approx(np.sum(np.abs(expected) ** 2) * _DT)


def test_waveforms_may_be_declared_or_be_arrays_of_samples(backend_config):
    got = _read_pulses(
        backend_config,
        "cal {\n"
        "    waveform pulse = constant(0.1, 3dt);\n"
        "    play(q12_drive, pulse);\n"
        "    waveform samples = {0.1, 0.2im, -0.3};\n"
        "    play(q12_q13_coupler, samples);\n"
        "}",
    )

    first, second = got.pulses.operations
    assert (first.frame, first.num_samples, first.peak) == ("q12_drive", 3, 0.1)
    assert (second.frame, second.num_samples) == ("q12_q13_coupler", 3)
    assert (second.peak, second.energy) == pytest.approx((0.3, 0.14 * _DT))


def test_frame_instructions_are_the_uses_of_their_frames(backend_config):
    got = _read_pulses(
        backend_config,
        "cal {\n"
        "    shift_phase(q12_drive, pi/2);\n"
        "    shift_frequency(q12_readout, -1e6);\n"
        "    delay[100ns] q12_drive, q12_readout;\n"
        "    barrier q12_drive, q12_readout;\n"
        "}",
    )

    assert FrameUse("q12_drive") in got.pulses.operations
    settings = [op for op in got.pulses.operations if isinstance(op, FrequencySetting)]
    assert settings[-1].frame == "q12_readout"
    assert settings[-1].frequency == pytest.approx(settings[0].frequency - 1e6)
    assert got.pulses.duration == pytest.approx(100e-9)


@pytest.mark.parametrize(
    "statements, duration",
    [
        # each block its longest frame, one after the other
        (
            "cal { play(q12_drive, constant(0.1, 3dt)); delay[5dt] q12_drive; "
            "play(q12_readout, constant(0.1, 7dt)); }\n"
            "cal { c[0] = capture_v1(q12_readout, 1.001us); }",
            8e-9 + 1.001e-6,
        ),
        # a barrier lines its frames up
        (
            "cal { play(q12_drive, constant(0.1, 3dt)); "
            "barrier q12_drive, q12_readout; "
            "play(q12_readout, constant(0.1, 7dt)); }",
            10e-9,
        ),
        # and one of none, every frame of the block, as it is played
        (
            "cal { delay[5dt] q12_drive; barrier; "
            "c[0] = capture_v1(q13_readout, 5dt); }",
            10e-9,
        ),
        # a defcal is a block each time its gate is used
        (
            "defcal x $0 { play(q12_drive, constant(0.1, 4dt)); }\n"
            "for int i in [0:2] { x $0; }",
            12e-9,
        ),
    ],
    ids=["blocks", "barrier", "barrier-of-all", "defcal"],
)
def test_the_pulse_blocks_of_a_shot_last_their_longest_frames(
    backend_config, statements, duration
):
    got = _read_pulses(backend_config, statements)

    assert got.pulses.duration == pytest.approx(duration, abs=1e-15)


def test_a_capture_is_acquired_into_its_bit_on_the_next_channel(backend_config):
    """A capture goes to the classical bit it is assigned to, on the channel after the
    measurements before it, and is read out as a measurement of its frame's qubit"""
    got = _read_pulses(
        backend_config,
        "c[1] = measure $0;\n"
        "cal {\n"
        "    play(q13_readout, constant(0.2, 1us));\n"
        "    c[0] = capture_v1(q13_readout, 800ns);\n"
        "}",
        num_clbits=2,
    )

    capture = got.pulses.operations[-1]
    assert isinstance(capture, Capture) and capture.frame == "q13_readout"
    assert capture.duration == pytest.approx(800e-9)
    assert got.labels == ("m[0]", "p[0]")
    assert got.readout.measurements == (
        Measurement(qubit_id=12, clbit=1),
        Measurement(qubit_id=13, clbit=0),
    )


def test_a_defcal_replaces_the_gate_on_its_qubits_alone(backend_config):
    got = _read_pulses(
        backend_config,
        "defcal x $0 { play(q12_drive, constant(0.3, 4dt)); }\nx $0;\nx $1;",
    )

    (play,) = got.pulses.operations
    assert play == Play("q12_drive", 4, 0.3, pytest.approx(4 * 0.3**2 * _DT))
    assert got.needs == (GateNeed("drive", (13,)),)


def test_a_defcal_takes_its_parameters_by_name(backend_config):
    got = _read_pulses(
        backend_config,
        "defcal rx(angle[20] theta) $0 { play(q12_drive, constant(theta / pi, 4dt)); }"
        "\nrx(pi/2) $0;",
    )

    assert got.pulses.operations[0].peak == pytest.approx(0.5)


def test_a_defcal_of_a_number_matches_that_parameter_alone(backend_config):
    got = _read_pulses(
        backend_config,
        "defcal rz(pi/2) $0 { shift_phase(q12_drive, -pi/2); }\n"
        "rz(pi/2) $0;\n"
        "rz(0.3) $0;",
    )

    assert got.pulses.operations == (FrameUse("q12_drive"),)
    assert got.needs == (GateNeed("drive", (12,)),)


@pytest.mark.parametrize(
    "statements, message",
    [
        ("cal { play(q12_flux, constant(0.1, 4dt)); }", "q12_flux is not a frame"),
        (
            "cal { frame f = newframe(q12_drive, 5e9, 0); }",
            "frames other than the device's are not supported",
        ),
        ("cal { play(q12_drive, constant(1.5, 4dt)); }", "magnitude beyond 1"),
        ("cal { play(q12_drive, triangle(0.1, 4dt)); }", "waveform triangle is not"),
        (
            "cal { play(q12_drive, gaussian(0.1, 4dt)); }",
            "waveform gaussian takes 3 arguments",
        ),
        (
            "cal { play(q12_drive, constant(0.1, 0dt)); }",
            "a waveform of no samples is not supported",
        ),
        ("cal { extern foo(duration) -> waveform; }", "extern foo is not supported"),
        ("cal { capture_v1(q12_readout, 1us); }", "keeps no result is not supported"),
        ("cal { c[0] = capture_v1(q12_drive, 1us); }", "takes a readout frame"),
        (
            "cal { c[0] = capture_v2(q12_readout, 1us); }",
            "only a capture, as capture_v1",
        ),
        (
            "cal { c[0] = capture_v3(q12_readout, 1us); }",
            "only a capture, as capture_v1",
        ),
        ("qubit q;\ndefcal x q { }", "of other than physical qubits"),
        ("cal { d = capture_v1(q12_readout, 1us); }", "assigned to one declared"),
        ("cal { shift_phase(q12_drive); }", "shift_phase takes a frame and one"),
        ("cal { c[0] = capture_v1(q12_readout); }", "takes a readout frame"),
        ("cal { foo(q12_drive, 1); }", "foo in a pulse-level block is not"),
        (
            "defcal measure $0 -> bit { }",
            "a defcal with a result, as of measure, is not supported",
        ),
        ("defcal reset $0 { }\nreset $0;", "a defcal of reset is not supported"),
    ],
    ids=[
        "unknown-frame",
        "newframe",
        "magnitude",
        "unknown-waveform",
        "waveform-arguments",
        "no-samples",
        "unknown-extern",
        "capture-without-bit",
        "capture-of-drive",
        "thresholded-capture",
        "trace",
        "defcal-of-declared-qubit",
        "capture-into-an-undeclared-bit",
        "instruction-arguments",
        "capture-arguments",
        "unknown-instruction",
        "defcal-with-result",
        "defcal-of-reset",
    ],
)
def test_what_has_no_pulse_operations_is_refused(backend_config, statements, message):
    with pytest.raises(UnsupportedCircuitError, match=message):
        _read_pulses(backend_config, statements, num_clbits=1)


@pytest.mark.parametrize(
    "statement",
    ["delay[100ns] q14_drive;", "barrier q14_drive;", "barrier q14_drive, q12_drive;"],
    ids=["delay", "barrier", "barrier-with-a-calibrated-frame"],
)
def test_a_frame_that_is_not_calibrated_is_used_though_it_plays_nothing(
    backend_config, statement
):
    """The device's limits are what refuse it, so it has to be among the pulses"""
    uncalibrated = backend_config.model_copy(update={"calibration_config": None})

    got = _read_pulses(uncalibrated, f"cal {{ {statement} }}")

    assert FrameUse("q14_drive") in got.pulses.operations
    assert "q14_drive" in got.frames


_NOT_A_DURATION = "a duration of other than a number and a unit is not supported"
_NOT_INDEXED = "is indexed by other than one number of its own"
_NOT_ONE_BIT = "a capture is assigned to one declared classical bit"
_NOT_CAPTURE = "only a capture, as capture_v1, may be assigned in a pulse-level block"


# what the backend said before rfqontrol read its circuits, word for word
@pytest.mark.parametrize(
    "statements, message",
    [
        ("ccx $0, $0, $1;", "qubits q12 and q12 have no coupler"),
        ("gate g a, b { cz a, b; }\ng $0, $0;", "qubits q12 and q12 have no coupler"),
        ("rz(sin(1, 2)) $0;", "gate rz has a parameter that is not a number"),
        ("rz(1.0 + true) $0;", "gate rz has a parameter that is not a number"),
        (
            "cal { play(q12_drive, w); }",
            "waveform Identifier is not supported",
        ),
        (
            "cal { play(q12_drive, 0.5); }",
            "waveform FloatLiteral is not supported",
        ),
        (
            "cal { play(q12_drive, -1); }",
            "waveform UnaryExpression is not supported",
        ),
        ("qubit q;\nx q[3];", f"qubit q {_NOT_INDEXED}"),
        ("bit d;\nd[1] = measure $0;", f"classical bit d {_NOT_INDEXED}"),
        ("d = measure $0;", "classical bit d is not declared"),
        ("qubit[k] q;", "Identifier is not a number"),
        (
            "let a = $0;\nlet b = a ++ $1;\nlet e = b ++ $2;\ncz b, e;",
            "a gate on registers of different sizes is not supported",
        ),
        (
            "cal { capture_v0(q12_readout, 1us); }",
            "capture_v0 in a pulse-level block is not supported",
        ),
        ("cal { c[0] = play(q12_drive, constant(0.1, 4dt)); }", _NOT_CAPTURE),
        ("cal { c[0] = shift_phase(q12_drive, 1.0); }", _NOT_CAPTURE),
        ("cal { delay[k] q12_drive; }", _NOT_A_DURATION),
        ("cal { play(q12_drive, constant(0.1, k)); }", _NOT_A_DURATION),
        ("cal { c[0] = capture_v1(q12_readout, k); }", _NOT_A_DURATION),
        ("cal { play(q12_drive, constant(k, 4dt)); }", "Identifier is not a number"),
        ("cal { shift_phase(q12_drive, k); }", "Identifier is not a number"),
        ("cal { d = capture_v1(q12_readout, 1us); }", _NOT_ONE_BIT),
        ("cal { c = capture_v1(q12_readout, 1us); }", _NOT_ONE_BIT),
        ("cal { c[5] = capture_v1(q12_readout, 1us); }", _NOT_ONE_BIT),
        ("bit d;\ncal { d[1] = capture_v1(q12_readout, 1us); }", _NOT_ONE_BIT),
    ],
)
def test_a_refusal_says_what_it_did_before(backend_config, statements, message):
    with pytest.raises(UnsupportedCircuitError) as error:
        _read(
            backend_config,
            f'defcalgrammar "openpulse";\n{statements}',
            num_clbits=2,
        )

    assert f"{error.value}" == message


@pytest.mark.parametrize(
    "statements",
    [
        "qubit q;\nx q[0];\nc[0] = measure q[0];",
        "qubit q;\nx q[-1];\nc[0] = measure q[-1];",
        "bit d;\nx $0;\nd[0] = measure $0;",
        "bit d;\nx $0;\nd[-1] = measure $0;",
        "bit d;\nx $0;\ncal { d[0] = capture_v1(q12_readout, 1us); }",
    ],
    ids=["qubit", "qubit-from-the-end", "bit", "bit-from-the-end", "captured"],
)
def test_what_is_in_no_register_is_indexed_as_a_register_of_one(
    backend_config, statements
):
    # a circuit of its own bit d declares no register c
    num_clbits = 0 if "bit d;" in statements else 1
    got = _read(
        backend_config,
        f'defcalgrammar "openpulse";\n{statements}',
        num_clbits=num_clbits,
    )

    assert got.readout.measurements == (Measurement(qubit_id=12, clbit=0),)


@pytest.mark.parametrize(
    "statement",
    ["set_frequency(q12_drive, -1.0);", "shift_frequency(q12_drive, -60e9);"],
    ids=["set", "shift"],
)
def test_a_frequency_below_0_is_left_for_the_limits_to_refuse(
    backend_config, statement
):
    got = _read_pulses(backend_config, f"cal {{ {statement} }}")

    (setting,) = got.pulses.operations
    assert setting.frame == "q12_drive" and setting.frequency < 0
    assert got.refusal == (
        "rfqontrol refuses the circuit: the frequency of a frame is 0 Hz or more"
    )


def test_a_calibration_grammar_other_than_openpulse_is_refused(backend_config):
    circuit = QasmCircuit(
        name="test",
        qasm='OPENQASM 3.0;\ndefcalgrammar "other";\nqubit q;',
        num_clbits=0,
    )

    with pytest.raises(UnsupportedCircuitError, match="calibration grammar other"):
        read_circuit(circuit, backend_config)


def _read(backend_config, statements: str, num_clbits: int) -> ReadCircuit:
    """Reads a circuit named test of the statements"""
    qasm = get_qasm(statements, num_clbits)
    circuit = QasmCircuit(name="test", qasm=qasm, num_clbits=num_clbits or None)
    return read_circuit(circuit, backend_config)


def _read_pulses(backend_config, statements: str, num_clbits: int = 1) -> ReadCircuit:
    """Reads the statements, after a defcalgrammar of openpulse"""
    return _read(
        backend_config, f'defcalgrammar "openpulse";\n{statements}', num_clbits
    )
