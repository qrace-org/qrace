# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

"""Runs schedules of qblox-scheduler on the emulator and on the twin, from the Python stack.

qblox-scheduler compiles each schedule for the cluster of qrace-twin's tests, and its
`InstrumentCoordinator` runs it through the driver of `qblox-instruments`. After
`cargo build --release`:

    uv run --no-project --python 3.12 --with qblox-scheduler==1.1.1 \
        --with qblox-instruments==1.4.2 tests/reference/qblox_scheduler_run.py

The emulator has a cable from its readout module back to itself; the twin has a chip behind it.
The ports 25002 and 25004 of the local machine have to be free. `QRACE_INSTRUMENTS_EMULATOR` and
`QRACE_TWIN` name other binaries than those of `target/release`.
"""

import inspect
import json
import os
import subprocess
from collections.abc import Iterator
from contextlib import contextmanager
from pathlib import Path

import numpy as np
from qblox_instruments import Cluster
from qblox_scheduler import QuantumDevice
from qblox_scheduler.backends.graph_compilation import SerialCompiler
from qblox_scheduler.instrument_coordinator import InstrumentCoordinator
from qblox_scheduler.instrument_coordinator.components.qblox import ClusterComponent
from qblox_scheduler.operations import (
    ConditionalOperation,
    IdlePulse,
    IQIntegration,
    SquarePulse,
    ThresholdedIQIntegration,
    Trace,
)
from qblox_scheduler.operations.control_flow_library import LoopOperation, LoopStrategy
from qblox_scheduler.operations.expressions import DType
from qblox_scheduler.operations.loop_domains import linspace
from qblox_scheduler.resources import ClockResource
from qblox_scheduler.schedules.schedule import TimeableSchedule
from qcodes.instrument import Instrument

REPOSITORY = Path(__file__).resolve().parents[2]
DATA = REPOSITORY / "crates/twin/twin/tests/data"
TIMEOUT = 120
DRIVE = {"port": "q0:mw", "clock": "q0.01"}
READOUT = {"port": "q0:res", "clock": "q0.ro"}
# The frequencies of the chip's transmon and of its resonator read at |0>.
CLOCKS = {"q0.01": 4.8e9, "q0.ro": 6.4995e9}
READOUT_AMPLITUDE = 0.05
# The amplitude of a drive of 40 ns that takes the chip's transmon from |0> to |1>.
PI_AMPLITUDE = 0.5
# What the integration reads of a transmon in |0> and in |1> is this far apart, at least.
DISTINCT = 0.02
SAME = 0.003


def get_schedule(name: str, repetitions: int) -> TimeableSchedule:
    schedule = TimeableSchedule(name, repetitions=repetitions)
    for clock, frequency in CLOCKS.items():
        schedule.add_resource(ClockResource(clock, frequency))
    return schedule


def reset(schedule: TimeableSchedule) -> None:
    schedule.add(IdlePulse(300e-6))


def drive(schedule: TimeableSchedule, amplitude) -> None:
    schedule.add(SquarePulse(amplitude=amplitude, duration=40e-9, **DRIVE))


def measure(schedule: TimeableSchedule, protocol=IQIntegration, **arguments) -> None:
    pulse = schedule.add(SquarePulse(amplitude=READOUT_AMPLITUDE, duration=1.2e-6, **READOUT))
    acquisition = protocol(duration=1e-6, **READOUT, **arguments)
    schedule.add(acquisition, ref_op=pulse, ref_pt="start", rel_time=100e-9)


def get_amplitudes() -> TimeableSchedule:
    """A loop of the instrument over three amplitudes of the drive: 0, half and all of pi."""
    schedule = get_schedule("amplitudes", 100)
    with schedule.loop(linspace(0, PI_AMPLITUDE, 3, DType.AMPLITUDE)) as amplitude:
        reset(schedule)
        drive(schedule, amplitude)
        measure(schedule, coords={"amplitude": amplitude}, acq_label="signal")
    return schedule


def get_shots() -> TimeableSchedule:
    """The shots of a loop that the instrument runs, one bin each."""
    schedule = get_schedule("shots", 1)
    body = get_schedule("shot", 1)
    reset(body)
    drive(body, PI_AMPLITUDE)
    measure(body, coords={"shot": 0}, acq_label="shots", average_segment_repetitions=False)
    schedule.add(LoopOperation(body, repetitions=5, strategy=LoopStrategy.REALTIME))
    return schedule


def get_trace() -> TimeableSchedule:
    """The trace of one readout, which has a schedule to itself: the scope of the module
    averages over every acquisition of its sequencer."""
    schedule = get_schedule("trace", 1)
    reset(schedule)
    measure(schedule, Trace, acq_label="trace")
    return schedule


def get_active_reset() -> TimeableSchedule:
    """Excites the transmon, and plays a pi pulse again if it is read as excited."""
    schedule = get_schedule("active reset", 50)
    reset(schedule)
    drive(schedule, PI_AMPLITUDE)
    measure(
        schedule,
        ThresholdedIQIntegration,
        acq_label="before",
        feedback_trigger_label="q0",
        # The twin reads |1> from |0> mostly in the imaginary part: turned to the real one,
        # the threshold is between them.
        acq_threshold=0.015,
        acq_rotation=270.0,
    )
    body = get_schedule("flip", 1)
    drive(body, PI_AMPLITUDE)
    schedule.add(ConditionalOperation(body, "q0"), rel_time=1e-6)
    schedule.add(IdlePulse(4e-6))
    measure(schedule, acq_label="after")
    return schedule


@contextmanager
def serve(variable: str, name: str, *arguments: str) -> Iterator[Cluster]:
    """A driver connected to an emulator or a twin, which runs as long."""
    binary = os.environ.get(variable) or REPOSITORY / "target/release" / name
    command = [str(binary), *arguments, "--port", "0", "--module-ports"]
    process = subprocess.Popen(command, stdout=subprocess.PIPE, text=True)
    try:
        host, port = process.stdout.readline().split()[-1].rsplit(":", 1)
        # Newer versions of the driver take `ports`, and warn about `port`.
        parameters = inspect.signature(Cluster.__init__).parameters
        where = {"ports" if "ports" in parameters else "port": int(port)}
        cluster = Cluster("cluster", host, **where)
        try:
            yield cluster
        finally:
            # With the cluster, the coordinator and its components, whose names are then free.
            Instrument.close_all()
    finally:
        process.kill()
        process.wait()


def run(coordinator: InstrumentCoordinator, schedule: TimeableSchedule) -> dict:
    """Compiles a schedule, runs it and gives its acquisitions by label."""
    device = QuantumDevice("device")
    device.hardware_config = {
        "config_type": "QbloxHardwareCompilationConfig",
        **json.loads((DATA / "hardware_config.json").read_text()),
    }
    compiled = SerialCompiler("compiler").compile(schedule, device.generate_compilation_config())
    coordinator.prepare(compiled)
    coordinator.start()
    coordinator.wait_done(TIMEOUT)
    acquisitions = coordinator.retrieve_acquisition()
    coordinator.stop()
    return {label: data.values for label, data in acquisitions.items()}


def run_all(cluster: Cluster) -> dict:
    """Runs every schedule, and requires that no port of the cluster has an error."""
    coordinator = InstrumentCoordinator("coordinator")
    coordinator.add_component(ClusterComponent(cluster))
    coordinator.timeout(TIMEOUT)
    results = {}
    for get in (get_amplitudes, get_shots, get_trace, get_active_reset):
        results |= run(coordinator, get())
        assert cluster.get_num_system_error() == 0
        for slot in cluster.get_connected_modules():
            cluster._run_in_loop(cluster.check_slot_error_queue_async(slot))
    for label, values in results.items():
        print(f"  {label}: {np.round(values.ravel()[:3], 4)}")
    return results


def check_emulator(results: dict) -> None:
    """A cable takes the readout pulse back, so every readout gives its amplitude."""
    for label in ("signal", "shots", "after"):
        assert np.allclose(np.abs(results[label]), READOUT_AMPLITUDE, atol=SAME), label
    assert results["trace"].shape == (1, 1000)
    assert np.allclose(np.abs(results["trace"]), READOUT_AMPLITUDE, atol=SAME)


def check_twin(results: dict) -> None:
    """The chip answers: the drive excites it, and the conditional pulse brings it back."""
    ground, half, excited = results["signal"]
    assert abs(excited - ground) > DISTINCT
    assert SAME < abs(half - ground) < abs(excited - ground)
    assert np.allclose(results["shots"], excited, atol=SAME)
    assert results["trace"].shape == (1, 1000)
    assert results["before"] > 0.9
    assert np.allclose(results["after"], ground, atol=SAME)


def main() -> None:
    cable = ("--cable", "4.0=4.0")
    modules = ("--module", "2=qcm-rf", "--module", "4=qrm-rf")
    emulator = ("QRACE_INSTRUMENTS_EMULATOR", "qrace-instruments-emulator", "qblox", *modules, *cable)
    chip = ("--chip", str(DATA / "chip.toml"), "--wiring", str(DATA / "wiring.toml"))
    twin = ("QRACE_TWIN", "qrace-twin", *chip)
    for title, server, check in (
        ("emulator", emulator, check_emulator),
        ("twin", twin, check_twin),
    ):
        print(title)
        with serve(*server) as cluster:
            check(run_all(cluster))
    print("ok")


if __name__ == "__main__":
    main()
