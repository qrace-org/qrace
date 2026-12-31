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

from datetime import datetime, timedelta, timezone

import pytest
from utils.circuits import make_bell_pair
from utils.stand_in import start_stand_in

from qrace import BookingRules, ErrorKind, JobStatus, Project, Provider, QraceError, Request, RequestStatus

# When someone else has booked the backend, for an hour.
NINE = datetime(2100, 1, 1, 9, tzinfo=timezone.utc)
HOUR = timedelta(hours=1)


@pytest.fixture(scope="module")
def provider():
    with start_stand_in() as url:
        yield Provider(url, "app-token")


@pytest.fixture
def backend(provider):
    return provider.get_backend("sim_3q")


def test_a_backend_is_booked_and_the_booking_moved_and_cancelled(backend):
    booking_id = backend.create_booking(NINE + HOUR, NINE + 2 * HOUR)
    backend.change_booking(booking_id, NINE + 3 * HOUR, NINE + 4 * HOUR)
    [mine] = backend.my_bookings()
    others, _ = backend.bookings()
    backend.cancel_booking(booking_id)

    assert (mine.id, mine.user_id) == (booking_id, "ada")
    assert (mine.starts_at, mine.ends_at) == (NINE + 3 * HOUR, NINE + 4 * HOUR)
    assert (others.user_id, others.starts_at) == ("", NINE)
    assert backend.my_bookings() == []
    with pytest.raises(QraceError, match="another booking is in the way") as taken:
        backend.create_booking(NINE, NINE + HOUR)
    assert taken.value.kind == ErrorKind.INVALID_INPUT


def test_the_rules_for_bookings_are_read(backend):
    assert backend.booking_rules() == BookingRules(
        min_length=60, max_length=7200, max_per_day=4, max_idle_time=300, max_days_ahead=14
    )


def test_the_projects_of_a_user_are_listed_with_the_time_left(provider):
    personal, shared = provider.projects()

    assert (personal.is_personal, personal.qpu_seconds) == (True, 60)
    assert shared == Project(
        id="project-2",
        name="Qubit physics",
        description="Coherence of new chips",
        is_personal=False,
        is_active=False,
        is_pulse_allowed=True,
        qpu_seconds=-1.5,
    )


def test_time_is_asked_for_and_the_answer_read(provider):
    request_id = provider.create_time_request("project-2", 7200, "One more sweep")

    pending, granted = provider.requests()
    assert (pending.id, pending.reason, pending.qpu_seconds) == (request_id, "One more sweep", 7200)
    assert (pending.status, pending.answer) == (RequestStatus.PENDING, "")
    assert granted == Request(
        id="granted-request",
        kind="time",
        project_name="Qubit physics",
        qpu_seconds=3600,
        reason="A sweep of all couplers",
        status=RequestStatus.GRANTED,
        answer="Half of it for now",
        granted_qpu_seconds=1800,
        created_at=datetime(2026, 12, 28, 10, tzinfo=timezone.utc),
    )


def test_a_job_takes_the_time_of_the_project_it_names(backend):
    job = backend.run(make_bell_pair(), project_id="project-1")

    assert job.wait() == JobStatus.DONE
    with pytest.raises(QraceError, match="there is no such project"):
        backend.run(make_bell_pair(), project_id="project-3")
