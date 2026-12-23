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

from rfqontrol import DeviceConfig, RfqontrolError, Schedule, compile_to_device
from rfqontrol.qblox import Cluster, HardwareConfig, TimedSchedule, compile

TIMEOUT = 10.0
USAGE = (
    "usage: run_schedule.py <address> <schedule file> <hardware configuration file> "
    "[device configuration file]"
)


def main(arguments: list[str]) -> int:
    try:
        run(arguments)
    except (RfqontrolError, ValueError, OSError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


def run(arguments: list[str]) -> None:
    if len(arguments) not in (3, 4):
        raise ValueError(USAGE)
    address, schedule_path, config_path, *device_path = arguments
    if device_path:
        timed = compile_to_device(Schedule.from_file(schedule_path), DeviceConfig.from_file(device_path[0]))
        for operation in timed.operations:
            fields = {key: value for key, value in operation.to_dict().items() if key != "time"}
            print(f"{operation.time * 1e9:>12.1f} ns  {fields}")
        print(f"{timed.duration * 1e9:>12.1f} ns  the end")

    if not device_path:
        timed = TimedSchedule.from_file(schedule_path)
    compiled = compile(timed, HardwareConfig.from_file(config_path))
    if len(compiled.clusters) != 1:
        raise ValueError("this example runs a schedule that uses exactly one cluster")
    ((name, instructions),) = compiled.clusters.items()
    for slot, module in instructions.to_dict()["modules"].items():
        for index, sequencer in module["sequencers"].items():
            settings = sequencer["settings"]
            lines = len(sequencer["sequence"]["program"].splitlines())
            print(
                f"{name}, slot {slot}, sequencer {index}: "
                f"{settings['port']} on {settings['clock']}, {lines} lines of Q1ASM"
            )

    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        # A value nothing was acquired for is NaN.
        for label, result in cluster.get_results(instructions).items():
            print(f"{label}: {result.values}")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
