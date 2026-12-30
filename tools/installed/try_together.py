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

import cmath
import sys
import time
from importlib import metadata
from pathlib import Path
from tempfile import TemporaryDirectory

import qrace.cloud
import qrace.control
import qrace.tuner
import qrace.twin
from qrace import Backend, Job, JobData, Measurement, Provider, QraceError, QuantumCircuit, transpile

PACKAGES = ["qrace", "qrace-control", "qrace-tuner", "qrace-backend", "qrace-cloud"]

# How long the backend may take to start.
START_TIMEOUT = 60


def main(address: str, key_file: str) -> None:
    """Runs a Bell pair on the backend, and prints what is installed."""
    versions = {package: metadata.version(package) for package in PACKAGES}
    print(versions)
    assert len(set(versions.values())) == 1, "the packages are not of one version"
    print([module.__name__ for module in (qrace.control, qrace.twin, qrace.tuner, qrace.cloud)])

    backend = wait_for_backend(Provider.with_key(address, "me", key_file), "sim_2q")
    circuit = QuantumCircuit(2).h(0).cx(0, 1).measure_all()
    fitted = transpile(circuit, backend.target())
    job = backend.run(fitted.circuit, shots=1000)
    counts = job.result().get_counts()
    print(f"a Bell pair on sim_2q: {counts}")
    assert counts["00"] + counts["11"] > 800, "the two qubits do not agree"
    assert [len(points) for points in list_saved_points(job)] == [1000, 1000], "a shot of the job is not in its file"
    check_signals(backend, fitted.circuit)


def list_saved_points(job: Job) -> list[list[complex]]:
    """Saves the data of a job, and gives the points of each measurement from the file."""
    with TemporaryDirectory() as folder:
        path = Path(folder, "job.npz")
        job.save_data(path)
        return [measurement.points() for measurement in JobData.read(path).measurements]


def check_signals(backend: Backend, circuit: QuantumCircuit) -> None:
    """Checks that the signals of a circuit's readouts integrate to the points that the backend gives of them."""
    means = backend.run(circuit, shots=1000, meas_level=1, meas_return="avg").result().get_points()
    measurements = backend.run(circuit, shots=1000, meas_level=0).data().measurements
    for measurement in measurements:
        [mean] = means[measurement.clbit]
        point = integrate(measurement)
        print(
            f"bit {measurement.clbit}: the signal integrates to {point:.4f}, and the mean of the points is {mean:.4f}"
        )
        assert abs(point - mean) < 0.1 * abs(mean), "a signal is not that of its points"


def integrate(measurement: Measurement) -> complex:
    """Gives the point of a signal, as the documentation of qrace-sdk says."""
    signal = measurement.points()
    turns = [measurement.frequency * (measurement.start + place * 1e-9) for place in range(len(signal))]
    return sum(value * cmath.exp(-2j * cmath.pi * turn) for value, turn in zip(signal, turns, strict=True)) / len(
        signal
    )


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
