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

//! The events kept for MSS until it can be sent them

use std::time::Duration;

use bcc_db::sql::Value;
use bcc_db::{Db, DbError};
use chrono::Utc;

/// An event kept for MSS
#[derive(Debug, Clone, PartialEq)]
pub struct KeptEvent {
    /// the order the events were kept in, which they are sent in
    pub sequence: i64,
    pub id: String,
    pub name: String,
    pub data: String,
}

pub async fn is_any_kept(db: &Db, device_name: &str) -> Result<bool, DbError> {
    let rows = db
        .fetch(
            "SELECT sequence FROM mss_event WHERE device_name = $1 LIMIT 1",
            &[device_name.into()],
        )
        .await?;
    Ok(!rows.is_empty())
}

pub async fn keep(
    db: &Db,
    device_name: &str,
    id: &str,
    name: &str,
    data: &str,
) -> Result<(), DbError> {
    db.execute(
        "INSERT INTO mss_event (id, device_name, name, data) VALUES ($1, $2, $3, $4)",
        &[id.into(), device_name.into(), name.into(), data.into()],
    )
    .await?;
    Ok(())
}

/// Claims the device's oldest kept event, unless a claim on it younger than `claim_ttl`
/// holds, so that the events reach MSS one at a time, in order
pub async fn claim_oldest(
    db: &Db,
    device_name: &str,
    claim_ttl: Duration,
) -> Result<Option<KeptEvent>, DbError> {
    let now = Utc::now();
    let mut transaction = db.begin_immediate().await?;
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

pub async fn release(db: &Db, sequence: i64) -> Result<(), DbError> {
    db.execute(
        "UPDATE mss_event SET claimed_at = $1 WHERE sequence = $2",
        &[Value::Time(None), sequence.into()],
    )
    .await?;
    Ok(())
}

pub async fn delete(db: &Db, sequence: i64) -> Result<(), DbError> {
    db.execute(
        "DELETE FROM mss_event WHERE sequence = $1",
        &[sequence.into()],
    )
    .await?;
    Ok(())
}
