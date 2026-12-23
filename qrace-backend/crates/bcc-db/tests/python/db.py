# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Uses a database as the Python backend does, for tests/migrations.rs"""

import json
import sys
from datetime import datetime, timezone

from alembic import command
from sqlmodel import Session

from services.booking import Booking, get_many_bookings, get_user_profile
from services.booking.dtos import User
from services.scheduler.store import JobRow
from utils.sql_db import get_alembic_config, get_sql_engine, migrate_sql_db

_TIME = datetime(2030, 1, 2, 3, 4, 5, 123000, tzinfo=timezone.utc)


def upgrade(url: str, revision: str) -> None:
    command.upgrade(get_alembic_config(url), revision)


def migrate(url: str, device_name: str) -> None:
    migrate_sql_db(url, device_name=device_name)


def check(url: str) -> None:
    """Fails when the database's schema is not the models'"""
    command.check(get_alembic_config(url))


def write(url: str) -> None:
    with Session(get_sql_engine(url)) as session:
        session.add(User(id="u1", name="Ada", email="ada@example.com"))
        session.add(
            Booking(
                id="b1",
                user_id="u1",
                device_name="alpha",
                start_utc=_TIME,
                end_utc=_TIME.replace(hour=4),
                total_duration=3600.0,
            )
        )
        session.add(
            JobRow(
                device_name="alpha",
                job_id="j1",
                user_id="u1",
                status="pending",
                updated_at=_TIME,
                created_at=_TIME,
                data="{}",
                stage="EXEC_Q",
            )
        )
        session.commit()


def read(url: str) -> None:
    engine = get_sql_engine(url)
    with Session(engine) as session:
        jobs = [
            (row.job_id, row.stage, row.updated_at.isoformat())
            for row in [session.get(JobRow, ("alpha", "j1"))]
            if row is not None
        ]
    print(
        json.dumps(
            {
                "bookings": [
                    (booking.id, booking.device_name, booking.user_id)
                    for booking in get_many_bookings(engine, "alpha")
                ],
                "email": get_user_profile(engine, "u1").email,
                "jobs": jobs,
            }
        )
    )


if __name__ == "__main__":
    globals()[sys.argv[1]](*sys.argv[2:])
