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

use chrono::{DateTime, Utc};

use crate::sql::{Row, Value};
use crate::{Db, DbError};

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

impl Db {
    async fn first_recalibration(
        &self,
        device_name: &str,
        clause: &str,
    ) -> Result<Option<Recalibration>, DbError> {
        let rows = self
            .fetch(&format!("{SELECT} {clause} LIMIT 1"), &[device_name.into()])
            .await?;
        rows.first().map(recalibration).transpose()
    }

    /// The one under way
    pub async fn current_recalibration(
        &self,
        device_name: &str,
    ) -> Result<Option<Recalibration>, DbError> {
        self.first_recalibration(device_name, "status = 'started'")
            .await
    }

    /// The one that ended last
    pub async fn previous_recalibration(
        &self,
        device_name: &str,
    ) -> Result<Option<Recalibration>, DbError> {
        self.first_recalibration(
            device_name,
            "status IN ('finished', 'failed') ORDER BY ended_at DESC",
        )
        .await
    }

    /// The one due first
    pub async fn next_recalibration(
        &self,
        device_name: &str,
    ) -> Result<Option<Recalibration>, DbError> {
        self.first_recalibration(device_name, "status = 'scheduled' ORDER BY due_at")
            .await
    }

    /// Schedules the device's next recalibration in place of those scheduled
    pub async fn schedule_recalibration(
        &self,
        device_name: &str,
        id: &str,
        due_at: DateTime<Utc>,
        interval: Option<f64>,
    ) -> Result<(), DbError> {
        let device: [Value; 1] = [device_name.into()];
        let mut transaction = self.begin_immediate().await?;
        transaction.execute(UNSCHEDULE, &device).await?;
        transaction.execute(STOP_REPEATING, &device).await?;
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
        transaction.commit().await
    }

    pub async fn stop_recalibration(&self, device_name: &str) -> Result<(), DbError> {
        let device: [Value; 1] = [device_name.into()];
        let mut transaction = self.begin_immediate().await?;
        transaction.execute(UNSCHEDULE, &device).await?;
        transaction.execute(STOP_REPEATING, &device).await?;
        transaction.commit().await
    }
}
