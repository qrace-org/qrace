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

"""Compiles an OpenQASM 3 program for a cluster, runs it and counts what each bit measured.

    python examples/run_program.py 127.0.0.1:5025 \
        ../../crates/interface/rust/examples/data/program.qasm \
        ../../crates/interface/rust/examples/data/device_config.yaml \
        ../../crates/interface/rust/examples/data/hardware_config.json 1024

The last argument is how many times the program is run; 1024 if left out.
"""

import sys
from pathlib import Path

from qrace import control
from qrace.control import ControlError
from qrace.control import DeviceConfig
from qrace.control.qblox import (
    AcquisitionProtocol,
    AcquisitionResult,
    Cluster,
    ClusterInstructions,
    HardwareConfig,
)

TIMEOUT = 10.0
DEFAULT_SHOTS = 1024
MAX_SHOTS = 2**32 - 1
USAGE = (
    "usage: run_program.py <address> <program file> <device configuration file> "
    "<hardware configuration file> [shots]"
)


def main(arguments: list[str]) -> int:
    try:
        run(arguments)
    except (ControlError, ValueError, OverflowError, OSError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


def run(arguments: list[str]) -> None:
    """Runs the program on the cluster at the address given and prints each bit's counts."""
    address, program_path, device_path, hardware_path, shots = read_arguments(arguments)
    name, instructions = compile_for_cluster(program_path, device_path, hardware_path, shots)
    print(f"{shots} shots on {name}")
    results = run_on_cluster(address, instructions)
    print_bit_counts(results)


def read_arguments(arguments: list[str]) -> tuple[str, str, str, str, int]:
    """The address, the program, device and hardware files, and the shots."""
    if len(arguments) not in (4, 5) or not all(shots.isdecimal() for shots in arguments[4:]):
        raise ValueError(USAGE)
    address, program_path, device_path, hardware_path = arguments[:4]
    shots = int(arguments[4]) if len(arguments) == 5 else DEFAULT_SHOTS
    if shots > MAX_SHOTS:
        raise ValueError(USAGE)
    return address, program_path, device_path, hardware_path, shots


def compile_for_cluster(
    program_path: str, device_path: str, hardware_path: str, shots: int
) -> tuple[str, ClusterInstructions]:
    """The name and the instructions of the one cluster the program uses."""
    compiled = control.compile(
        Path(program_path).read_text(),
        DeviceConfig.from_file(device_path),
        HardwareConfig.from_file(hardware_path),
        repetitions=shots,
    )
    if len(compiled.clusters) != 1:
        raise ValueError("this example runs a program that uses exactly one cluster")
    ((name, instructions),) = compiled.clusters.items()
    return name, instructions


def run_on_cluster(address: str, instructions: ClusterInstructions) -> dict[str, AcquisitionResult]:
    """Runs the instructions, and returns what each label measured."""
    with Cluster.connect(address, TIMEOUT) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions, TIMEOUT)
        return cluster.get_results(instructions)


def print_bit_counts(results: dict[str, AcquisitionResult]) -> None:
    """Prints how often each bit was measured as 0 and as 1."""
    for label, result in results.items():
        if result.protocol != AcquisitionProtocol.THRESHOLDED_IQ_INTEGRATION:
            print(f"{label}: not a bit")
            continue
        # A bit is 0 or 1 in each shot; a shot nothing was acquired in is NaN.
        values = result.values
        zeros, ones = values.count(0.0), values.count(1.0)
        missing = len(values) - zeros - ones
        print(f"{label}: {zeros} zeros, {ones} ones, {missing} not measured")


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
