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

//! What is kept for MSS and from it: the nonces of its signed requests, and the events it
//! could not be sent yet

use std::time::Duration;

use chrono::Utc;

use crate::sql::Value;
use crate::{Db, DbError};

/// An event kept for MSS
#[derive(Debug, Clone, PartialEq)]
pub struct KeptEvent {
    /// the order the events were kept in, which they are sent in
    pub sequence: i64,
    pub id: String,
    pub name: String,
    pub data: String,
}

impl Db {
    /// Claims a request's nonce for `ttl`, so that the request cannot be replayed; false if
    /// another request claimed it first
    pub async fn claim_nonce(
        &self,
        device_name: &str,
        nonce: &str,
        ttl: Duration,
    ) -> Result<bool, DbError> {
        let inserted = self
            .execute(
                "INSERT INTO mss_nonce (device_name, nonce, expires_at) VALUES ($1, $2, $3)",
                &[device_name.into(), nonce.into(), (Utc::now() + ttl).into()],
            )
            .await;
        match inserted {
            Ok(_) => Ok(true),
            Err(error) if error.is_integrity_error() => Ok(false),
            Err(error) => Err(error),
        }
    }

    pub async fn delete_expired_nonces(&self) -> Result<(), DbError> {
        self.execute(
            "DELETE FROM mss_nonce WHERE expires_at < $1",
            &[Utc::now().into()],
        )
        .await?;
        Ok(())
    }

    pub async fn is_any_event_kept(&self, device_name: &str) -> Result<bool, DbError> {
        let rows = self
            .fetch(
                "SELECT sequence FROM mss_event WHERE device_name = $1 LIMIT 1",
                &[device_name.into()],
            )
            .await?;
        Ok(!rows.is_empty())
    }

    pub async fn keep_event(
        &self,
        device_name: &str,
        id: &str,
        name: &str,
        data: &str,
    ) -> Result<(), DbError> {
        self.execute(
            "INSERT INTO mss_event (id, device_name, name, data) VALUES ($1, $2, $3, $4)",
            &[id.into(), device_name.into(), name.into(), data.into()],
        )
        .await?;
        Ok(())
    }

    /// Claims the device's oldest kept event, unless a claim on it younger than `claim_ttl`
    /// holds, so that the events reach MSS one at a time, in order
    pub async fn claim_oldest_event(
        &self,
        device_name: &str,
        claim_ttl: Duration,
    ) -> Result<Option<KeptEvent>, DbError> {
        let now = Utc::now();
        let mut transaction = self.begin_immediate().await?;
        let rows = transaction
            .fetch(
                "SELECT sequence, id, name, data, claimed_at FROM mss_event \
                 WHERE device_name = $1 ORDER BY sequence LIMIT 1",
                &[device_name.into()],
            )
            .await?;
        let Some(row) = rows.first() else {
            return Ok(None);
        };
        if row
            .opt_time(4)?
            .is_some_and(|claimed_at| claimed_at > now - claim_ttl)
        {
            return Ok(None);
        }
        let event = KeptEvent {
            sequence: row.int(0)?,
            id: row.text(1)?,
            name: row.text(2)?,
            data: row.text(3)?,
        };
        transaction
            .execute(
                "UPDATE mss_event SET claimed_at = $1 WHERE sequence = $2",
                &[now.into(), event.sequence.into()],
            )
            .await?;
        transaction.commit().await?;
        Ok(Some(event))
    }

    pub async fn release_event(&self, sequence: i64) -> Result<(), DbError> {
        self.execute(
            "UPDATE mss_event SET claimed_at = $1 WHERE sequence = $2",
            &[Value::Time(None), sequence.into()],
        )
        .await?;
        Ok(())
    }

    pub async fn delete_event(&self, sequence: i64) -> Result<(), DbError> {
        self.execute(
            "DELETE FROM mss_event WHERE sequence = $1",
            &[sequence.into()],
        )
        .await?;
        Ok(())
    }
}
