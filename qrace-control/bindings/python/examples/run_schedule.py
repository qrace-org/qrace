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

"""Compiles a schedule for a cluster, runs it and prints what each acquisition measured.

    python examples/run_schedule.py 127.0.0.1:5025 \
        ../../crates/interface/rust/examples/data/schedule.json \
        ../../crates/interface/rust/examples/data/hardware_config.json

The schedule is a timed schedule. With a device configuration as a last argument it is a
schedule of gates:

    python examples/run_schedule.py 127.0.0.1:5025 \
        ../../crates/interface/rust/examples/data/gates.json \
        ../../crates/interface/rust/examples/data/hardware_config.json \
        ../../crates/interface/rust/examples/data/device_config.yaml
"""

import sys

from qrace.control import DeviceConfig, ControlError, Schedule, compile_to_device
from qrace.control.qblox import (
    Cluster,
    ClusterInstructions,
    HardwareConfig,
    TimedSchedule,
    compile,
)

TIMEOUT = 10.0
USAGE = (
    "usage: run_schedule.py <address> <schedule file> <hardware configuration file> "
    "[device configuration file]"
)


def main(arguments: list[str]) -> int:
    try:
        run(arguments)
    except (ControlError, ValueError, OSError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


def run(arguments: list[str]) -> None:
    """Compiles the schedule given, runs it on the cluster and prints what was measured."""
    if len(arguments) not in (3, 4):
        raise ValueError(USAGE)
    address, schedule_path, config_path, *device_path = arguments
    if device_path:
        timed = compile_gates(schedule_path, device_path[0])
        print_operations(timed)
    else:
        timed = TimedSchedule.from_file(schedule_path)
    name, instructions = compile_for_cluster(timed, config_path)
    print_sequencers(name, instructions)
    run_on_cluster(address, instructions)


def compile_gates(schedule_path: str, device_path: str) -> TimedSchedule:
    """The timed schedule of a schedule of gates, for a device."""
    schedule = Schedule.from_file(schedule_path)
    device = DeviceConfig.from_file(device_path)
    return compile_to_device(schedule, device)


def print_operations(timed: TimedSchedule) -> None:
    """Prints each operation of a timed schedule with its time."""
    for operation in timed.operations:
        fields = {key: value for key, value in operation.to_dict().items() if key != "time"}
        print(f"{operation.time * 1e9:>12.1f} ns  {fields}")
    print(f"{timed.duration * 1e9:>12.1f} ns  the end")


def compile_for_cluster(timed: TimedSchedule, config_path: str) -> tuple[str, ClusterInstructions]:
    """The name and the instructions of the one cluster the schedule uses."""
    compiled = compile(timed, HardwareConfig.from_file(config_path))
    if len(compiled.clusters) != 1:
        raise ValueError("this example runs a schedule that uses exactly one cluster")
    ((name, instructions),) = compiled.clusters.items()
    return name, instructions


def print_sequencers(name: str, instructions: ClusterInstructions) -> None:
    """Prints where each sequencer plays, and how long its program is."""
    for slot, module in instructions.to_dict()["modules"].items():
        for index, sequencer in module["sequencers"].items():
            settings = sequencer["settings"]
            lines = len(sequencer["sequence"]["program"].splitlines())
            print(
                f"{name}, slot {slot}, sequencer {index}: "
                f"{settings['port']} on {settings['clock']}, {lines} lines of Q1ASM"
            )


def run_on_cluster(address: str, instructions: ClusterInstructions) -> None:
    """Runs the instructions and prints what each label measured."""
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        # A value nothing was acquired for is NaN.
        for label, result in cluster.get_results(instructions).items():
            print(f"{label}: {result.values}")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
