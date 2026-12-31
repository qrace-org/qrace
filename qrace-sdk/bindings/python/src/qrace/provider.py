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

"""Sends circuits to quantum computers, as jobs, and reads what they measured."""

from __future__ import annotations

import dataclasses
import datetime
import enum
import os
import time
from collections.abc import Iterable

from qrace._arguments import list_values
from qrace._held import Held
from qrace._layer import api, enums
from qrace._layer.runtime import check_number
from qrace.booking import Booking, BookingRules, read_booking_rules, read_bookings
from qrace.circuit import QuantumCircuit, read_counts
from qrace.project import Project, Request, read_projects, read_requests
from qrace.transpiler import Target

# How many seconds the library waits at a time. Python heeds an interrupt, as Ctrl-C is, only in between.
WAIT_SECONDS = 1.0


class MeasLevel(enum.IntEnum):
    """How far a backend works out what it measures, as Qiskit names and numbers it."""

    # The signal itself, a complex number for each nanosecond of the readout.
    RAW = 0
    # The signal of a readout as one point in the IQ plane.
    KERNELED = 1
    # Whether each point is a 0 or a 1.
    CLASSIFIED = 2


class MeasReturnType(str, enum.Enum):
    """Whether a backend sends each shot or the mean of the shots, as Qiskit names it."""

    SINGLE = "single"
    AVERAGE = "avg"


class Provider(Held[api.Provider]):
    """A server that knows some quantum computers."""

    def __init__(self, url: str, token: str) -> None:
        """Makes a provider of the cloud at an address: `Provider("https://cloud.example.com/api/v1", token)`.

        Nothing is sent yet.

        Args:
            url: where the cloud is, on the internet, on a network or on this computer.
            token: one that its page Tokens gave.
        """
        self._handle = api.provider_new(url, token)

    @classmethod
    def with_key(cls, url: str, client: str, key_file: str | os.PathLike[str]) -> Provider:
        """Makes a provider of a runner itself, with no cloud in between. Nothing is sent yet.

        Args:
            url: where the runner is.
            client: the name that the runner's admin registered this program's public key under.
            key_file: the PEM file of its private key, which signs each request and is never sent.
        """
        return cls._hold(api.provider_new_with_key(url, client, os.fspath(key_file)))

    def for_user(self, user: str) -> Provider:
        """Gives the same runner for one of the client's own users, whose jobs no other user sees."""
        return Provider._hold(api.provider_get_for_user(self._handle, user))

    def backends(self) -> list[Backend]:
        """Asks the server for the quantum computers it knows, those that are offline too."""
        with api.provider_get_backends(self._handle) as backends:
            count = api.backends_get_count(backends)
            return [Backend._hold(api.backends_get_backend(backends, index)) for index in range(count)]

    def get_backend(self, name: str) -> Backend:
        """Asks the server for the quantum computer of a name."""
        return Backend._hold(api.provider_get_backend(self._handle, name))

    def job(self, job_id: str) -> Job:
        """Asks the server for a job that was sent before, from this program or another."""
        return Job._hold(api.provider_get_job(self._handle, job_id))

    def projects(self) -> list[Project]:
        """Asks the cloud for the projects of the token's user, by name. The token must be for no project."""
        return read_projects(api.provider_get_projects(self._handle))

    def requests(self) -> list[Request]:
        """Asks the cloud for what the token's user asked for, the newest first, with the answers.

        The token must be for no project.
        """
        return read_requests(api.provider_get_requests(self._handle))

    def create_time_request(self, project_id: str, qpu_seconds: float, reason: str) -> str:
        """Asks the administrators of the cloud for more time for a project, and gives the id of the request.

        Their answer is in `requests()`, once they have decided. The token must be for no project.

        Args:
            project_id: the id of a project of `projects()`.
            qpu_seconds: how many seconds more.
            reason: why, for the administrators to read.
        """
        return api.provider_create_time_request(self._handle, project_id, qpu_seconds, reason)


class Backend(Held[api.Backend]):
    """A quantum computer, or a simulator of one, as the server said it was when it was asked for it."""

    @property
    def name(self) -> str:
        """What the server knows it by."""
        return self._get_info().name or ""

    @property
    def version(self) -> str:
        """The version of what runs it."""
        return self._get_info().version or ""

    @property
    def description(self) -> str:
        """What its owners say of it, or an empty text."""
        return self._get_info().description or ""

    @property
    def num_qubits(self) -> int:
        """How many qubits it has."""
        return self._get_info().num_qubits

    @property
    def is_online(self) -> bool:
        """Whether it takes jobs."""
        return self._get_info().is_online

    @property
    def is_simulator(self) -> bool:
        """Whether it simulates a quantum computer."""
        return self._get_info().is_simulator

    def target(self) -> Target:
        """Asks the server for its gates and which qubits it couples, to `transpile` a circuit to before it is run."""
        return Target._hold(api.backend_get_target(self._handle))

    def run(
        self,
        circuits: QuantumCircuit | Iterable[QuantumCircuit],
        *,
        shots: int | None = None,
        meas_level: MeasLevel | int = MeasLevel.CLASSIFIED,
        meas_return: MeasReturnType | str | None = None,
        project_id: str | None = None,
    ) -> Job:
        """Sends one circuit or several to be run, as one job, and gives the job without waiting for it.

        Args:
            circuits: what is run. Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits
                that it does not couple: a circuit of several qubits is best transpiled to `target()` first.
            shots: how many times each is run: 1024 if left out.
            meas_level: 2 for the bits of each shot, 1 for their points in the IQ plane, 0 for the signal itself.
            meas_return: whether each shot is sent, `"single"`, or their mean, `"avg"`. Points come of each shot if it
                is left out. The signal comes as the mean only, and bits of each shot only.
            project_id: the project whose time the job takes. A token that is for a project says it already.
        """
        options = api.run_options_new()
        if shots is not None:
            api.run_options_set_shots(options, shots)
        api.run_options_set_meas_level(options, enums.MeasLevel[MeasLevel(meas_level).name])
        if meas_return is not None:
            api.run_options_set_meas_return(options, enums.MeasReturnType[MeasReturnType(meas_return).name])
        if project_id is not None:
            api.run_options_set_project_id(options, project_id)
        listed = [circuits] if isinstance(circuits, QuantumCircuit) else list_values(circuits, "circuits")
        with api.circuits_new() as copies:
            for circuit in listed:
                api.circuits_add(copies, circuit._handle)
            return Job._hold(api.backend_run(self._handle, copies, options))

    def booking_rules(self) -> BookingRules:
        """Asks the cloud what the backend allows in a booking."""
        return read_booking_rules(api.backend_get_booking_rules(self._handle))

    def bookings(self) -> list[Booking]:
        """Asks the cloud for the bookings of the backend that have not ended, by when they start."""
        return read_bookings(api.backend_get_bookings(self._handle))

    def my_bookings(self) -> list[Booking]:
        """Asks the cloud for those of `bookings()` that are the token's user's own."""
        return read_bookings(api.backend_get_my_bookings(self._handle))

    def create_booking(self, starts_at: datetime.datetime, ends_at: datetime.datetime) -> str:
        """Books the backend, and gives the id of the booking. Meanwhile it runs only the jobs of the token's user.

        The token must be for no project. A time without a time zone is in that of the computer.

        Args:
            starts_at: when the booking starts.
            ends_at: when it ends.
        """
        return api.backend_create_booking(self._handle, starts_at.timestamp(), ends_at.timestamp())

    def change_booking(self, booking_id: str, starts_at: datetime.datetime, ends_at: datetime.datetime) -> None:
        """Moves a booking that has not started to other times. One that cannot be moved there stays as it is.

        The token and the times are as for `create_booking`.

        Args:
            booking_id: the id of a booking of `my_bookings()`.
            starts_at: when it is to start.
            ends_at: when it is to end.
        """
        api.backend_change_booking(self._handle, booking_id, starts_at.timestamp(), ends_at.timestamp())

    def cancel_booking(self, booking_id: str) -> None:
        """Cancels a booking that has not started. The token must be for no project."""
        api.backend_cancel_booking(self._handle, booking_id)

    def __repr__(self) -> str:
        return f"<Backend {self.name}>"

    def _get_info(self) -> api.BackendInfo:
        return api.backend_get_info(self._handle)


class JobStatus(enum.Enum):
    """How far a job is."""

    # It waits for its turn.
    QUEUED = "queued"
    RUNNING = "running"
    # It ran, and what it measured can be read.
    DONE = "done"
    CANCELLED = "cancelled"
    FAILED = "failed"

    @property
    def is_final(self) -> bool:
        """Whether nothing more happens to the job."""
        return self in (JobStatus.DONE, JobStatus.CANCELLED, JobStatus.FAILED)


class JobResult(Held[api.JobResult]):
    """What the circuits of a job measured. Each is asked for by its place in the job, the first unless one is given."""

    @property
    def shots(self) -> int:
        """How many times each circuit was run."""
        return api.job_result_get_shots(self._handle)

    @property
    def meas_level(self) -> MeasLevel:
        """How far the backend worked out what it measured."""
        return MeasLevel[api.job_result_get_meas_level(self._handle).name]

    def get_counts(self, circuit: int = 0) -> dict[str, int]:
        """Gives how many shots measured each value of the bits of a circuit, at measurement level 2."""
        return read_counts(api.job_result_get_counts(self._handle, circuit))

    def get_memory(self, circuit: int = 0) -> list[str]:
        """Gives the value of the bits of a circuit in each shot, in the order they were run, at measurement level 2."""
        return api.job_result_get_memory(self._handle, circuit).split("\n")

    def get_points(self, circuit: int = 0) -> list[list[complex]]:
        """Gives the points of each measured bit of a circuit, the lowest bit first, at measurement levels 1 and 0.

        A bit has a point for each shot, or only their mean; at level 0, the signal at each nanosecond.
        """
        count = api.job_result_get_measured_bit_count(self._handle, circuit)
        return [_read_points(api.job_result_get_points(self._handle, circuit, bit)) for bit in range(count)]

    def __repr__(self) -> str:
        return f"<JobResult of {self.shots} shots>"


@dataclasses.dataclass(frozen=True)
class Measurement:
    """What one measurement of a circuit gave."""

    # The place of the circuit in the job, from 0.
    circuit: int
    # The number that the backend's owners know the qubit by, as 12 of `q12`.
    qubit: int
    # The bit of the circuit that it was measured into.
    clbit: int
    # At measurement level 0, the frequency that the signal is still at, in Hz, and the seconds from where the phase
    # of that frequency is zero to the first point.
    frequency: float | None
    start: float | None
    _data: api.JobData = dataclasses.field(repr=False, compare=False)
    _index: int = dataclasses.field(repr=False, compare=False)

    def points(self) -> list[complex]:
        """Gives a point for each shot, or only their mean; at measurement level 0, the signal at each nanosecond.

        They are read from the `JobData` that the measurement is of, which must not have been closed.
        """
        return _read_points(api.job_data_get_points(self._data, self._index))


class JobData(Held[api.JobData]):
    """All that a job measured, whatever its level: the points of each measurement, or the signal itself."""

    @classmethod
    def read(cls, path: str | os.PathLike[str]) -> JobData:
        """Reads a file that `Job.save_data` wrote."""
        return cls._hold(api.job_data_read(os.fspath(path)))

    @property
    def job_id(self) -> str:
        """The id of the job."""
        return self._get_info().job_id or ""

    @property
    def meas_level(self) -> MeasLevel:
        """How far the backend was asked to work out what it measured."""
        return MeasLevel[self._get_info().meas_level.name]

    @property
    def meas_return(self) -> MeasReturnType:
        """Whether there is a point for each shot or only their mean."""
        return MeasReturnType[self._get_info().meas_return.name]

    @property
    def shots(self) -> int:
        """How many times each circuit was run."""
        return self._get_info().shots

    @property
    def measurements(self) -> list[Measurement]:
        """Those of the first circuit in the order they were made, then those of the second."""
        return [self._get_measurement(index) for index in range(self._get_info().measurement_count)]

    def __repr__(self) -> str:
        return f"<JobData of {self.job_id}>"

    def _get_info(self) -> api.JobDataInfo:
        """Asks the library how the job was measured."""
        return api.job_data_get_info(self._handle)

    def _get_measurement(self, index: int) -> Measurement:
        """Asks the library what one measurement was of."""
        found = api.job_data_get_measurement(self._handle, index)
        is_raw = self.meas_level == MeasLevel.RAW
        return Measurement(
            circuit=found.circuit,
            qubit=found.qubit,
            clbit=found.clbit,
            frequency=found.frequency if is_raw else None,
            start=found.start if is_raw else None,
            _data=self._handle,
            _index=index,
        )


class Job(Held[api.Job]):
    """Circuits that were sent to a backend."""

    @property
    def job_id(self) -> str:
        """The id that the server knows the job by, to find it again with `Provider.job`."""
        return api.job_get_id(self._handle) or ""

    def status(self) -> JobStatus:
        """Asks the server how far the job is."""
        return JobStatus[api.job_get_status(self._handle).name]

    def wait(self, timeout: float | None = None) -> JobStatus:
        """Waits until the job has ended, or for some seconds if they are given, and gives how far it is then."""
        if timeout is not None and not check_number(timeout, "timeout") >= 0:
            raise ValueError(f"`timeout` must be 0 seconds or more, not {timeout}")
        end = None if timeout is None else time.monotonic() + timeout
        while True:
            seconds = WAIT_SECONDS if end is None else min(WAIT_SECONDS, max(0.0, end - time.monotonic()))
            status = JobStatus[api.job_wait(self._handle, seconds).name]
            if status.is_final or (end is not None and time.monotonic() >= end):
                return status

    def result(self) -> JobResult:
        """Waits until the job has ended, and gives what its circuits measured.

        A job that failed or was cancelled raises a `QraceError` that says why.
        """
        # Let us not be weary in doing good, for we will reap in due season, if we don't give up.
        # (Galatians 6:9)
        self.wait()
        return JobResult._hold(api.job_get_result(self._handle))

    def data(self) -> JobData:
        """Waits until the job has ended, and gets all that it measured: also at level 2, the points behind the bits."""
        self.wait()
        return JobData._hold(api.job_get_data(self._handle))

    def save_data(self, path: str | os.PathLike[str]) -> None:
        """Waits until the job has ended, and saves all that it measured to a `.npz` file, over any file there.

        `JobData.read` reads the file, and so does `numpy.load`.
        """
        self.wait()
        api.job_save_data(self._handle, os.fspath(path))

    def cancel(self) -> None:
        """Asks the backend to cancel the job."""
        api.job_cancel(self._handle)

    def __repr__(self) -> str:
        return f"<Job {self.job_id}>"


def _read_points(points: list[api.Complex]) -> list[complex]:
    """Gives the points of the library as Python's own numbers."""
    return [complex(point.re, point.im) for point in points]
