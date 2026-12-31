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

"""Projects, which have the time that jobs take, and requests for more of it."""

from __future__ import annotations

import dataclasses
import datetime
import enum

from qrace._layer import api
from qrace.booking import read_time


@dataclasses.dataclass(frozen=True)
class Project:
    """A group of users with time on the backends of a cloud."""

    id: str
    name: str
    description: str
    # Whether it is the one that a user has to themselves.
    is_personal: bool
    # Whether it may run jobs.
    is_active: bool
    # Whether its jobs may have pulses of their own.
    is_pulse_allowed: bool
    # The seconds left on the backends, which its last job may have made negative.
    qpu_seconds: float


class RequestStatus(enum.Enum):
    """Where a request is."""

    # Nobody has decided on it yet.
    PENDING = "pending"
    GRANTED = "granted"
    DECLINED = "declined"
    # The one who asked took it back.
    WITHDRAWN = "withdrawn"


@dataclasses.dataclass(frozen=True)
class Request:
    """What a user asked a cloud for, and what became of it."""

    id: str
    # What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
    kind: str
    # The name of the project it is about.
    project_name: str
    # The seconds that it asks for, or 0 if it is for something else.
    qpu_seconds: float
    # Why, as its user said.
    reason: str
    status: RequestStatus
    # What the one who decided had to say, or empty.
    answer: str
    # The seconds that it was granted, or 0.
    granted_qpu_seconds: float
    # In UTC.
    created_at: datetime.datetime


def read_projects(handle: api.Projects) -> list[Project]:
    """Copies projects out of the library, and frees what it has for them."""
    with handle:
        found = [api.projects_get_project(handle, index) for index in range(api.projects_get_count(handle))]
    return [Project(**dataclasses.asdict(project)) for project in found]


def read_requests(handle: api.Requests) -> list[Request]:
    """Copies requests out of the library, and frees what it has for them."""
    with handle:
        found = [api.requests_get_request(handle, index) for index in range(api.requests_get_count(handle))]
    return [_read_request(request) for request in found]


def _read_request(request: api.Request) -> Request:
    """Reads a request that the library gives."""
    values = dataclasses.asdict(request)
    values["status"] = RequestStatus[request.status.name]
    values["created_at"] = read_time(request.created_at)
    return Request(**values)
