// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The migrations of the schema: the Python backend's Alembic revisions 0001 to 0012,
//! recorded in `alembic_version` as Alembic records them
//!
//! On SQLite, a table is altered as Alembic alters it, by copying it, and each table, index
//! and column is written as Alembic writes it.

use sqlx::{AssertSqlSafe, PgConnection, SqliteConnection};

use crate::{Db, DbError, ImmediateTransaction};

/// the newest revision
pub const HEAD: &str = "0012";

/// What a revision does
#[derive(Clone, Copy)]
enum Step {
    Sql(&'static str),
    /// Gives the bookings made before they were each a device's to the device migrating
    GiveBookingsToDevice,
}

struct Revision {
    id: &'static str,
    sqlite: &'static [Step],
    postgres: &'static [Step],
}

/// Brings the database to the newest schema. `device_name` is the device migrating it, to
/// which the bookings from before they were keyed by device go
pub async fn migrate(db: &Db, device_name: Option<&str>) -> Result<(), DbError> {
    upgrade_to(db, HEAD, device_name).await
}

/// Brings the database to the revision; one already at it or newer is left as it is
pub async fn upgrade_to(db: &Db, target: &str, device_name: Option<&str>) -> Result<(), DbError> {
    let target = position(target)?;
    let mut transaction = db.begin_immediate().await?;
    let current = match &mut transaction {
        ImmediateTransaction::Sqlite(tx) => read_sqlite_version(tx).await?,
        ImmediateTransaction::Postgres(tx) => read_postgres_version(tx).await?,
    };
    let applied = match &current {
        Some(current) => position(current)? + 1,
        None => 0,
    };
    let pending = REVISIONS.iter().enumerate().take(target + 1).skip(applied);
    for (index, revision) in pending {
        let previous = index.checked_sub(1).map(|index| REVISIONS[index].id);
        match &mut transaction {
            ImmediateTransaction::Sqlite(tx) => {
                run_sqlite(tx, revision, previous, device_name).await?;
            }
            ImmediateTransaction::Postgres(tx) => {
                run_postgres(tx, revision, previous, device_name).await?;
            }
        }
    }
    transaction.commit().await
}

/// The revision the database is at; none before its first
pub async fn current_revision(db: &Db) -> Result<Option<String>, DbError> {
    match db {
        Db::Sqlite(pool) => read_sqlite_version(&mut *pool.acquire().await?).await,
        Db::Postgres(pool) => read_postgres_version(&mut *pool.acquire().await?).await,
    }
}

fn position(id: &str) -> Result<usize, DbError> {
    REVISIONS
        .iter()
        .position(|revision| revision.id == id)
        .ok_or_else(|| DbError::UnknownRevision(id.to_owned()))
}

async fn has_sqlite_table(connection: &mut SqliteConnection, name: &str) -> Result<bool, DbError> {
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = ?")
            .bind(name)
            .fetch_one(connection)
            .await?;
    Ok(count > 0)
}

async fn read_sqlite_version(connection: &mut SqliteConnection) -> Result<Option<String>, DbError> {
    if !has_sqlite_table(connection, "alembic_version").await? {
        return Ok(None);
    }
    Ok(
        sqlx::query_scalar("SELECT version_num FROM alembic_version")
            .fetch_optional(connection)
            .await?,
    )
}

async fn has_postgres_table(connection: &mut PgConnection, name: &str) -> Result<bool, DbError> {
    Ok(sqlx::query_scalar("SELECT to_regclass($1) IS NOT NULL")
        .bind(name)
        .fetch_one(connection)
        .await?)
}

async fn read_postgres_version(connection: &mut PgConnection) -> Result<Option<String>, DbError> {
    if !has_postgres_table(connection, "alembic_version").await? {
        return Ok(None);
    }
    Ok(
        sqlx::query_scalar("SELECT version_num FROM alembic_version")
            .fetch_optional(connection)
            .await?,
    )
}

async fn run_sqlite(
    connection: &mut SqliteConnection,
    revision: &Revision,
    previous: Option<&str>,
    device_name: Option<&str>,
) -> Result<(), DbError> {
    if previous.is_none() && !has_sqlite_table(connection, "alembic_version").await? {
        sqlx::raw_sql(VERSION_TABLE_SQLITE)
            .execute(&mut *connection)
            .await?;
    }
    // a database from before Alembic has the first tables already, as SQLModel made them
    let is_skipped = previous.is_none() && has_sqlite_table(connection, "user").await?;
    let steps = if is_skipped { &[] } else { revision.sqlite };
    for step in steps {
        match step {
            Step::Sql(sql) => {
                sqlx::raw_sql(*sql).execute(&mut *connection).await?;
            }
            Step::GiveBookingsToDevice => {
                let booking = sqlx::query("SELECT 1 FROM booking")
                    .fetch_optional(&mut *connection)
                    .await?;
                if booking.is_some() {
                    sqlx::query("UPDATE booking SET device_name = ?")
                        .bind(device_name.ok_or(DbError::NoMigratingDevice)?)
                        .execute(&mut *connection)
                        .await?;
                }
            }
        }
    }
    let version = version_sql(revision.id, previous);
    sqlx::raw_sql(AssertSqlSafe(version))
        .execute(connection)
        .await?;
    Ok(())
}

async fn run_postgres(
    connection: &mut PgConnection,
    revision: &Revision,
    previous: Option<&str>,
    device_name: Option<&str>,
) -> Result<(), DbError> {
    if previous.is_none() && !has_postgres_table(connection, "alembic_version").await? {
        sqlx::raw_sql(VERSION_TABLE_POSTGRES)
            .execute(&mut *connection)
            .await?;
    }
    let is_skipped = previous.is_none() && has_postgres_table(connection, "\"user\"").await?;
    let steps = if is_skipped { &[] } else { revision.postgres };
    for step in steps {
        match step {
            Step::Sql(sql) => {
                sqlx::raw_sql(*sql).execute(&mut *connection).await?;
            }
            Step::GiveBookingsToDevice => {
                let booking = sqlx::query("SELECT 1 FROM booking")
                    .fetch_optional(&mut *connection)
                    .await?;
                if booking.is_some() {
                    sqlx::query("UPDATE booking SET device_name = $1")
                        .bind(device_name.ok_or(DbError::NoMigratingDevice)?)
                        .execute(&mut *connection)
                        .await?;
                }
            }
        }
    }
    let version = version_sql(revision.id, previous);
    sqlx::raw_sql(AssertSqlSafe(version))
        .execute(connection)
        .await?;
    Ok(())
}

/// Records the revision; both ids are this module's own
fn version_sql(id: &str, previous: Option<&str>) -> String {
    match previous {
        None => format!("INSERT INTO alembic_version (version_num) VALUES ('{id}')"),
        Some(previous) => format!(
            "UPDATE alembic_version SET version_num='{id}' \
             WHERE alembic_version.version_num = '{previous}'"
        ),
    }
}

const VERSION_TABLE_SQLITE: &str = "CREATE TABLE alembic_version (\n\
    \tversion_num VARCHAR(32) NOT NULL, \n\
    \tCONSTRAINT alembic_version_pkc PRIMARY KEY (version_num)\n)";
const VERSION_TABLE_POSTGRES: &str = VERSION_TABLE_SQLITE;

const REVISIONS: [Revision; 12] = [
    Revision {
        id: "0001",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0001.sql"))],
        postgres: &[Step::Sql(include_str!("sql/postgres/0001.sql"))],
    },
    Revision {
        id: "0002",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0002.sql"))],
        postgres: &[Step::Sql("ALTER TABLE \"user\" DROP COLUMN password")],
    },
    Revision {
        id: "0003",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0003.sql"))],
        postgres: &[Step::Sql(include_str!("sql/postgres/0003.sql"))],
    },
    Revision {
        id: "0004",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0004.sql"))],
        postgres: &[Step::Sql(include_str!("sql/postgres/0004.sql"))],
    },
    Revision {
        id: "0005",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0005.sql"))],
        postgres: &[Step::Sql(
            "ALTER TABLE booking DROP COLUMN start_event_id;\n\
             ALTER TABLE booking DROP COLUMN end_event_id;\n\
             ALTER TABLE booking DROP COLUMN idle_timer_id",
        )],
    },
    Revision {
        id: "0006",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0006.sql"))],
        postgres: &[Step::Sql(include_str!("sql/sqlite/0006.sql"))],
    },
    Revision {
        id: "0007",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0007.sql"))],
        postgres: &[Step::Sql(include_str!("sql/sqlite/0007.sql"))],
    },
    Revision {
        id: "0008",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0008.sql"))],
        postgres: &[Step::Sql(include_str!("sql/postgres/0008.sql"))],
    },
    Revision {
        id: "0009",
        sqlite: &[Step::Sql(include_str!("sql/sqlite/0009.sql"))],
        postgres: &[Step::Sql(include_str!("sql/postgres/0009.sql"))],
    },
    Revision {
        id: "0010",
        sqlite: &[
            Step::Sql("ALTER TABLE booking ADD COLUMN device_name VARCHAR"),
            Step::GiveBookingsToDevice,
            Step::Sql(include_str!("sql/sqlite/0010.sql")),
        ],
        postgres: &[
            Step::Sql("ALTER TABLE booking ADD COLUMN device_name VARCHAR"),
            Step::GiveBookingsToDevice,
            Step::Sql(
                "ALTER TABLE booking ALTER COLUMN device_name SET NOT NULL;\n\
                 CREATE INDEX ix_booking_device_name ON booking (device_name)",
            ),
        ],
    },
    Revision {
        id: "0011",
        sqlite: &[Step::Sql(
            "ALTER TABLE job ADD COLUMN experiment_folder VARCHAR",
        )],
        postgres: &[Step::Sql(
            "ALTER TABLE job ADD COLUMN experiment_folder VARCHAR",
        )],
    },
    Revision {
        id: "0012",
        sqlite: &[
            Step::Sql("ALTER TABLE recalibration ADD COLUMN recipe VARCHAR"),
            Step::Sql(
                "ALTER TABLE recalibration ADD COLUMN is_cancel_requested \
                 BOOLEAN DEFAULT 0 NOT NULL",
            ),
        ],
        postgres: &[
            Step::Sql("ALTER TABLE recalibration ADD COLUMN recipe VARCHAR"),
            Step::Sql(
                "ALTER TABLE recalibration ADD COLUMN is_cancel_requested \
                 BOOLEAN DEFAULT false NOT NULL",
            ),
        ],
    },
];
