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

//! The dispatcher's reads and writes: which waiting job a worker claims, which jobs have
//! outlived their stage, and the recalibrations that are due

use chrono::{DateTime, TimeDelta, Utc};

use crate::job::{Job, Stage};
use crate::sql::{Row, Value};
use crate::{Booking, Db, DbError, ImmediateTransaction};

/// The statuses of a job that has ended
const ENDED: &str = "('failed', 'successful', 'cancelled')";

/// A job a worker has claimed
#[derive(Debug, Clone)]
pub struct ClaimedJob {
    pub job: Job,
    /// the file of the raw results, once the job has executed
    pub results_file: Option<String>,
}

/// What a claim of a job to execute is made with
#[derive(Debug, Clone, Copy)]
pub struct ExecutionClaim {
    pub now: DateTime<Utc>,
    /// how long a booker may leave their booking unused before others' jobs run in it
    pub max_idle: TimeDelta,
}

/// The stage a worker moves a job of the queue's stage to
fn claimed_stage(queue: Stage) -> Option<Stage> {
    match queue {
        Stage::PreProcQ => Some(Stage::PreProcW),
        Stage::ExecQ => Some(Stage::ExecW),
        Stage::PstProcQ => Some(Stage::PstProcW),
        _ => None,
    }
}

const CLAIM_COLUMNS: &str = "SELECT job_id, data, results_file FROM job";

/// The waiting jobs of a device at a stage, oldest first, with more conditions
fn waiting_query(more: &str) -> String {
    format!(
        "{CLAIM_COLUMNS} WHERE device_name = $1 AND stage = $2 AND status NOT IN {ENDED}{more} \
         ORDER BY created_at LIMIT 1"
    )
}

impl Db {
    /// Locks the row a claim takes, which PostgreSQL needs beside the immediate
    /// transaction, whose lock only other claims take
    fn for_update(&self) -> &'static str {
        match self {
            Self::Sqlite(_) => "",
            Self::Postgres(_) => " FOR UPDATE SKIP LOCKED",
        }
    }

    /// Claims the device's oldest job waiting at the queue's stage, moving it on to the
    /// stage's worker, in one transaction no other claim can interleave
    pub async fn claim_oldest_job(
        &self,
        device_name: &str,
        queue: Stage,
        now: DateTime<Utc>,
    ) -> Result<Option<ClaimedJob>, DbError> {
        let mut transaction = self.begin_immediate().await?;
        let sql = waiting_query("") + self.for_update();
        let values = [device_name.into(), queue.name().into()];
        let rows = transaction.fetch(&sql, &values).await?;
        self.claim(transaction, device_name, queue, now, rows).await
    }

    /// Claims the device's job the bookings let execute now: the booker's oldest that fits
    /// what is left of their booking, or, once they are idle, or outside bookings, the
    /// oldest of anyone's that ends before the next booking
    pub async fn claim_next_execution(
        &self,
        device_name: &str,
        claim: ExecutionClaim,
    ) -> Result<Option<ClaimedJob>, DbError> {
        let ExecutionClaim { now, max_idle } = claim;
        let queue = Stage::ExecQ;
        let next = self.next_booking(device_name, now).await?;
        let active = self.active_booking(device_name, now).await?;
        // before the transaction, as it reads through a connection of its own
        let booker_active_at = match &active {
            Some(booking) => Some(self.booker_active_at(device_name, booking, now).await?),
            None => None,
        };
        let seconds_until =
            |time: DateTime<Utc>| (time - now).num_microseconds().unwrap_or(i64::MAX) as f64 / 1e6;
        let base = [device_name.into(), queue.name().into()];
        let mut transaction = self.begin_immediate().await?;
        if let (Some(booking), Some(active_at)) = (&active, booker_active_at) {
            let sql = waiting_query(
                " AND user_id = $3 AND is_booking_excluded = $4 AND estimated_duration <= $5",
            ) + self.for_update();
            let mut values = base.to_vec();
            values.extend([
                booking.user_id.as_deref().into(),
                false.into(),
                seconds_until(booking.end_utc).into(),
            ]);
            let rows = transaction.fetch(&sql, &values).await?;
            if !rows.is_empty() {
                return self.claim(transaction, device_name, queue, now, rows).await;
            }
            if now - active_at < max_idle {
                return Ok(None);
            }
        }
        let mut values = base.to_vec();
        let more = match &next {
            Some(booking) => {
                values.push(seconds_until(booking.start_utc).into());
                " AND estimated_duration <= $3"
            }
            None => "",
        };
        let sql = waiting_query(more) + self.for_update();
        let rows = transaction.fetch(&sql, &values).await?;
        self.claim(transaction, device_name, queue, now, rows).await
    }

    async fn claim(
        &self,
        mut transaction: ImmediateTransaction,
        device_name: &str,
        queue: Stage,
        now: DateTime<Utc>,
        rows: Vec<Row>,
    ) -> Result<Option<ClaimedJob>, DbError> {
        let (Some(row), Some(stage)) = (rows.first(), claimed_stage(queue)) else {
            return Ok(None);
        };
        let job_id = row.text(0)?;
        let job = read_job(&row.text(1)?)?;
        let results_file = row.opt_text(2)?;
        transaction
            .execute(
                "UPDATE job SET stage = $1, claimed_at = $2 \
                 WHERE device_name = $3 AND job_id = $4",
                &[
                    stage.name().into(),
                    now.into(),
                    device_name.into(),
                    (&job_id).into(),
                ],
            )
            .await?;
        transaction.commit().await?;
        Ok(Some(ClaimedJob { job, results_file }))
    }

    /// The device's booking that now is within, ends included
    pub async fn active_booking(
        &self,
        device_name: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Booking>, DbError> {
        let rows = self
            .fetch(
                "SELECT id, device_name, user_id, start_utc, end_utc, total_duration \
                 FROM booking WHERE device_name = $1 AND start_utc <= $2 AND end_utc >= $2 \
                 LIMIT 1",
                &[device_name.into(), now.into()],
            )
            .await?;
        rows.first().map(crate::bookings::booking).transpose()
    }

    /// The device's earliest booking that has not started
    pub async fn next_booking(
        &self,
        device_name: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<Booking>, DbError> {
        let rows = self
            .fetch(
                "SELECT id, device_name, user_id, start_utc, end_utc, total_duration \
                 FROM booking WHERE device_name = $1 AND start_utc >= $2 \
                 ORDER BY start_utc LIMIT 1",
                &[device_name.into(), now.into()],
            )
            .await?;
        rows.first().map(crate::bookings::booking).transpose()
    }

    /// When the booker last had a job executing, or else when their booking started
    pub async fn booker_active_at(
        &self,
        device_name: &str,
        booking: &Booking,
        now: DateTime<Utc>,
    ) -> Result<DateTime<Utc>, DbError> {
        let rows = self
            .fetch(
                "SELECT stage, status, executed_at, updated_at FROM job \
                 WHERE device_name = $1 AND user_id = $2 \
                 AND (stage = 'EXEC_W' OR executed_at >= $3)",
                &[
                    device_name.into(),
                    booking.user_id.as_deref().into(),
                    booking.start_utc.into(),
                ],
            )
            .await?;
        let mut active_at = booking.start_utc;
        for row in &rows {
            let status = row.text(1)?;
            if row.text(0)? == "EXEC_W"
                && !["failed", "successful", "cancelled"].contains(&status.as_str())
            {
                return Ok(now);
            }
            // an execution that failed or was cancelled stays at its stage, ended when
            // last written
            let ended_at = match row.opt_time(2)? {
                Some(time) => time,
                None => row.time(3)?,
            };
            active_at = active_at.max(ended_at);
        }
        Ok(active_at)
    }

    pub async fn has_waiting_job(&self, device_name: &str, queue: Stage) -> Result<bool, DbError> {
        let rows = self
            .fetch(
                &waiting_query(""),
                &[device_name.into(), queue.name().into()],
            )
            .await?;
        Ok(!rows.is_empty())
    }

    /// The device's jobs waiting at the queue's stage, oldest first
    pub async fn waiting_job_ids(
        &self,
        device_name: &str,
        queue: Stage,
    ) -> Result<Vec<String>, DbError> {
        let sql = format!(
            "SELECT job_id FROM job WHERE device_name = $1 AND stage = $2 \
             AND status NOT IN {ENDED} ORDER BY created_at"
        );
        let rows = self
            .fetch(&sql, &[device_name.into(), queue.name().into()])
            .await?;
        rows.iter().map(|row| row.text(0)).collect()
    }

    /// Puts a job waiting at a queue's stage back to an earlier stage's queue, without
    /// writing when it was last updated, so that it keeps its place
    pub async fn move_waiting_job(
        &self,
        device_name: &str,
        job_id: &str,
        from: Stage,
        to: Stage,
    ) -> Result<bool, DbError> {
        let mut transaction = self.begin_immediate().await?;
        let rows = transaction
            .fetch(
                "SELECT job_id, data, results_file FROM job \
                 WHERE device_name = $1 AND job_id = $2 AND stage = $3",
                &[device_name.into(), job_id.into(), from.name().into()],
            )
            .await?;
        let Some(row) = rows.first() else {
            return Ok(false);
        };
        let mut job = read_job(&row.text(1)?)?;
        job.stage = to;
        let data = bcc_config::pyjson::to_model_json(&job)
            .map_err(|error| DbError::Sql(sqlx::Error::Encode(Box::new(error))))?;
        transaction
            .execute(
                "UPDATE job SET stage = $1, data = $2 WHERE device_name = $3 AND job_id = $4",
                &[
                    to.name().into(),
                    (&data).into(),
                    device_name.into(),
                    job_id.into(),
                ],
            )
            .await?;
        transaction.commit().await?;
        Ok(true)
    }

    /// Whether the job, a booker's, was asked to wait for the time outside bookings
    pub async fn is_booking_excluded(
        &self,
        device_name: &str,
        job_id: &str,
    ) -> Result<bool, DbError> {
        let rows = self
            .fetch(
                "SELECT is_booking_excluded FROM job WHERE device_name = $1 AND job_id = $2",
                &[device_name.into(), job_id.into()],
            )
            .await?;
        rows.first().map_or(Ok(false), |row| row.bool(0))
    }

    /// Records when the job's execution ended and the file of its results; false if the
    /// device has no such job
    pub async fn set_executed(
        &self,
        device_name: &str,
        job_id: &str,
        now: DateTime<Utc>,
        results_file: &str,
    ) -> Result<bool, DbError> {
        let changed = self
            .execute(
                "UPDATE job SET executed_at = $1, results_file = $2 \
                 WHERE device_name = $3 AND job_id = $4",
                &[
                    now.into(),
                    results_file.into(),
                    device_name.into(),
                    job_id.into(),
                ],
            )
            .await?;
        Ok(changed > 0)
    }

    /// The device's jobs that have not ended and were claimed for a stage before its cutoff
    pub async fn overdue_job_ids(
        &self,
        device_name: &str,
        cutoffs: &[(Stage, DateTime<Utc>)],
    ) -> Result<Vec<String>, DbError> {
        if cutoffs.is_empty() {
            return Ok(Vec::new());
        }
        let mut values: Vec<Value> = vec![device_name.into()];
        let conditions: Vec<String> = cutoffs
            .iter()
            .map(|(stage, cutoff)| {
                values.push(stage.name().into());
                values.push((*cutoff).into());
                format!(
                    "(stage = ${} AND claimed_at < ${})",
                    values.len() - 1,
                    values.len()
                )
            })
            .collect();
        let sql = format!(
            "SELECT job_id FROM job WHERE device_name = $1 AND status NOT IN {ENDED} AND ({})",
            conditions.join(" OR ")
        );
        let rows = self.fetch(&sql, &values).await?;
        rows.iter().map(|row| row.text(0)).collect()
    }

    /// The device's preprocessed jobs not written since the cutoff, waiting to execute
    pub async fn jobs_queued_since_before(
        &self,
        device_name: &str,
        cutoff: DateTime<Utc>,
    ) -> Result<Vec<String>, DbError> {
        let sql = format!(
            "SELECT job_id FROM job WHERE device_name = $1 AND stage = 'EXEC_Q' \
             AND status NOT IN {ENDED} AND updated_at < $2"
        );
        let rows = self
            .fetch(&sql, &[device_name.into(), cutoff.into()])
            .await?;
        rows.iter().map(|row| row.text(0)).collect()
    }

    /// Starts the device's recalibration due first, if one is due, having scheduled the
    /// next of one that repeats; gives its id
    pub async fn claim_due_recalibration(
        &self,
        device_name: &str,
        next_id: &str,
        now: DateTime<Utc>,
    ) -> Result<Option<String>, DbError> {
        let mut transaction = self.begin_immediate().await?;
        let sql = format!(
            "SELECT id, interval FROM recalibration WHERE device_name = $1 \
             AND status = 'scheduled' AND due_at <= $2 ORDER BY due_at LIMIT 1{}",
            self.for_update()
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
        if let Some(seconds) = interval.filter(|seconds| *seconds != 0.0) {
            let due_at = TimeDelta::try_milliseconds((seconds * 1e3) as i64)
                .and_then(|delta| now.checked_add_signed(delta))
                .unwrap_or(now);
            transaction
                .execute(
                    "INSERT INTO recalibration (id, device_name, status, due_at, interval) \
                     VALUES ($1, $2, 'scheduled', $3, $4)",
                    &[
                        next_id.into(),
                        device_name.into(),
                        due_at.into(),
                        interval.into(),
                    ],
                )
                .await?;
        }
        transaction.commit().await?;
        Ok(Some(id))
    }

    pub async fn end_recalibration(
        &self,
        id: &str,
        status: &str,
        error: Option<&str>,
        now: DateTime<Utc>,
    ) -> Result<(), DbError> {
        self.execute(
            "UPDATE recalibration SET status = $1, ended_at = $2, error = $3 WHERE id = $4",
            &[status.into(), now.into(), error.into(), id.into()],
        )
        .await?;
        Ok(())
    }

    /// Fails the device's recalibrations started and never ended; gives how many
    pub async fn fail_started_recalibrations(
        &self,
        device_name: &str,
        error: &str,
        now: DateTime<Utc>,
    ) -> Result<u64, DbError> {
        self.execute(
            "UPDATE recalibration SET status = 'failed', ended_at = $1, error = $2 \
             WHERE device_name = $3 AND status = 'started'",
            &[now.into(), error.into(), device_name.into()],
        )
        .await
    }

    /// Deletes the device's recalibrations that ended before the time, but the last ended
    pub async fn delete_recalibrations_ended_before(
        &self,
        device_name: &str,
        time: DateTime<Utc>,
    ) -> Result<(), DbError> {
        let last = self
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
        self.execute(
            "DELETE FROM recalibration WHERE device_name = $1 \
             AND status IN ('finished', 'failed') AND ended_at <= $2 AND id != $3",
            &[device_name.into(), time.into(), (&last).into()],
        )
        .await?;
        Ok(())
    }
}

fn read_job(data: &str) -> Result<Job, DbError> {
    serde_json::from_str(data).map_err(|error| DbError::Sql(sqlx::Error::Decode(Box::new(error))))
}
