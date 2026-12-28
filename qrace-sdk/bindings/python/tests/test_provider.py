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

import signal
import threading
import time

import pytest
from utils.circuits import make_bell_pair
from utils.files import get_path
from utils.stand_in import start_stand_in

import alqontrol
from alqontrol import AlqontrolError, ErrorKind, JobStatus, Provider

TOKEN = "app-token"


@pytest.fixture(scope="module")
def url():
    with start_stand_in() as url:
        yield url


@pytest.fixture
def provider(url):
    return Provider(url, TOKEN)


def test_the_backends_of_a_server_are_listed(provider):
    backends = provider.backends()

    assert [backend.name for backend in backends] == ["sim_3q", "offline"]
    assert [backend.is_online for backend in backends] == [True, False]
    simulator = backends[0]
    assert (simulator.num_qubits, simulator.is_simulator) == (3, True)
    assert (simulator.version, simulator.description) == ("2026.12.0", "Three qubits in a row")


def test_a_circuit_is_fitted_to_a_backend_run_and_counted(provider):
    backend = provider.get_backend("sim_3q")
    fitted = alqontrol.transpile(make_bell_pair(), backend.target())

    job = backend.run(fitted.circuit, shots=100)

    assert job.wait() == JobStatus.DONE
    result = job.result()
    assert result.shots == 100
    assert result.get_counts() == {"00": 50, "11": 50}


def test_several_circuits_are_one_job(provider):
    job = provider.get_backend("sim_3q").run([make_bell_pair(), make_bell_pair().measure_all()])

    result = job.result()

    assert result.shots == 1024
    assert result.get_counts(1) == {"00 00": 512, "11 11": 512}
    with pytest.raises(IndexError):
        result.get_counts(2)


def test_a_job_is_found_by_its_id(provider):
    sent = provider.get_backend("sim_3q").run(make_bell_pair(), shots=10)

    found = provider.job(sent.job_id)

    assert found.result().get_counts() == {"00": 5, "11": 5}


def test_a_job_is_cancelled(provider):
    job = provider.get_backend("sim_3q").run(make_bell_pair())

    job.cancel()

    assert job.status() == JobStatus.CANCELLED
    with pytest.raises(AlqontrolError, match="was cancelled") as caught:
        job.result()
    assert caught.value.kind == ErrorKind.BACKEND_ERROR


def test_a_job_that_does_not_end_is_waited_for_no_longer_than_asked(provider):
    assert provider.job("queued-job").wait(timeout=0.01) == JobStatus.QUEUED


def test_waiting_for_a_job_is_interrupted(provider):
    job = provider.job("queued-job")
    threading.Timer(0.2, signal.raise_signal, [signal.SIGINT]).start()
    start = time.monotonic()

    with pytest.raises(KeyboardInterrupt):
        job.result()

    assert time.monotonic() - start < 10


def test_a_timeout_that_is_no_time_is_refused(provider):
    job = provider.job("queued-job")

    for timeout in (-1, float("nan")):
        with pytest.raises(ValueError, match="timeout"):
            job.wait(timeout)


def test_what_goes_wrong_has_a_kind_of_its_own(url, provider):
    with pytest.raises(AlqontrolError, match="qubit 0 is not calibrated") as failed:
        provider.job("failed-job").result()
    assert failed.value.kind == ErrorKind.BACKEND_ERROR

    with pytest.raises(AlqontrolError, match="at most 1000000 shots") as refused:
        provider.get_backend("sim_3q").run(make_bell_pair(), shots=1_000_001)
    assert refused.value.kind == ErrorKind.INVALID_INPUT

    with pytest.raises(AlqontrolError, match="the token is not valid") as unknown:
        Provider(url, "another").backends()
    assert unknown.value.kind == ErrorKind.INVALID_INPUT

    with pytest.raises(AlqontrolError) as unreachable:
        # Nothing listens on port 1.
        Provider("http://127.0.0.1:1").backends()
    assert unreachable.value.kind == ErrorKind.CONNECTION_ERROR


def test_a_client_with_a_key_sends_jobs_for_its_users(url):
    backend_itself = Provider.with_key(url, "lab", get_path("crates/remote/stand-in/client_key.pem"))
    of_ada = backend_itself.for_user("ada")

    job = of_ada.get_backend("sim_3q").run(make_bell_pair(), shots=10)

    assert of_ada.job(job.job_id).result().get_counts() == {"00": 5, "11": 5}
    with pytest.raises(AlqontrolError):
        backend_itself.for_user("bob").job(job.job_id)


def test_a_key_that_cannot_be_read_is_refused(url, tmp_path):
    with pytest.raises(AlqontrolError, match="missing.key") as missing:
        Provider.with_key(url, "lab", tmp_path / "missing.key")
    assert missing.value.kind == ErrorKind.INVALID_INPUT
