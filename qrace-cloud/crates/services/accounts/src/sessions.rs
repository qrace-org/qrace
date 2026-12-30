// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! The browsers that are signed in.

use chrono::{DateTime, TimeDelta, Utc};
use qrace_cloud_db::Db;
use qrace_cloud_db::time::{from_millis, to_millis};

use crate::error::AccountError;
use crate::secret::{generate_secret, hash_secret};
use crate::users::{User, Users, read_user};

/// The sessions that a database holds.
#[derive(Debug, Clone)]
pub struct Sessions {
    db: Db,
    lifetime: TimeDelta,
}

impl Sessions {
    /// Sessions that end after a time, however much they are used.
    #[must_use]
    pub fn new(db: Db, lifetime: TimeDelta) -> Self {
        Self { db, lifetime }
    }

    /// Begins a session of a user, and gives the secret that the browser is to show.
    ///
    /// # Errors
    ///
    /// Fails if the database does.
    pub async fn begin(&self, user: &User) -> Result<String, AccountError> {
        let secret = generate_secret();
        sqlx::query("INSERT INTO sessions (hash, user_id, expires_at) VALUES ($1, $2, $3)")
            .bind(hash_secret(&secret))
            .bind(&user.id)
            .bind(to_millis(Utc::now() + self.lifetime))
            .execute(self.db.pool())
            .await?;
        Ok(secret)
    }

    /// Finds whose session a secret is of, if it is of one that has not ended, of a user who may get in.
    ///
    /// # Errors
    ///
    /// Fails if the database does.
    pub async fn find_user(&self, secret: &str) -> Result<Option<User>, AccountError> {
        let now = Utc::now();
        let row = sqlx::query(
            "SELECT users.* FROM sessions JOIN users ON users.id = sessions.user_id \
             WHERE sessions.hash = $1 AND sessions.expires_at > $2 AND users.is_active = 1",
        )
        .bind(hash_secret(secret))
        .bind(to_millis(now))
        .fetch_optional(self.db.pool())
        .await?;
        let Some(row) = row else { return Ok(None) };
        let user = read_user(&row)?;
        Users::new(self.db.clone())
            .note_activity(&user, now)
            .await?;
        Ok(Some(user))
    }

    /// When the sessions of a user end, the first one first.
    ///
    /// # Errors
    ///
    /// Fails if the database does.
    pub async fn list_ends(&self, user_id: &str) -> Result<Vec<DateTime<Utc>>, AccountError> {
        let statement = "SELECT expires_at FROM sessions WHERE user_id = $1 ORDER BY expires_at";
        let ends: Vec<i64> = sqlx::query_scalar(statement)
            .bind(user_id)
            .fetch_all(self.db.pool())
            .await?;
        Ok(ends.into_iter().map(from_millis).collect())
    }

    /// Ends the session that a secret is of, if there is one.
    ///
    /// # Errors
    ///
    /// Fails if the database does.
    pub async fn end(&self, secret: &str) -> Result<(), AccountError> {
        sqlx::query("DELETE FROM sessions WHERE hash = $1")
            .bind(hash_secret(secret))
            .execute(self.db.pool())
            .await?;
        Ok(())
    }

    /// Forgets the sessions and the logins that ended by themselves.
    ///
    /// # Errors
    ///
    /// Fails if the database does.
    pub async fn forget_ended(&self) -> Result<(), AccountError> {
        let now = to_millis(Utc::now());
        sqlx::query("DELETE FROM sessions WHERE expires_at <= $1")
            .bind(now)
            .execute(self.db.pool())
            .await?;
        sqlx::query("DELETE FROM login_attempts WHERE expires_at <= $1")
            .bind(now)
            .execute(self.db.pool())
            .await?;
        Ok(())
    }
}
