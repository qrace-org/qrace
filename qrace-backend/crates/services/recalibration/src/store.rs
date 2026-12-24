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

//! The recalibrations of a device, done, under way or due

use bcc_db::sql::{Row, Value};
use bcc_db::{Db, DbError, ImmediateTransaction};
use chrono::{DateTime, TimeDelta, Utc};

#[derive(Debug, Clone, PartialEq)]
pub struct Recalibration {
    pub id: String,
    /// `scheduled`, `started`, `finished` or `failed`
    pub status: String,
    pub due_at: DateTime<Utc>,
    pub interval: Option<f64>,
    pub started_at: Option<DateTime<Utc>>,
    pub ended_at: Option<DateTime<Utc>>,
    pub error: Option<String>,
}

const SELECT: &str = "SELECT id, status, due_at, interval, started_at, ended_at, error \
                      FROM recalibration WHERE device_name = $1 AND";

fn recalibration(row: &Row) -> Result<Recalibration, DbError> {
    Ok(Recalibration {
        id: row.text(0)?,
        status: row.text(1)?,
        due_at: row.time(2)?,
        interval: row.opt_float(3)?,
        started_at: row.opt_time(4)?,
        ended_at: row.opt_time(5)?,
        error: row.opt_text(6)?,
    })
}

const UNSCHEDULE: &str =
    "DELETE FROM recalibration WHERE device_name = $1 AND status = 'scheduled'";
/// one under way schedules no next
const STOP_REPEATING: &str =
    "UPDATE recalibration SET interval = NULL WHERE device_name = $1 AND status = 'started'";

async fn first_recalibration(
    db: &Db,
    device_name: &str,
    clause: &str,
) -> Result<Option<Recalibration>, DbError> {
    let rows = db
        .fetch(&format!("{SELECT} {clause} LIMIT 1"), &[device_name.into()])
        .await?;
    rows.first().map(recalibration).transpose()
}

/// The one under way
pub async fn current(db: &Db, device_name: &str) -> Result<Option<Recalibration>, DbError> {
    first_recalibration(db, device_name, "status = 'started'").await
}

/// The one that ended last
pub async fn previous(db: &Db, device_name: &str) -> Result<Option<Recalibration>, DbError> {
    first_recalibration(
        db,
        device_name,
        "status IN ('finished', 'failed') ORDER BY ended_at DESC",
    )
    .await
}

/// The one due first
pub async fn next(db: &Db, device_name: &str) -> Result<Option<Recalibration>, DbError> {
    first_recalibration(db, device_name, "status = 'scheduled' ORDER BY due_at").await
}

/// Schedules the device's next recalibration in place of those scheduled
pub async fn schedule(
    db: &Db,
    device_name: &str,
    id: &str,
    due_at: DateTime<Utc>,
    interval: Option<f64>,
) -> Result<(), DbError> {
    let device: [Value; 1] = [device_name.into()];
    let mut transaction = db.begin_immediate().await?;
    transaction.execute(UNSCHEDULE, &device).await?;
    transaction.execute(STOP_REPEATING, &device).await?;
    insert_scheduled(&mut transaction, id, device_name, due_at, interval).await?;
    transaction.commit().await
}

async fn insert_scheduled(
    transaction: &mut ImmediateTransaction,
    id: &str,
    device_name: &str,
    due_at: DateTime<Utc>,
    interval: Option<f64>,
) -> Result<(), DbError> {
    transaction
        .execute(
            "INSERT INTO recalibration (id, device_name, status, due_at, interval) \
             VALUES ($1, $2, 'scheduled', $3, $4)",
            &[
                id.into(),
                device_name.into(),
                due_at.into(),
                interval.into(),
            ],
        )
        .await?;
    Ok(())
}

/// The time `seconds` after `time`, or `time` itself where that is no time
fn seconds_after(time: DateTime<Utc>, seconds: f64) -> DateTime<Utc> {
    let Some(delta) = TimeDelta::try_milliseconds((seconds * 1e3) as i64) else {
        return time;
    };
    time.checked_add_signed(delta).unwrap_or(time)
}

pub async fn stop(db: &Db, device_name: &str) -> Result<(), DbError> {
    let device: [Value; 1] = [device_name.into()];
    let mut transaction = db.begin_immediate().await?;
    transaction.execute(UNSCHEDULE, &device).await?;
    transaction.execute(STOP_REPEATING, &device).await?;
    transaction.commit().await
}

/// Starts the device's recalibration due first, if one is due, having scheduled the
/// next of one that repeats; gives its id
pub async fn claim_due(
    db: &Db,
    device_name: &str,
    next_id: &str,
    now: DateTime<Utc>,
) -> Result<Option<String>, DbError> {
    let mut transaction = db.begin_immediate().await?;
    let sql = format!(
        "SELECT id, interval FROM recalibration WHERE device_name = $1 \
         AND status = 'scheduled' AND due_at <= $2 ORDER BY due_at LIMIT 1{}",
        db.for_update()
    );
    let rows = transaction
        .fetch(&sql, &[device_name.into(), now.into()])
        .await?;
    let Some(row) = rows.first() else {
        return Ok(None);
    };
    let (id, interval) = (row.text(0)?, row.opt_float(1)?);
    transaction
        .execute(
            "UPDATE recalibration SET status = 'started', started_at = $1 WHERE id = $2",
            &[now.into(), (&id).into()],
        )
        .await?;
    // an interval of 0 is none
    if let Some(seconds) = interval
        && seconds != 0.0
    {
        let due_at = seconds_after(now, seconds);
        insert_scheduled(&mut transaction, next_id, device_name, due_at, interval).await?;
    }
    transaction.commit().await?;
    Ok(Some(id))
}

pub async fn end(
    db: &Db,
    id: &str,
    status: &str,
    error: Option<&str>,
    now: DateTime<Utc>,
) -> Result<(), DbError> {
    db.execute(
        "UPDATE recalibration SET status = $1, ended_at = $2, error = $3 WHERE id = $4",
        &[status.into(), now.into(), error.into(), id.into()],
    )
    .await?;
    Ok(())
}

/// Fails the device's recalibrations started and never ended; gives how many
pub async fn fail_started(
    db: &Db,
    device_name: &str,
    error: &str,
    now: DateTime<Utc>,
) -> Result<u64, DbError> {
    db.execute(
        "UPDATE recalibration SET status = 'failed', ended_at = $1, error = $2 \
         WHERE device_name = $3 AND status = 'started'",
        &[now.into(), error.into(), device_name.into()],
    )
    .await
}

/// Deletes the device's recalibrations that ended before the time, but the last ended
pub async fn delete_ended_before(
    db: &Db,
    device_name: &str,
    time: DateTime<Utc>,
) -> Result<(), DbError> {
    let last = db
        .fetch(
            "SELECT id FROM recalibration WHERE device_name = $1 \
             AND status IN ('finished', 'failed') ORDER BY ended_at DESC LIMIT 1",
            &[device_name.into()],
        )
        .await?;
    let Some(last) = last.first() else {
        return Ok(());
    };
    let last = last.text(0)?;
    db.execute(
        "DELETE FROM recalibration WHERE device_name = $1 \
         AND status IN ('finished', 'failed') AND ended_at <= $2 AND id != $3",
        &[device_name.into(), time.into(), (&last).into()],
    )
    .await?;
    Ok(())
}
