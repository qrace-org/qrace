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

"""Tries the libraries of an installed `qrace[all]` together, and sends a circuit to a backend.

python try_together.py <address of the backend> <private key of its client `me`>
"""

import sys
import time
from importlib import metadata

import qrace.control
import qrace.tuner
import qrace.twin
from qrace import Provider, QraceError, QuantumCircuit, transpile
from qrace.provider import Backend

PACKAGES = ["qrace", "qrace-control", "qrace-tuner", "qrace-backend"]

# How long the backend may take to start.
START_TIMEOUT = 60


def main(address: str, key_file: str) -> None:
    """Runs a Bell pair on the backend, and prints what is installed."""
    versions = {package: metadata.version(package) for package in PACKAGES}
    print(versions)
    assert len(set(versions.values())) == 1, "the packages are not of one version"
    print([module.__name__ for module in (qrace.control, qrace.twin, qrace.tuner)])

    backend = wait_for_backend(Provider.with_key(address, "me", key_file), "sim_2q")
    circuit = QuantumCircuit(2).h(0).cx(0, 1).measure_all()
    fitted = transpile(circuit, backend.target())
    counts = backend.run(fitted.circuit, shots=1000).result().get_counts()
    print(f"a Bell pair on sim_2q: {counts}")
    assert counts["00"] + counts["11"] > 800, "the two qubits do not agree"


def wait_for_backend(provider: Provider, name: str) -> Backend:
    """Gives a backend once it answers."""
    deadline = time.monotonic() + START_TIMEOUT
    while True:
        try:
            return provider.get_backend(name)
        except QraceError:
            if time.monotonic() > deadline:
                raise
            time.sleep(0.5)


if __name__ == "__main__":
    main(*sys.argv[1:])
