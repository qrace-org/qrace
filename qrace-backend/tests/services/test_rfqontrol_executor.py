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
"""Tests of the rfqontrol executor, on rfqontrol's twin of the test chip"""

import json
from typing import Any, Dict

import pytest
import toml

pytest.importorskip("rfqontrol")

from libs.quantum_executor.base import gates  # noqa: E402
from libs.quantum_executor.base.circuits import QasmCircuit  # noqa: E402
from libs.quantum_executor.base.quantum_job.dtos import NativeQobjConfig  # noqa: E402
from libs.quantum_executor.rfqontrol.executor import (  # noqa: E402
    RfqontrolExecutor,
    _get_hardware_config,
)
from libs.quantum_executor.rfqontrol.program import get_program  # noqa: E402
from libs.quantum_executor.rfqontrol.twin import get_chip, get_wiring  # noqa: E402
from tests.utils.chips import (  # noqa: E402
    BELL_STATE,
    BELL_STATE_SHARES,
    get_chip_config,
    get_chip_executor,
    get_outcome_shares,
)
from tests.utils.circuits import get_qasm  # noqa: E402
from tests.utils.env import TEST_QUANTIFY_CONFIG_FILE  # noqa: E402
from tests.utils.fixtures import get_fixture_path  # noqa: E402
from utils.exc import UnsupportedCircuitError  # noqa: E402

_SHOTS = 200


@pytest.fixture(scope="module")
def executor(tmp_path_factory):
    """The rfqontrol executor of the simulated chip device, calibrated by the 2-qubit
    seed; its twin builds the CZ's unitaries once, for every test of the module"""
    directory = tmp_path_factory.mktemp("rfqontrol")
    seed_file = directory / "seed.toml"
    seed_file.write_text(toml.dumps(toml.load(get_fixture_path("sim_2q.seed.toml"))))
    executor = get_chip_executor(
        directory, seed_file, calibrator="none", executor_type="rfqontrol"
    )
    yield executor
    executor.close()


@pytest.mark.parametrize(
    "body, expected",
    [
        ("", {"00": 1.0}),
        ("x $0;", {"10": 1.0}),
        ("x $1;", {"01": 1.0}),
        ("h $0;\nz $0;\nh $0;\nx $1;", {"11": 1.0}),
        (BELL_STATE, BELL_STATE_SHARES),
    ],
)
def test_the_chip_ends_in_the_states_the_quantify_executor_leaves_it_in(
    executor, mocker, body, expected
):
    """The quantify executor's pulses, from the same calibration, on rfqontrol's twin"""
    shares = get_outcome_shares(executor, body, mocker)

    for outcome, share in shares.items():
        assert share == pytest.approx(expected.get(outcome, 0.0), abs=0.1)


# a set_phase sets the frame's phase, undoing the rz and the CZ's phase correction; the
# seed's CZ leaves some 10% of shots in 11 on either twin, so its share is known less well
_SET_PHASES = [
    ("sx $0;\nrz(pi) $0;\ncal { set_phase(q12_drive, 0); }\nsx $0;", {"10": 1.0}, 0.15),
    ("sx $0;\ncal { set_phase(q12_drive, pi); }\nsx $0;", {"00": 1.0}, 0.15),
    (
        "x $1;\nh $0;\ncz $0, $1;\ncal { set_phase(q12_drive, 0); }\nh $0;",
        {"01": 1.0},
        0.2,
    ),
]


@pytest.mark.parametrize("body, expected, tolerance", _SET_PHASES)
def test_a_set_phase_sets_the_frame_to_it_as_openpulse_says(
    executor, mocker, body, expected, tolerance
):
    shares = get_outcome_shares(executor, body, mocker)

    for outcome, share in shares.items():
        assert share == pytest.approx(expected.get(outcome, 0.0), abs=tolerance)


@pytest.mark.parametrize("body, expected, tolerance", _SET_PHASES)
def test_a_set_phase_sets_the_frame_to_it_on_the_quantify_executor_too(
    tmp_path, mocker, body, expected, tolerance
):
    seed_file = tmp_path / "seed.toml"
    seed_file.write_text(toml.dumps(toml.load(get_fixture_path("sim_2q.seed.toml"))))
    quantify = get_chip_executor(tmp_path, seed_file, calibrator="none")

    try:
        shares = get_outcome_shares(quantify, body, mocker)
    finally:
        quantify.close()

    for outcome, share in shares.items():
        assert share == pytest.approx(expected.get(outcome, 0.0), abs=tolerance)


@pytest.mark.parametrize(
    "meas_return, expected_dims, expected_shape",
    [
        ("single", ("repetition", "acq_index_0"), (_SHOTS, 1)),
        ("avg", ("acq_index_0",), (1,)),
    ],
)
def test_the_acquisitions_are_shaped_as_the_quantify_executor_shapes_them(
    executor, mocker, meas_return, expected_dims, expected_shape
):
    native_config = NativeQobjConfig.from_measurement_settings(
        meas_level=1, meas_return=meas_return, shots=_SHOTS, n_qubits=2
    )
    qasm = get_qasm("x $0;\nc[0] = measure $0;\nc[1] = measure $1;", num_clbits=2)
    circuit = QasmCircuit(name="x", qasm=qasm, num_clbits=2)

    (experiment,) = executor.to_circuit_experiments([circuit], native_config)
    dataset = executor.run_native(
        experiment, native_config=native_config, logger=mocker.MagicMock()
    )

    assert sorted(dataset.data_vars) == [0, 1]
    assert dataset[0].dims == expected_dims
    assert dataset[0].shape == expected_shape
    assert dataset[0].dtype == complex
    # each shot lasts the shot of its program, about the half millisecond it idles
    assert experiment.duration == pytest.approx(_SHOTS * 503e-6, rel=0.01)


def test_the_measurements_of_a_run_of_them_start_together(executor):
    """As the quantify executor's schedule, as late as possible, starts them"""
    program = _get_program(executor, "h $0;\nh $1;\ncz $0, $1;\nh $1;")

    body = program.text[program.text.index("qubit[2] q;") :]
    statements = [line for line in body.splitlines() if line]
    first = statements.index("m[0] = measure q[0];")
    assert statements[first - 1] == "barrier q[0], q[1];"
    assert statements[first + 1] == "m[1] = measure q[1];"
    assert program.labels == ("m[0]", "m[1]")


def test_a_circuit_on_a_qubit_the_device_lacks_is_refused(executor):
    native_config = NativeQobjConfig.from_measurement_settings(
        meas_level=1, meas_return="single", shots=_SHOTS, n_qubits=3
    )
    qasm = get_qasm("x $2;\nc[0] = measure $2;", num_clbits=1)
    circuit = QasmCircuit(name="x", qasm=qasm, num_clbits=1)

    with pytest.raises(UnsupportedCircuitError):
        executor.to_circuit_experiments([circuit], native_config)


def test_the_twin_is_wired_as_the_hardware_config_connects_the_cluster():
    """As the quantify executor wires tergite-twin's: drives, the coupler's flux line
    through the CZ mixer, and the feedline its readout module plays and reads"""
    wiring = get_wiring(
        get_chip_config(),
        _get_hardware_config(TEST_QUANTIFY_CONFIG_FILE),
        "clusterA",
    ).to_dict()

    def port(slot: int, index: int) -> Dict[str, Any]:
        return {"component": "clusterA", "slot": slot, "index": index, "gain": 0.0}

    assert wiring["drives"] == {"q12": port(7, 0), "q13": port(8, 0)}
    assert wiring["fluxes"] == {
        "q12_q13": {"port": port(11, 1), "mixer_frequency": 4.4e9}
    }
    (feedline,) = wiring["feedlines"]
    assert list(feedline["transmons"]) == ["q12", "q13"]
    assert feedline["source"] == port(17, 0)
    assert feedline["sink"] == port(17, 0)


def test_the_hardware_configs_graph_is_read_as_the_pairs_rfqontrol_takes():
    """qblox-scheduler writes the graph as networkx's node-link data"""
    config = json.loads(open(TEST_QUANTIFY_CONFIG_FILE).read())
    links = config["connectivity"]["graph"]["links"]

    graph = _get_hardware_config(TEST_QUANTIFY_CONFIG_FILE)["connectivity"]["graph"]

    assert graph == [[link["source"], link["target"]] for link in links]


def test_a_readout_module_with_no_input_wired_reads_through_its_first(executor):
    """As qblox-scheduler takes it, for a hardware config that wires only the output"""
    native_config = NativeQobjConfig.from_measurement_settings(
        meas_level=1, meas_return="single", shots=_SHOTS, n_qubits=2
    )
    qasm = get_qasm("c[0] = measure $0;", num_clbits=1)
    circuit = QasmCircuit(name="m", qasm=qasm, num_clbits=1)

    (experiment,) = executor.to_circuit_experiments([circuit], native_config)

    instructions = experiment.schedule.instructions["clusterA"].to_dict()
    (sequencer,) = instructions["modules"][17]["sequencers"].values()
    assert sequencer["settings"]["connected_input_indices"] == [0, 1]


def test_the_twins_chip_is_the_backend_configs_with_its_flux_rounding():
    """Built from the parsed chip config, its flux per amplitude at the chip, past the CZ
    mixer, and its flux phases rounded as the chip config says"""
    chip_config = get_chip_config()

    chip = get_chip(chip_config)

    assert sorted(chip.transmons) == sorted(chip_config.qubits)
    assert chip.flux_phase_bins == chip_config.flux_phase_bins == 64
    for name, coupler in chip.couplers.items():
        assert coupler.flux_per_amplitude == pytest.approx(
            2 * chip_config.couplers[name].flux_per_amplitude
        )
    exact = chip_config.model_copy(update={"flux_phase_bins": 0})
    assert get_chip(exact).flux_phase_bins is None
    with pytest.raises(ValueError, match="flux_phase_bins"):
        chip_config.model_validate({**chip_config.model_dump(), "flux_phase_bins": 2})


def test_an_rfqontrol_executor_is_initialized_for_its_type(mocker):
    from services.scheduler.utils import _init_executor

    executor_class = mocker.patch(
        "libs.quantum_executor.rfqontrol.executor.RfqontrolExecutor"
    )
    options = mocker.MagicMock(executor_type="rfqontrol")

    assert _init_executor(options) is executor_class.return_value


def test_an_unknown_executor_type_is_refused(mocker):
    from services.scheduler.utils import _init_executor

    with pytest.raises(ValueError, match="unknown executor type 'qiskit'"):
        _init_executor(mocker.MagicMock(executor_type="qiskit"))


def _get_program(executor: RfqontrolExecutor, body: str):
    """Gets the program of a circuit that measures both qubits after the body"""
    from libs.quantum_executor.base.qasm import to_native_circuit

    qasm = get_qasm(body + "\nc[0] = measure $0;\nc[1] = measure $1;", num_clbits=2)
    circuit = to_native_circuit(QasmCircuit(name="t", qasm=qasm, num_clbits=2), dt=1e-9)
    assert any(isinstance(gate, gates.CZ) for gate in circuit.gates)
    return get_program(
        circuit,
        executor._device,
        executor.backend_config.device_config.qubit_numbers,
        executor._ahead,
        executor._frame_frequencies,
        1e-9,
    )


@pytest.mark.parametrize("phase_direction", [None, "ahead"])
@pytest.mark.parametrize(
    "statement", ["x $0;", "sx $1;", "rz(0.3) $0;", "cz $0, $1;", "cz $1, $0;"]
)
def test_a_published_defcal_plays_what_its_gate_plays(
    tmp_path, statement, phase_direction
):
    """The same pulses at the same times, also where a shift moves the carrier ahead,
    whose gates' and cal blocks' shifts are negated, though not the CZ's corrections"""
    from libs.quantum_executor.rfqontrol.defcals import get_pulse_calibration

    seed_file = tmp_path / "seed.toml"
    seed_file.write_text(toml.dumps(toml.load(get_fixture_path("sim_2q.seed.toml"))))
    device = get_chip_executor(
        tmp_path,
        seed_file,
        phase_direction=phase_direction,
        calibrator="none",
        executor_type="rfqontrol",
    )
    try:
        _, defcals = get_pulse_calibration(
            device.backend_config, device.hardware_config
        )
        programs = "\n".join(defcal.program for defcal in defcals)

        by_gate = _get_timed_operations(device, statement)
        by_defcal = _get_timed_operations(
            device, f'defcalgrammar "openpulse";\n{programs}\n{statement}'
        )
    finally:
        device.close()

    assert by_defcal == by_gate


def test_a_device_publishes_its_frames_and_its_gates_defcals(executor):
    """Where its backend config sets pulse limits, as it then takes pulse-level jobs"""
    from libs.device_parameters import DeviceCalibration
    from libs.quantum_executor.rfqontrol.defcals import add_pulse_calibration

    calibration = DeviceCalibration.from_config(executor.backend_config)
    assert executor.add_pulse_calibration(calibration) == calibration
    limits = toml.load(get_fixture_path("backend_config.toml"))["pulse_limits"]
    backend_config = executor.backend_config.model_validate(
        {**executor.backend_config.model_dump(), "pulse_limits": limits}
    )

    calibration = add_pulse_calibration(
        calibration, backend_config, executor.hardware_config
    )

    assert [frame.name for frame in calibration.frames] == [
        "q12_drive",
        "q12_q13_coupler",
        "q12_readout",
        "q13_drive",
        "q13_readout",
    ]
    assert sorted((d.gate, tuple(d.qubits)) for d in calibration.defcals) == [
        ("cz", (0, 1)),
        ("cz", (1, 0)),
        ("rz", (0,)),
        ("rz", (1,)),
        ("sx", (0,)),
        ("sx", (1,)),
        ("x", (0,)),
        ("x", (1,)),
    ]


def _get_timed_operations(executor: RfqontrolExecutor, body: str):
    """Gets the operations rfqontrol times of a circuit that measures both qubits after
    the body, but the idles, each with its time, port, clock, phase shift and samples"""
    import rfqontrol

    from libs.quantum_executor.base.qasm import to_native_circuit

    qasm = get_qasm(body + "\nc[0] = measure $0;\nc[1] = measure $1;", num_clbits=2)
    circuit = to_native_circuit(QasmCircuit(name="t", qasm=qasm, num_clbits=2), dt=1e-9)
    program = get_program(
        circuit,
        executor._device,
        executor.backend_config.device_config.qubit_numbers,
        executor._ahead,
        executor._frame_frequencies,
        1e-9,
    )
    schedule = rfqontrol.convert_to_schedule(program.text, time_step=1e-9)
    timed = rfqontrol.compile_to_device(schedule, executor._device_config)
    operations = [operation.to_dict() for operation in timed.operations]
    return [
        (
            operation["name"],
            operation["time"],
            operation.get("port"),
            operation.get("clock"),
            operation.get("phase_shift"),
            str(operation.get("samples")),
        )
        for operation in operations
        if operation["name"] != "IdlePulse"
    ]


def test_each_shot_starts_after_the_qubits_relax(executor):
    """The first operation of a shot waits RELAXATION_DURATION, so that a shot does not
    start in the state the last one left"""
    from libs.quantum_executor.rfqontrol.device import RELAXATION_DURATION

    (pulse, _) = _get_played(executor, "c[0] = measure $0;", relaxed=False)

    assert pulse[2] == pytest.approx(RELAXATION_DURATION * 1e9)


def test_a_barrier_lines_its_qubits_up_on_rfqontrol(executor):
    first, second, third = _get_played(executor, "x $0;\nbarrier $0, $1;\nx $1;\nx $1;")

    assert [time for _, _, time, _ in (first, second, third)] == [0, 28, 56]


def test_measurements_of_one_qubit_follow_each_other_on_rfqontrol(executor):
    played = _get_played(executor, "c[0] = measure $0;\nc[1] = measure $0;")

    first_end, _ = [
        time + duration for name, _, time, duration in played if name == "IQIntegration"
    ]
    _, second_start = [time for name, _, time, _ in played if name == "SquarePulse"]
    assert second_start == first_end


def test_two_measurements_into_one_bit_keep_their_order(executor):
    """A measurement holds its bit, as on the quantify executor"""
    played = _get_played(executor, "c[0] = measure $0;\nc[0] = measure $1;")

    (q12_end,) = [
        time + duration
        for name, port, time, duration in played
        if name == "IQIntegration" and port == "q12:res"
    ]
    (q13_start,) = [
        time
        for name, port, time, _ in played
        if name == "SquarePulse" and port == "q13:res"
    ]
    assert q13_start == q12_end


@pytest.mark.parametrize(
    "body, expected",
    [
        ("delay[1ns] $0;\nx $0;", 0),
        ("delay[7ns] $0;\nx $0;", 8),
        ("delay[1us] $0;\ndelay[1us] $0;\nx $0;", 2000),
        ("reset $0;\nx $0;", 300_000),
        ("rz(0.5) $0;\nx $0;", 4),
    ],
)
def test_waits_are_on_the_4ns_grid_and_follow_each_other(executor, body, expected):
    """A delay is rounded to 4 ns, a reset waits 300 us, and an rz plays nothing but
    takes one 4 ns interval"""
    (pulse,) = _get_played(executor, body)

    assert pulse[:3] == ("NumericalPulse", "q12:mw", expected)


def test_a_reset_of_one_qubit_leaves_no_other_idle_on_rfqontrol(executor):
    """Each gate runs as late as the next on its qubits lets it, so q12's rotation waits
    out q13's reset instead of holding its state through it"""
    rotation, first_measure, second_measure = [
        (name, port, time)
        for name, port, time, _ in _get_played(
            executor, "x $0;\nreset $1;\nc[0] = measure $0;\nc[1] = measure $1;"
        )
        if name != "IQIntegration"
    ]

    assert first_measure[2] == second_measure[2] == 300_000
    assert rotation == ("NumericalPulse", "q12:mw", 300_000 - 28)


def test_each_qubits_last_gate_ends_with_the_circuit_on_rfqontrol(executor):
    ((name, port, time, duration),) = _get_played(executor, "x $0;\ndelay[1us] $1;")

    assert (name, port) == ("NumericalPulse", "q12:mw")
    assert time + duration == 1000


def test_a_gate_ends_where_the_next_on_its_qubits_starts_on_rfqontrol(executor):
    """A CZ, its waits and phase corrections included, runs between the gates around it"""
    played = _get_played(executor, "x $0;\ncz $0, $1;\nx $1;")

    before, after = [entry for entry in played if entry[1] in ("q12:mw", "q13:mw")]
    flux = [entry for entry in played if entry[1] not in ("q12:mw", "q13:mw")]
    assert before[2] + before[3] <= min(time for _, _, time, _ in flux)
    assert max(time + duration for _, _, time, duration in flux) <= after[2]
    assert after[2] + after[3] == max(
        time + duration for _, _, time, duration in played
    )


def _get_played(executor: RfqontrolExecutor, body: str, relaxed: bool = True):
    """Gets what rfqontrol plays of a circuit on two bits, but its idles and phase
    shifts: each operation's name, port, and its start and duration in ns, from the end
    of the shot's relaxation if relaxed"""
    import rfqontrol

    from libs.quantum_executor.base.qasm import to_native_circuit
    from libs.quantum_executor.rfqontrol.device import RELAXATION_DURATION

    qasm = get_qasm(body, num_clbits=2)
    circuit = to_native_circuit(QasmCircuit(name="t", qasm=qasm, num_clbits=2), dt=1e-9)
    program = get_program(
        circuit,
        executor._device,
        executor.backend_config.device_config.qubit_numbers,
        executor._ahead,
        executor._frame_frequencies,
        1e-9,
    )
    schedule = rfqontrol.convert_to_schedule(program.text, time_step=1e-9)
    timed = rfqontrol.compile_to_device(schedule, executor._device_config)
    start = RELAXATION_DURATION if relaxed else 0.0
    return [
        (
            operation.to_dict()["name"],
            operation.to_dict().get("port"),
            round((operation.time - start) * 1e9),
            round(operation.duration * 1e9),
        )
        for operation in timed.operations
        if operation.to_dict()["name"] not in ("IdlePulse", "ShiftClockPhase")
    ]


def test_the_twins_couplers_start_at_their_calibrated_parking_currents(tmp_path):
    """The twin's rack starts at 0 A, where a real one keeps the currents of the
    recalibration before; q12_q13 is on module 1, DAC 1, of the SPI config"""
    from rfqontrol.spirack import SpiModuleType, SpiRack

    seed = toml.load(get_fixture_path("sim_2q.seed.toml"))
    seed["calibration_config"]["coupler"][0]["cz_pulse_dc_bias"] = -2e-4
    seed_file = tmp_path / "seed.toml"
    seed_file.write_text(toml.dumps(seed))
    executor = get_chip_executor(
        tmp_path, seed_file, calibrator="none", executor_type="rfqontrol"
    )

    try:
        address = executor._twin.rack_addresses["spi_rack"]
        with SpiRack.connect(address) as rack:
            rack.add_spi_module(1, SpiModuleType.S4G)
            current = rack.get_current(1, 1)
    finally:
        executor.close()

    assert current == pytest.approx(-2e-4, abs=1e-6)
