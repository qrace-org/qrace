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

"""Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster
and counts what each bit measured.

    python examples/run_two_qubits.py 127.0.0.1:5025 /dev/ttys004 2 \
        ../../crates/interface/rust/examples/data/two_qubits.qasm \
        ../../crates/interface/rust/examples/data/two_qubits_device_config.json \
        ../../crates/interface/rust/examples/data/two_qubits_hardware_config.json 1.5e-3 -0.5e-3

The arguments are the address of the cluster, the serial port of the rack, the address of its S4g
module, the three files, and a current in amperes for each DAC of the module from 0 up: the bias
of the flux line of each qubit.
"""

import sys
from pathlib import Path

from qrace import control
from qrace.control import DeviceConfig, ControlError
from qrace.control.qblox import (
    AcquisitionProtocol,
    AcquisitionResult,
    Cluster,
    ClusterInstructions,
    HardwareConfig,
)
from qrace.control.spirack import Ramp, SpiModuleType, SpiRack

CLUSTER_TIMEOUT = 10.0
SHOTS = 1024
S4G_DAC_COUNT = 4
# A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
RAMP_RATE = 10e-3
RAMP_MAX_STEP = 0.1e-3
USAGE = (
    "usage: run_two_qubits.py <cluster address> <rack port> <S4g address> <program file> "
    "<device configuration file> <hardware configuration file> <current>..."
)


def main(arguments: list[str]) -> int:
    try:
        run(arguments)
    except (ControlError, ValueError, OSError) as error:
        print(error, file=sys.stderr)
        return 1
    return 0


def run(arguments: list[str]) -> None:
    """Compiles the program, sets the flux biases, runs it and prints the bit counts."""
    if not 7 <= len(arguments) <= 6 + S4G_DAC_COUNT:
        raise ValueError(USAGE)
    address, port, module_text, program_path, device_path, hardware_path = arguments[:6]
    try:
        module = int(module_text)
        currents = [float(current) for current in arguments[6:]]
    except ValueError:
        raise ValueError(USAGE) from None

    # Compile first: a program that cannot run changes no bias.
    name, instructions = compile_for_cluster(program_path, device_path, hardware_path)

    # Reach the cluster next: one that is not there changes no bias either.
    with Cluster.connect(address, CLUSTER_TIMEOUT) as cluster:
        set_biases(port, module, currents)

        print(f"{SHOTS} shots on {name}")
        results = run_on_cluster(cluster, instructions)
        print_bit_counts(results)


def compile_for_cluster(
    program_path: str, device_path: str, hardware_path: str
) -> tuple[str, ClusterInstructions]:
    """The name and the instructions of the one cluster the program uses."""
    compiled = control.compile(
        Path(program_path).read_text(),
        DeviceConfig.from_file(device_path),
        HardwareConfig.from_file(hardware_path),
        repetitions=SHOTS,
    )
    if len(compiled.clusters) != 1:
        raise ValueError("this example runs a program that uses exactly one cluster")
    ((name, instructions),) = compiled.clusters.items()
    return name, instructions


def run_on_cluster(
    cluster: Cluster, instructions: ClusterInstructions
) -> dict[str, AcquisitionResult]:
    """Runs the instructions, and returns what each label measured."""
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions, CLUSTER_TIMEOUT)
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


def set_biases(port: str, module: int, currents: list[float]) -> None:
    """Ramps each DAC of an S4g to its current and prints what it reads back.

    If one cannot be set, those before it are ramped back to what they were.
    """
    with SpiRack.connect(port) as rack:
        rack.add_spi_module(module, SpiModuleType.S4G)
        previous = []
        for dac, current in enumerate(currents):
            rack.set_ramp(module, dac, Ramp(rate=RAMP_RATE, max_step=RAMP_MAX_STEP))
            previous.append(rack.get_current(module, dac))
            try:
                rack.set_current(module, dac, current)
            except control.ControlError:
                restore_biases(rack, module, previous)
                raise
        for dac in range(len(currents)):
            print(f"flux bias {dac}: {rack.get_current(module, dac)} A")


def restore_biases(rack: SpiRack, module: int, biases: list[float]) -> None:
    """Ramps each DAC from 0 up back to its bias."""
    for dac, bias in enumerate(biases):
        rack.set_current(module, dac, bias)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
