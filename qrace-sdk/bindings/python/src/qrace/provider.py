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
import enum
import os
import time
from collections.abc import Iterable

from qrace._arguments import list_values
from qrace._held import Held
from qrace._layer import api
from qrace._layer.runtime import check_number
from qrace.circuit import QuantumCircuit, read_counts
from qrace.transpiler import Target

# How many seconds the library waits at a time. Python heeds an interrupt, as Ctrl-C is, only in between.
WAIT_SECONDS = 1.0


class Provider(Held[api.Provider]):
    """A server that knows some quantum computers."""

    def __init__(self, url: str, token: str | None = None) -> None:
        """Makes a provider of the server at an address: `Provider("http://localhost:8002", token)`. Nothing is sent yet.

        Args:
            url: where the server is, on the internet, on a network or on this computer.
            token: the app token of an account on it. A server without accounts needs none.
        """
        self._handle = api.provider_new(url, token)

    @classmethod
    def with_key(cls, url: str, client: str, key_file: str | os.PathLike[str]) -> Provider:
        """Makes a provider of a backend itself, with no frontend in between. Nothing is sent yet.

        Args:
            url: where the backend is.
            client: the name that the backend's admin registered this program's public key under.
            key_file: the PEM file of its private key, which signs each request and is never sent.
        """
        return cls._hold(api.provider_new_with_key(url, client, os.fspath(key_file)))

    def for_user(self, user: str) -> Provider:
        """Gives the same backend for one of the client's own users, whose jobs no other user sees."""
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

    def run(self, circuits: QuantumCircuit | Iterable[QuantumCircuit], *, shots: int | None = None) -> Job:
        """Sends one circuit or several to be run, as one job, and gives the job without waiting for it.

        Args:
            circuits: what is run. Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits
                that it does not couple: a circuit of several qubits is best transpiled to `target()` first.
            shots: how many times each is run: 1024 if left out.
        """
        options = api.run_options_new()
        if shots is not None:
            api.run_options_set_shots(options, shots)
        listed = [circuits] if isinstance(circuits, QuantumCircuit) else list_values(circuits, "circuits")
        with api.circuits_new() as copies:
            for circuit in listed:
                api.circuits_add(copies, circuit._handle)
            return Job._hold(api.backend_run(self._handle, copies, options))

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


@dataclasses.dataclass(frozen=True)
class JobResult:
    """What the circuits of a job measured."""

    # How many times each circuit was run.
    shots: int
    _counts: tuple[dict[str, int], ...] = dataclasses.field(repr=False, hash=False)

    def get_counts(self, circuit: int = 0) -> dict[str, int]:
        """Gives how many shots measured each value of the bits of a circuit: of the first, or of that at an index."""
        return dict(self._counts[circuit])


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
        with api.job_get_result(self._handle) as result:
            count = api.job_result_get_circuit_count(result)
            counts = tuple(read_counts(api.job_result_get_counts(result, index)) for index in range(count))
            return JobResult(api.job_result_get_shots(result), counts)

    def cancel(self) -> None:
        """Asks the backend to cancel the job. At a frontend, only the program that sent a job can."""
        api.job_cancel(self._handle)

    def __repr__(self) -> str:
        return f"<Job {self.job_id}>"
