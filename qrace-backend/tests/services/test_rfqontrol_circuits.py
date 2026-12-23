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
"""Tests of the programs rfqontrol compiles of gate-level and pulse-level circuits, without
a cluster or a twin"""

import math
from typing import Any, Dict, List, NamedTuple, Optional

import pytest
import toml

pytest.importorskip("rfqontrol")

import rfqontrol  # noqa: E402
from rfqontrol import DeviceConfig, SchedulingStrategy  # noqa: E402

from libs.device_parameters import BackendConfig  # noqa: E402
from libs.quantum_executor.base import gates  # noqa: E402
from libs.quantum_executor.base.circuits import QasmCircuit  # noqa: E402
from libs.quantum_executor.base.qasm import to_native_circuit  # noqa: E402
from libs.quantum_executor.rfqontrol.defcals import (  # noqa: E402
    get_pulse_calibration,
)
from libs.quantum_executor.rfqontrol.device import (  # noqa: E402
    RELAXATION_DURATION,
    get_ahead_qubits,
    get_device,
    get_element_name,
    get_frame_frequencies,
)
from libs.quantum_executor.rfqontrol.executor import (  # noqa: E402
    _get_hardware_config,
)
from libs.quantum_executor.rfqontrol.program import Program, get_program  # noqa: E402
from tests.utils.circuits import get_gate_level_seed, get_qasm  # noqa: E402
from tests.utils.env import (  # noqa: E402
    TEST_BACKEND_SETTINGS_FILE,
    TEST_HARDWARE_CONFIG_FILE,
)
from utils.exc import UnsupportedCircuitError  # noqa: E402

_DRIVE = gates.Frame(kind="drive", qubit_ids=(12,))
_READOUT = gates.Frame(kind="readout", qubit_ids=(12,))
_COUPLER = gates.Frame(kind="coupler", qubit_ids=(12, 13))
_NS = 1e-9


class _Played(NamedTuple):
    """An operation of a compiled shot, its times in ns from the end of the relaxation"""

    name: str
    port: Optional[str]
    clock: Optional[str]
    time: int
    duration: int


@pytest.fixture
def backend_config(tmp_path) -> BackendConfig:
    """The test backend config, with the seed the gate-level jobs run on, whose coupler of
    q12 and q13 is calibrated"""
    return _get_backend_config(tmp_path, get_gate_level_seed())


@pytest.mark.parametrize("control, target", [(0, 1), (1, 0)])
def test_cz_runs_on_the_coupler_of_its_qubits_in_either_order(
    backend_config, control, target
):
    played = _get_played(backend_config, [gates.CZ(control=control, target=target)])

    assert [op.port for op in played if op.port] == ["q12_q13:fl"]


def test_cz_of_uncoupled_qubits_is_refused(backend_config):
    with pytest.raises(UnsupportedCircuitError, match="q13 and q14 have no coupler"):
        _get_program(backend_config, [gates.CZ(control=1, target=2)])


@pytest.mark.parametrize(
    "roles, expected",
    [(None, ("control", "target")), (("q13", "q12"), ("target", "control"))],
    ids=["by-name", "given"],
)
def test_a_czs_phase_corrections_go_to_its_qubits_by_role(tmp_path, roles, expected):
    """Each correction is its control's or its target's, as the calibration names them,
    or else as the coupler's name orders its qubits"""
    seed = get_gate_level_seed()
    coupler = seed["calibration_config"]["coupler"][0]
    if roles is not None:
        coupler["control_qubit"], coupler["target_qubit"] = roles
    config = _get_backend_config(tmp_path, seed)

    got = get_device(config).get_coupler(12, 13)

    corrections = {
        "control": coupler["control_rz_lambda"],
        "target": coupler["target_rz_lambda"],
    }
    assert (got.parent_phase, got.child_phase) == pytest.approx(
        tuple(corrections[role] for role in expected)
    )


def test_a_couplers_cz_plays_at_its_calibrated_frequency(backend_config):
    seed = get_gate_level_seed()
    frequency = seed["calibration_config"]["coupler"][0]["frequency"]

    coupler = get_device(backend_config).get_coupler(12, 13)

    assert coupler.frequency == pytest.approx(frequency)
    frames = get_frame_frequencies(backend_config)
    assert frames["q12_q13_coupler"] == pytest.approx(frequency)


@pytest.mark.parametrize("qubit_id, expected", [(6, "q06"), (12, "q12")])
def test_transmons_are_named_as_the_hardware_config_names_ports(qubit_id, expected):
    assert get_element_name(qubit_id) == expected


def test_measurements_are_kept_in_the_order_of_their_channels(backend_config):
    program = _get_program(
        backend_config,
        [
            gates.Measure(qubit=2, clbit=0, channel=1),
            gates.Measure(qubit=0, clbit=1, channel=0),
        ],
    )

    assert program.labels == ("m[1]", "m[0]")


def test_a_pulse_block_follows_what_precedes_it_and_runs_its_frames_side_by_side(
    backend_config,
):
    block = gates.PulseBlock(
        operations=(
            gates.Play(frame=_DRIVE, samples=(0.1,) * 12),
            gates.Play(frame=_READOUT, samples=(0.2,) * 20),
            gates.Play(frame=_COUPLER, samples=(0.1,) * 4),
        )
    )

    rotation, *block_pulses = _get_played(
        backend_config, [gates.Rxy(0, math.pi, 0.0), block]
    )

    end = rotation.time + rotation.duration
    assert sorted((op.port, op.time) for op in block_pulses) == [
        ("q12:mw", end),
        ("q12:res", end),
        ("q12_q13:fl", end),
    ]


def test_operations_of_a_frame_follow_each_other_on_the_time_grid(backend_config):
    """A frame's next operation starts on the 4 ns grid after its last ends, and a phase
    update takes a grid interval, as a sequencer takes one update at a time"""
    block = gates.PulseBlock(
        operations=(
            gates.Play(frame=_DRIVE, samples=(0.1,) * 10),
            gates.ShiftPhase(frame=_DRIVE, phase=0.5),
            gates.Play(frame=_READOUT, samples=(0.2,) * 20),
            gates.Capture(frame=_READOUT, duration=16 * _NS, clbit=0, channel=0),
        )
    )

    played = _get_played(backend_config, [block], shifts=True)

    start = min(op.time for op in played)
    got = {(op.name, op.port or op.clock): op.time - start for op in played}
    assert got[("ShiftClockPhase", "q12.01")] == 12
    assert got[("IQIntegration", "q12:res")] == 20


def test_a_pulse_block_holds_only_the_transmons_of_its_frames(backend_config):
    """A gate on q12 waits for the block's q12 frames to be done; one on q13, which the
    block does not play on, runs beside it"""
    block = gates.PulseBlock(
        operations=(
            gates.Play(frame=_DRIVE, samples=(0.1,) * 8),
            gates.Play(frame=_READOUT, samples=(0.2,) * 20),
            gates.Capture(frame=_READOUT, duration=16 * _NS, clbit=0, channel=0),
        )
    )

    played = _get_played(
        backend_config,
        [block, gates.Rxy(0, math.pi, 0.0), gates.Rxy(1, math.pi, 0.0)],
    )

    start = min(op.time for op in played)
    *_, after = [op for op in played if op.port == "q12:mw"]
    (beside,) = [op for op in played if op.port == "q13:mw"]
    assert after.time - start == 36
    assert beside.time == after.time


def test_a_frame_whose_frequency_changes_starts_each_shot_at_its_own(backend_config):
    """Each shot runs the program anew, so a frame's frequency a block changes is set to
    its calibrated one as the shot starts"""
    block = gates.PulseBlock(
        operations=(gates.ShiftFrequency(frame=_DRIVE, frequency=-1e6),)
    )

    program = _get_program(backend_config, [block])

    reset = program.text.index("set_frequency(q12_01, ")
    assert reset < program.text.index("delay[500")
    assert reset < program.text.index("shift_frequency(q12_01, -1000000")


def test_a_frame_the_device_has_not_is_refused(backend_config):
    frame = gates.Frame(kind="drive", qubit_ids=(15,))
    block = gates.PulseBlock(operations=(gates.Play(frame=frame, samples=(0.1,)),))

    with pytest.raises(UnsupportedCircuitError, match="frame q15_drive is not one of"):
        _get_program(backend_config, [block])


def test_the_published_frames_are_those_a_job_plays_on(backend_config):
    frames, _ = get_pulse_calibration(backend_config)

    by_name = {frame.name: frame for frame in frames}
    assert set(by_name) == set(get_frame_frequencies(backend_config))
    q13_drive = by_name["q13_drive"]
    assert (q13_drive.kind, q13_drive.qubits, q13_drive.frequency) == (
        "drive",
        [1],
        5.2e9,
    )
    assert by_name["q12_q13_coupler"].qubits == [0, 1]
    # its coupler is not calibrated, so its frame has no frequency to play at
    assert "q12_q14_coupler" not in by_name


def test_a_phase_shift_moves_a_carrier_ahead_whose_lo_sits_below_it_or_as_configured(
    backend_config,
):
    """The gate-level seed's q14 is driven at 4.7 GHz, above the dummy clusters' LO of
    4.644 GHz; q12 and q13 below theirs"""
    hardware_config = _get_hardware_config(TEST_HARDWARE_CONFIG_FILE)
    device_config = backend_config.device_config.model_copy(
        update={"phase_directions": {"q12": "ahead", "q14": "behind"}}
    )
    configured = backend_config.model_copy(update={"device_config": device_config})
    device = get_device(backend_config)

    assert get_ahead_qubits(device, backend_config, hardware_config) == {14}
    assert get_ahead_qubits(device, backend_config, None) == set()
    for config in (hardware_config, None):
        assert get_ahead_qubits(device, configured, config) == {12}


def test_a_virtual_z_is_a_negative_shift_where_a_shift_moves_the_carrier_ahead(
    backend_config,
):
    program = _get_program(
        backend_config, [gates.Rz(0, 0.3), gates.Rz(1, 0.3)], ahead={12}
    )

    assert "shift_phase(q12_01, -1 * theta);" in program.text
    assert "shift_phase(q13_01, 1 * theta);" in program.text


def test_a_cal_blocks_shifts_are_negated_where_they_move_the_carrier_ahead(
    backend_config,
):
    block = gates.PulseBlock(
        operations=(
            gates.ShiftPhase(frame=_DRIVE, phase=0.5),
            gates.SetPhase(frame=_DRIVE, phase=0.25),
            gates.ShiftPhase(frame=_READOUT, phase=0.5),
        )
    )

    program = _get_program(backend_config, [block], ahead={12})

    assert "shift_phase(q12_01, -0.5);" in program.text
    assert "set_phase(q12_01, -0.25);" in program.text
    assert "shift_phase(q12_ro, 0.5);" in program.text


def test_a_published_defcal_replaces_its_gate(backend_config):
    _, defcals = get_pulse_calibration(backend_config)
    programs = "\n".join(defcal.program for defcal in defcals)

    circuit = _translate(f'defcalgrammar "openpulse";\n{programs}\nx $1;\ncz $0, $1;')

    assert all(isinstance(gate, gates.PulseBlock) for gate in circuit.gates)


def _get_backend_config(tmp_path, seed: Dict[str, Any]) -> BackendConfig:
    """Gets the test backend config with the seed"""
    seed_file = tmp_path / "seed.toml"
    seed_file.write_text(toml.dumps(seed))
    return BackendConfig.from_toml(TEST_BACKEND_SETTINGS_FILE, seed_file=str(seed_file))


def _translate(body: str) -> gates.NativeCircuit:
    """Gets the native circuit of the body, as the backend parses it"""
    qasm = get_qasm(body, num_clbits=2)
    return to_native_circuit(QasmCircuit(name="t", qasm=qasm, num_clbits=2), dt=_NS)


def _get_program(
    backend_config: BackendConfig,
    native_gates: List[gates.Gate],
    ahead: Optional[set] = None,
) -> Program:
    """Gets the program of a circuit of the gates on the three qubits of the test device"""
    circuit = gates.NativeCircuit(
        name="test", num_qubits=3, num_clbits=2, gates=tuple(native_gates)
    )
    return get_program(
        circuit,
        get_device(backend_config),
        backend_config.device_config.qubit_numbers,
        ahead or set(),
        get_frame_frequencies(backend_config),
        _NS,
    )


def _get_played(
    backend_config: BackendConfig,
    native_gates: List[gates.Gate],
    shifts: bool = False,
) -> List[_Played]:
    """Gets what rfqontrol plays of the gates, but its idles, and its phase shifts unless
    asked for"""
    program = _get_program(backend_config, native_gates)
    schedule = rfqontrol.convert_to_schedule(program.text, time_step=_NS)
    timed = rfqontrol.compile_to_device(
        schedule, DeviceConfig(scheduling_strategy=SchedulingStrategy.ALAP)
    )
    left_out = {"IdlePulse"} if shifts else {"IdlePulse", "ShiftClockPhase"}
    return [
        _Played(
            name=values["name"],
            port=values.get("port"),
            clock=values.get("clock"),
            time=round((operation.time - RELAXATION_DURATION) * 1e9),
            duration=round(operation.duration * 1e9),
        )
        for operation in timed.operations
        for values in [operation.to_dict()]
        if values["name"] not in left_out
    ]
