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

//! What the operator of a cloud does on its machine, without signing in.

use chrono::{TimeDelta, Utc};
use qrace_cloud_accounts::{AccountError, Projects, Tokens, Users};
use qrace_cloud_db::time::to_millis;
use qrace_cloud_db::{Db, DbError};
use uuid::Uuid;

use crate::config::Config;

const TITLE: &str = "from the operator";

/// What a token is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenScope {
    /// The jobs of the project that is its user's alone.
    OwnProject,
    /// All that its user may do.
    Everything,
}

/// Why no token was made.
#[derive(Debug, thiserror::Error)]
pub enum TokenError {
    #[error("{0:?} is no email")]
    NoEmail(String),
    #[error("a token lives from 1 to {0} days")]
    Lifetime(u32),
    #[error("{0} is shut out")]
    ShutOut(String),
    #[error("the threads of the cloud: {0}")]
    Threads(std::io::Error),
    #[error(transparent)]
    Accounts(#[from] AccountError),
    #[error(transparent)]
    Database(#[from] DbError),
}

/// Makes a token of a user, and gives its secret, which is not kept.
///
/// Someone whom the cloud does not know becomes a user. The cloud may be running.
///
/// # Errors
///
/// Fails if the email is none, if the token would live too long, if the user is shut out, or if the database cannot be used.
pub async fn create_token(
    config: &Config,
    email: &str,
    scope: TokenScope,
    days: u32,
) -> Result<String, TokenError> {
    if !email.contains('@') {
        return Err(TokenError::NoEmail(email.to_owned()));
    }
    let max_days = config.accounts.max_token_days;
    if !(1..=max_days).contains(&days) {
        return Err(TokenError::Lifetime(max_days));
    }
    let db = Db::connect(&config.database.url).await?;
    let users = Users::new(db.clone());
    let user = users.ensure(email).await?;
    // As when they sign in.
    users.make_admins(&config.accounts.admins).await?;
    if !user.is_active {
        return Err(TokenError::ShutOut(user.email));
    }
    let projects = Projects::new(db.clone());
    projects
        .ensure_personal(&user, config.accounts.qpu_seconds)
        .await?;
    let project_id = match scope {
        TokenScope::OwnProject => Some(projects.get_personal(&user).await?.id),
        TokenScope::Everything => None,
    };
    let tokens = Tokens::new(db.clone());
    let lifetime = TimeDelta::days(days.into());
    let (token, secret) = tokens
        .create(&user, project_id.as_deref(), TITLE, lifetime)
        .await?;
    sqlx::query("INSERT INTO audit (id, happened_at, actor, action, subject) VALUES ($1, $2, 'operator', 'create-token', $3)")
        .bind(Uuid::new_v4().to_string())
        .bind(to_millis(Utc::now()))
        .bind(&token.id)
        .execute(db.pool())
        .await
        .map_err(DbError::from)?;
    db.close().await;
    Ok(secret)
}
