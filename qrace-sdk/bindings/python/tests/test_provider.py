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

import signal
import threading
import time

import pytest
from utils.circuits import make_bell_pair
from utils.files import get_path
from utils.stand_in import start_stand_in

import qrace
from qrace import ErrorKind, JobData, JobStatus, MeasLevel, MeasReturnType, Provider, QraceError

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
    assert (simulator.version, simulator.description) == ("2027.1.0-rc.3", "Three qubits in a row")


def test_a_circuit_is_fitted_to_a_backend_run_and_counted(provider):
    backend = provider.get_backend("sim_3q")
    fitted = qrace.transpile(make_bell_pair(), backend.target())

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
    with pytest.raises(QraceError, match="there is no circuit 2"):
        result.get_counts(2)


def test_the_bits_of_each_shot_come_in_order(provider):
    result = provider.get_backend("sim_3q").run(make_bell_pair(), shots=3).result()

    assert result.meas_level == MeasLevel.CLASSIFIED
    assert result.get_memory() == ["00", "11", "00"]
    with pytest.raises(QraceError, match="levels 0 and 1 only"):
        result.get_points()


def test_the_points_of_each_measured_bit_are_read(provider):
    backend = provider.get_backend("sim_3q")

    single = backend.run(make_bell_pair(), shots=2, meas_level=1).result()
    average = backend.run(make_bell_pair(), shots=2, meas_level=1, meas_return="avg").result()

    assert single.meas_level == MeasLevel.KERNELED
    assert single.get_points() == [[-1 + 0.5j, 1 + 0.5j], [-1 + 1.5j, 1 + 1.5j]]
    assert average.get_points() == [[0.5j], [1.5j]]
    with pytest.raises(QraceError, match="level 2 only"):
        single.get_counts()


def test_the_signal_is_read(provider):
    result = provider.get_backend("sim_3q").run(make_bell_pair(), shots=2, meas_level=MeasLevel.RAW).result()

    assert result.meas_level == MeasLevel.RAW
    assert result.get_points() == [[0.5j, 1 + 0.5j, 2 + 0.5j, 3 + 0.5j], [1.5j, 1 + 1.5j, 2 + 1.5j, 3 + 1.5j]]


def test_the_data_of_a_job_are_saved_and_read(provider, tmp_path):
    job = provider.get_backend("sim_3q").run(make_bell_pair(), shots=2, meas_level=0)

    job.save_data(tmp_path / "job.npz")
    data = JobData.read(tmp_path / "job.npz")

    assert (data.job_id, data.shots) == (job.job_id, 2)
    assert (data.meas_level, data.meas_return) == (MeasLevel.RAW, MeasReturnType.AVERAGE)
    second = data.measurements[1]
    assert (second.circuit, second.qubit, second.clbit) == (0, 7, 1)
    assert (second.frequency, second.start) == (50e6, 2e-6)
    assert second.points() == [1.5j, 1 + 1.5j, 2 + 1.5j, 3 + 1.5j]
    assert data.measurements == job.data().measurements


def test_the_points_behind_the_bits_are_in_the_data(provider):
    data = provider.get_backend("sim_3q").run(make_bell_pair(), shots=2).data()

    assert data.meas_level == MeasLevel.CLASSIFIED
    first = data.measurements[0]
    assert first.points() == [-1 + 0.5j, 1 + 0.5j]
    assert first.frequency is None


def test_a_level_or_a_file_that_there_is_not_is_refused(provider, tmp_path):
    backend = provider.get_backend("sim_3q")

    with pytest.raises(ValueError, match="3"):
        backend.run(make_bell_pair(), meas_level=3)
    with pytest.raises(QraceError, match="mean"):
        backend.run(make_bell_pair(), meas_level=0, meas_return="single")
    with pytest.raises(QraceError, match="nowhere.npz"):
        JobData.read(tmp_path / "nowhere.npz")


def test_a_job_is_found_by_its_id(provider):
    sent = provider.get_backend("sim_3q").run(make_bell_pair(), shots=10)

    found = provider.job(sent.job_id)

    assert found.result().get_counts() == {"00": 5, "11": 5}


def test_a_job_is_cancelled(provider):
    job = provider.get_backend("sim_3q").run(make_bell_pair())

    job.cancel()

    assert job.status() == JobStatus.CANCELLED
    with pytest.raises(QraceError, match="was cancelled") as caught:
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
    with pytest.raises(QraceError, match="qubit 0 is not calibrated") as failed:
        provider.job("failed-job").result()
    assert failed.value.kind == ErrorKind.BACKEND_ERROR

    with pytest.raises(QraceError, match="at most 1000000 shots") as refused:
        provider.get_backend("sim_3q").run(make_bell_pair(), shots=1_000_001)
    assert refused.value.kind == ErrorKind.INVALID_INPUT

    with pytest.raises(QraceError, match="the token is not valid") as unknown:
        Provider(url, "another").backends()
    assert unknown.value.kind == ErrorKind.INVALID_INPUT

    with pytest.raises(QraceError) as unreachable:
        # Nothing listens on port 1.
        Provider("http://127.0.0.1:1").backends()
    assert unreachable.value.kind == ErrorKind.CONNECTION_ERROR


def test_a_client_with_a_key_sends_jobs_for_its_users(url):
    backend_itself = Provider.with_key(url, "lab", get_path("crates/remote/stand-in/client_key.pem"))
    of_ada = backend_itself.for_user("ada")

    job = of_ada.get_backend("sim_3q").run(make_bell_pair(), shots=10)

    assert of_ada.job(job.job_id).result().get_counts() == {"00": 5, "11": 5}
    with pytest.raises(QraceError):
        backend_itself.for_user("bob").job(job.job_id)


def test_a_key_that_cannot_be_read_is_refused(url, tmp_path):
    with pytest.raises(QraceError, match="missing.key") as missing:
        Provider.with_key(url, "lab", tmp_path / "missing.key")
    assert missing.value.kind == ErrorKind.INVALID_INPUT
