# This code is part of alqontrol.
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

"""A circuit gives the same counts simulated and on rfqontrol's twin of a chip."""

from pathlib import Path

import pytest
import rfqontrol
from rfqontrol import DeviceConfig
from rfqontrol.qblox import Cluster, HardwareConfig
from rfqontrol.twin import Chip, Twin, Wiring

import alqontrol
from alqontrol import QuantumCircuit, Target

SHOTS = 500
# The most shots that may differ: the gates and the readout are as good as a chip's.
MAX_DIFFERENCE = SHOTS // 10
FOLDER = Path(__file__).parents[3] / "examples" / "twin"


@pytest.mark.parametrize(
    "statements",
    [
        pytest.param("h q[0]; cx q[0], q[1]; c = measure q;", id="bell pair"),
        pytest.param("h q[0]; cx q[0], q[1]; h q; c = measure q;", id="bell pair on the x axis"),
        pytest.param(
            "h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;", id="search"
        ),
        pytest.param(
            "h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];", id="gate on a measured bit"
        ),
    ],
)
def test_a_circuit_is_counted_as_it_is_simulated(statements):
    circuit = QuantumCircuit.from_qasm(f'include "stdgates.inc"; qubit[2] q; bit[2] c; {statements}')

    simulated = alqontrol.simulate(circuit, shots=SHOTS, seed=1).get_counts()
    measured = run_on_twin(circuit)

    assert count_differing_shots(simulated, measured) <= MAX_DIFFERENCE


def run_on_twin(circuit):
    """Fits a circuit to the chip, runs it there, and counts what it measured."""
    target = Target.from_device_config((FOLDER / "device.json").read_text())
    fitted = alqontrol.transpile(circuit, target).circuit

    device = DeviceConfig.from_file(FOLDER / "device.json")
    hardware = HardwareConfig.from_file(FOLDER / "hardware.json")
    instructions = rfqontrol.compile(fitted.to_qasm(), device, hardware, SHOTS).clusters["cluster"]

    chip, wiring = Chip.from_file(FOLDER / "chip.toml"), Wiring.from_file(FOLDER / "wiring.toml")
    with Twin.start(chip, wiring, seed=7) as twin, Cluster.connect(twin.cluster_address) as cluster:
        cluster.prepare(instructions)
        cluster.start(instructions)
        cluster.wait_done(instructions)
        results = cluster.get_results(instructions)
    return alqontrol.get_counts_of_shots(fitted, {bit: result.values for bit, result in results.items()})


def count_differing_shots(counts, others):
    """Counts the shots of one run that would need another value for its counts to be the other's."""
    return sum(max(count - others.get(bits, 0), 0) for bits, count in counts.items())
