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

//! Connecting to the database

use std::str::FromStr;
use std::time::Duration;

use sqlx::postgres::{PgConnectOptions, PgPool, PgPoolOptions};
use sqlx::sqlite::{
    SqliteConnectOptions, SqliteJournalMode, SqlitePool, SqlitePoolOptions, SqliteSynchronous,
};
use sqlx::{Postgres, Sqlite, Transaction};

use crate::DbError;

/// the key of the PostgreSQL advisory lock that immediate transactions take, "bcc_imme" in
/// ASCII, the one the Python backend takes
const IMMEDIATE_LOCK_KEY: i64 = 0x6263_635F_696D_6D65;

/// A device's database, with a pool of connections to it
#[derive(Debug, Clone)]
pub enum Db {
    Sqlite(SqlitePool),
    Postgres(PgPool),
}

/// A transaction that holds the database's write lock from its beginning
#[derive(Debug)]
pub enum ImmediateTransaction {
    // `'static`: it owns its connection from the pool, so borrows nothing
    Sqlite(Transaction<'static, Sqlite>),
    Postgres(Transaction<'static, Postgres>),
}

impl Db {
    /// Connects to the database of the URL, as SQLAlchemy writes it, e.g.
    /// `sqlite:////var/lib/bcc/booking.db` or `postgresql://user@host/name`
    ///
    /// A SQLite file is created if missing. It is written ahead to a log, synced at
    /// checkpoints rather than at every commit, and its foreign keys are not enforced, as the
    /// Python backend leaves them.
    pub async fn connect(url: &str) -> Result<Self, DbError> {
        let unsupported = || DbError::UnsupportedUrl(url.to_owned());
        let (scheme, rest) = url.split_once("://").ok_or_else(unsupported)?;
        // SQLAlchemy may name a driver after the dialect, as in `sqlite+aiosqlite`
        let dialect = match scheme.split_once('+') {
            Some((dialect, _driver)) => dialect,
            None => scheme,
        };
        match dialect {
            "sqlite" => {
                let path = rest.split('?').next().unwrap_or_default();
                let path = path.strip_prefix('/').unwrap_or(path);
                connect_sqlite(path).await
            }
            "postgresql" => {
                let options = PgConnectOptions::from_str(&format!("postgresql://{rest}"))?;
                let pool = PgPoolOptions::new().connect_with(options).await?;
                Ok(Self::Postgres(pool))
            }
            _ => Err(unsupported()),
        }
    }

    /// Begins a transaction that takes the database's write lock at once, so that what it
    /// reads cannot change before it writes, even from another process: on SQLite, SQLite's
    /// own; on PostgreSQL, one that only these transactions take, held to their end
    pub async fn begin_immediate(&self) -> Result<ImmediateTransaction, DbError> {
        match self {
            Self::Sqlite(pool) => Ok(ImmediateTransaction::Sqlite(
                pool.begin_with("BEGIN IMMEDIATE").await?,
            )),
            Self::Postgres(pool) => {
                let mut transaction = pool.begin().await?;
                sqlx::query("SELECT pg_advisory_xact_lock($1)")
                    .bind(IMMEDIATE_LOCK_KEY)
                    .execute(&mut *transaction)
                    .await?;
                Ok(ImmediateTransaction::Postgres(transaction))
            }
        }
    }

    pub async fn close(&self) {
        match self {
            Self::Sqlite(pool) => pool.close().await,
            Self::Postgres(pool) => pool.close().await,
        }
    }
}

async fn connect_sqlite(path: &str) -> Result<Db, DbError> {
    let is_memory = matches!(path, "" | ":memory:");
    let options = SqliteConnectOptions::new()
        .foreign_keys(false)
        .busy_timeout(Duration::from_secs(5))
        .synchronous(SqliteSynchronous::Normal);
    let pool = if is_memory {
        // each connection of a database in memory would else be of its own
        SqlitePoolOptions::new()
            .max_connections(1)
            .idle_timeout(None)
            .max_lifetime(None)
            .connect_with(options.in_memory(true))
            .await?
    } else {
        let options = options
            .filename(path)
            .create_if_missing(true)
            .journal_mode(SqliteJournalMode::Wal);
        SqlitePoolOptions::new().connect_with(options).await?
    };
    Ok(Db::Sqlite(pool))
}

impl ImmediateTransaction {
    pub async fn commit(self) -> Result<(), DbError> {
        match self {
            Self::Sqlite(transaction) => transaction.commit().await?,
            Self::Postgres(transaction) => transaction.commit().await?,
        }
        Ok(())
    }

    pub async fn rollback(self) -> Result<(), DbError> {
        match self {
            Self::Sqlite(transaction) => transaction.rollback().await?,
            Self::Postgres(transaction) => transaction.rollback().await?,
        }
        Ok(())
    }
}
