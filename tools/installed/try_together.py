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

"""Tries the libraries of an installed `qrace[all]` in one program, and prints what is installed.

python try_together.py
"""

from importlib import metadata

import qrace.control
import qrace.tuner
import qrace.twin
from qrace import QuantumCircuit, simulate

PACKAGES = ["qrace", "qrace-control", "qrace-tuner"]


def main() -> None:
    """Checks that the packages are of one version, and simulates a Bell pair."""
    versions = {package: metadata.version(package) for package in PACKAGES}
    print(versions)
    assert len(set(versions.values())) == 1, "the packages are not of one version"
    print([module.__name__ for module in (qrace.control, qrace.twin, qrace.tuner)])

    circuit = QuantumCircuit(2).h(0).cx(0, 1).measure_all()
    counts = simulate(circuit, shots=1000).get_counts()
    print(f"a Bell pair: {counts}")
    assert counts.keys() == {"00", "11"}, "the two qubits do not agree"


if __name__ == "__main__":
    main()
