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

"""The structs of the C ABI."""

from __future__ import annotations

import ctypes
import dataclasses
from collections.abc import Sequence

from . import native, runtime
from .enums import Entanglement
from .enums import JobStatus
from .enums import MeasLevel
from .enums import MeasReturnType
from .enums import RequestStatus
from .enums import Status
from .enums import Theme


@dataclasses.dataclass
class BackendInfo:
    """What a server says of a quantum computer."""

    # Zero-terminated text the backend owns, valid until it is freed, as are the two below.
    name: str | None = None
    version: str | None = None
    # What its owners say of it, or empty text.
    description: str | None = None
    num_qubits: int = 0
    is_online: bool = False
    is_simulator: bool = False


def read_backend_info(item: native.QraceBackendInfo) -> BackendInfo:
    return BackendInfo(
        name=runtime.read_text(item.name),
        version=runtime.read_text(item.version),
        description=runtime.read_text(item.description),
        num_qubits=item.num_qubits,
        is_online=item.is_online,
        is_simulator=item.is_simulator,
    )


@dataclasses.dataclass
class Booking:
    """A time in which a quantum computer runs the jobs of one user."""

    # Zero-terminated text the bookings own, valid until they are freed, as is the one below.
    id: str | None = None
    # Whose it is, or empty text: only they and administrators are told.
    user_id: str | None = None
    # In seconds since 1970, in UTC, as is the one below.
    starts_at: float = 0.0
    ends_at: float = 0.0


def read_booking(item: native.QraceBooking) -> Booking:
    return Booking(
        id=runtime.read_text(item.id),
        user_id=runtime.read_text(item.user_id),
        starts_at=item.starts_at,
        ends_at=item.ends_at,
    )


@dataclasses.dataclass
class BookingRules:
    """What a quantum computer allows in a booking."""

    # In seconds, as is the one below.
    min_length: float = 0.0
    max_length: float = 0.0
    # The bookings of one user that may start on a day, in UTC.
    max_per_day: int = 0
    # How many seconds the user may run nothing before jobs of others are run meanwhile.
    max_idle_time: float = 0.0
    # How far ahead a booking may start, in days.
    max_days_ahead: int = 0


def read_booking_rules(item: native.QraceBookingRules) -> BookingRules:
    return BookingRules(
        min_length=item.min_length,
        max_length=item.max_length,
        max_per_day=item.max_per_day,
        max_idle_time=item.max_idle_time,
        max_days_ahead=item.max_days_ahead,
    )


@dataclasses.dataclass
class Complex:
    """A complex number: a real and an imaginary part."""

    re: float = 0.0
    im: float = 0.0


def pack_complex(item: Complex) -> native.QraceComplex:
    runtime.check_type(item, Complex)
    return native.QraceComplex(
        re=runtime.check_number(item.re, "re"),
        im=runtime.check_number(item.im, "im"),
    )


def read_complex(item: native.QraceComplex) -> Complex:
    return Complex(
        re=item.re,
        im=item.im,
    )


@dataclasses.dataclass
class Count:
    """One key and its count: a value of the bits and how many shots measured it, or the name of
    an operation and how many of it a circuit has.
    """

    # A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
    # a register last, and the registers apart by a space, the first register last.
    # Zero-terminated text the counts own, valid until the counts are freed.
    key: str | None = None
    count: int = 0


def read_count(item: native.QraceCount) -> Count:
    return Count(
        key=runtime.read_text(item.key),
        count=item.count,
    )


@dataclasses.dataclass
class Coupling:
    """Two qubits of a device that a gate can be on, whichever is the first."""

    qubit1: int = 0
    qubit2: int = 0


def pack_coupling(item: Coupling) -> native.QraceCoupling:
    runtime.check_type(item, Coupling)
    return native.QraceCoupling(
        qubit1=runtime.check_integer(item.qubit1, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubit1"),
        qubit2=runtime.check_integer(item.qubit2, 0, 0xFFFF_FFFF_FFFF_FFFF, "qubit2"),
    )


def read_coupling(item: native.QraceCoupling) -> Coupling:
    return Coupling(
        qubit1=item.qubit1,
        qubit2=item.qubit2,
    )


@dataclasses.dataclass
class JobDataInfo:
    """How a job was measured."""

    # Zero-terminated text the data own, valid until they are freed.
    job_id: str | None = None
    meas_level: MeasLevel = MeasLevel.RAW
    meas_return: MeasReturnType = MeasReturnType.SINGLE
    # How many times each circuit was run.
    shots: int = 0
    measurement_count: int = 0


def read_job_data_info(item: native.QraceJobDataInfo) -> JobDataInfo:
    return JobDataInfo(
        job_id=runtime.read_text(item.job_id),
        meas_level=MeasLevel(item.meas_level),
        meas_return=MeasReturnType(item.meas_return),
        shots=item.shots,
        measurement_count=item.measurement_count,
    )


@dataclasses.dataclass
class Measurement:
    """One measurement of a circuit."""

    # The place of the circuit in the job, from 0.
    circuit: int = 0
    # The number that the backend's owners know the qubit by, as 12 of `q12`.
    qubit: int = 0
    # The bit of the circuit that it was measured into.
    clbit: int = 0
    # At `QRACE_MEAS_RAW`, the frequency that the signal is still at, in Hz; 0 at the others.
    frequency: float = 0.0
    # At `QRACE_MEAS_RAW`, the seconds from where the phase of that frequency is zero to the
    # first point; 0 at the others.
    start: float = 0.0


def read_measurement(item: native.QraceMeasurement) -> Measurement:
    return Measurement(
        circuit=item.circuit,
        qubit=item.qubit,
        clbit=item.clbit,
        frequency=item.frequency,
        start=item.start,
    )


@dataclasses.dataclass
class PauliTerm:
    """One Pauli string of an observable, and the number it is multiplied by."""

    # Zero-terminated text the observable owns, valid until the observable is freed.
    label: str | None = None
    coefficient: float = 0.0


def read_pauli_term(item: native.QracePauliTerm) -> PauliTerm:
    return PauliTerm(
        label=runtime.read_text(item.label),
        coefficient=item.coefficient,
    )


@dataclasses.dataclass
class Project:
    """A group of users with time on the backends of a cloud."""

    # Zero-terminated text the projects own, valid until they are freed, as are the two below.
    id: str | None = None
    name: str | None = None
    # It may be empty text.
    description: str | None = None
    # Whether it is the one that a user has to themselves.
    is_personal: bool = False
    # Whether it may run jobs.
    is_active: bool = False
    # Whether its jobs may have pulses of their own.
    is_pulse_allowed: bool = False
    # The seconds left on the backends, which its last job may have made negative.
    qpu_seconds: float = 0.0


def read_project(item: native.QraceProject) -> Project:
    return Project(
        id=runtime.read_text(item.id),
        name=runtime.read_text(item.name),
        description=runtime.read_text(item.description),
        is_personal=item.is_personal,
        is_active=item.is_active,
        is_pulse_allowed=item.is_pulse_allowed,
        qpu_seconds=item.qpu_seconds,
    )


@dataclasses.dataclass
class Register:
    """Qubits or bits declared under one name."""

    # Zero-terminated text the circuit owns, valid until the circuit is freed.
    name: str | None = None
    size: int = 0
    # Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
    # `q[1]`. One declared without, as `qubit q;`, is `q`.
    is_indexed: bool = False


def read_register(item: native.QraceRegister) -> Register:
    return Register(
        name=runtime.read_text(item.name),
        size=item.size,
        is_indexed=item.is_indexed,
    )


@dataclasses.dataclass
class Request:
    """What a user asked a cloud for, and what became of it."""

    # Zero-terminated text the requests own, valid until they are freed, as is each below.
    id: str | None = None
    # What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
    kind: str | None = None
    # The name of the project it is about.
    project_name: str | None = None
    # The seconds that it asks for, or 0 if it is for something else.
    qpu_seconds: float = 0.0
    # Why, as its user said.
    reason: str | None = None
    status: RequestStatus = RequestStatus.PENDING
    # What the one who decided had to say, or empty text.
    answer: str | None = None
    # The seconds that it was granted, or 0.
    granted_qpu_seconds: float = 0.0
    # In seconds since 1970, in UTC.
    created_at: float = 0.0


def read_request(item: native.QraceRequest) -> Request:
    return Request(
        id=runtime.read_text(item.id),
        kind=runtime.read_text(item.kind),
        project_name=runtime.read_text(item.project_name),
        qpu_seconds=item.qpu_seconds,
        reason=runtime.read_text(item.reason),
        status=RequestStatus(item.status),
        answer=runtime.read_text(item.answer),
        granted_qpu_seconds=item.granted_qpu_seconds,
        created_at=item.created_at,
    )
