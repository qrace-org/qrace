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
#
# Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

"""The enums of the C ABI."""

import enum


class Entanglement(enum.Enum):
    """Which qubits a layer of an ansatz ties together, each pair with a `cx`."""

    # Each qubit with the next, the last pair first. It gives the same as
    # `QRACE_ENTANGLEMENT_FULL`, with fewer gates.
    REVERSE_LINEAR = 0
    # Each qubit with the next, the first pair first.
    LINEAR = 1
    # The last qubit with the first, and then as `QRACE_ENTANGLEMENT_LINEAR`.
    CIRCULAR = 2
    # Each qubit with every one after it.
    FULL = 3


class JobStatus(enum.Enum):
    """How far a job is."""

    # It waits for its turn.
    QUEUED = 0
    RUNNING = 1
    # It ran, and what it measured can be read.
    DONE = 2
    CANCELLED = 3
    FAILED = 4


class MeasLevel(enum.Enum):
    """How far a backend works out what it measures, as Qiskit names and numbers it."""

    # The signal itself, a complex number for each nanosecond of the readout.
    RAW = 0
    # The signal of a readout as one point in the IQ plane.
    KERNELED = 1
    # Whether each point is a 0 or a 1.
    CLASSIFIED = 2


class MeasReturnType(enum.Enum):
    """Whether a backend sends each shot or their mean."""

    # Each shot.
    SINGLE = 0
    # The mean of the shots.
    AVERAGE = 1


class RequestStatus(enum.Enum):
    """Where a request is."""

    # Nobody has decided on it yet.
    PENDING = 0
    GRANTED = 1
    DECLINED = 2
    # The one who asked took it back.
    WITHDRAWN = 3


class Status(enum.Enum):
    """What a call came to. Anything but `QRACE_OK` is a failure.

    The numbers are those of qrace-control's `QraceControlStatus`, which has more of them: qrace has no
    instrument to fail.
    """

    OK = 0
    # A server could not be reached, or the connection broke.
    CONNECTION_ERROR = 1
    # A server did not answer in time.
    TIMEOUT = 2
    # A server or a quantum computer reported a failure of its own, such as a job that failed.
    BACKEND_ERROR = 4
    # What is asked is not supported: a statement that is not simulated yet, or a circuit of
    # more qubits than fit in memory.
    UNSUPPORTED = 5
    # The caller passed a value that cannot be used.
    INVALID_INPUT = 6
    # A fault in qrace itself.
    INTERNAL_ERROR = 7


class Theme(enum.Enum):
    """The page a drawing is made for."""

    # Dark lines on white.
    LIGHT = 0
    # Light lines on near black.
    DARK = 1
