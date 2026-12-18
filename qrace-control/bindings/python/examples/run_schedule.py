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

"""Compiles a timed schedule for a cluster, runs it and prints what each acquisition measured.

    python examples/run_schedule.py 127.0.0.1:5025 \
        ../../crates/rfqontrol/examples/data/schedule.json \
        ../../crates/rfqontrol/examples/data/hardware_config.json
"""

import sys
from pathlib import Path

from rfqontrol import RfqontrolError
from rfqontrol.qblox import Cluster, compile

TIMEOUT = 10.0
USAGE = "usage: run_schedule.py <address> <schedule file> <hardware configuration file>"


def main(arguments: list[str]) -> int:
    try:
        run(arguments)
    except (RfqontrolError, ValueError, OSError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


def run(arguments: list[str]) -> None:
    if len(arguments) != 3:
        raise ValueError(USAGE)
    address, schedule_path, config_path = arguments

    compiled = compile(Path(schedule_path).read_text(), Path(config_path).read_text())
    if len(compiled) != 1:
        raise ValueError("this example runs a schedule that uses exactly one cluster")
    ((name, instructions),) = compiled.items()
    for slot, module in instructions["modules"].items():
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
        print_acquisitions(cluster, instructions)


def print_acquisitions(cluster: Cluster, instructions: dict) -> None:
    """Prints the first bin of each acquisition. A bin nothing was acquired into is NaN."""
    for slot, module in instructions["modules"].items():
        for index, sequencer in module["sequencers"].items():
            if not sequencer["acq_hardware_mapping"]:
                continue
            acquired = cluster.get_acquisitions(slot, index)
            for mapping in sequencer["acq_hardware_mapping"]:
                bins = acquired[str(mapping["qblox_acq_index"])]["acquisition"]["bins"]
                integration = bins["integration"]
                bin_index = mapping["qblox_acq_bin"]
                print(
                    f"{mapping['acq_label']}: "
                    f"I = {integration['path0'][bin_index]}, Q = {integration['path1'][bin_index]}"
                )


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
