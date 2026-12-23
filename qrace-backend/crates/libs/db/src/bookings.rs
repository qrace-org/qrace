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

//! Each device's bookings

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::sql::{Row, Value, page};
use crate::{Db, DbError, ImmediateTransaction};

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Booking {
    pub id: String,
    pub device_name: String,
    pub user_id: Option<String>,
    #[serde(serialize_with = "serialize_time")]
    pub start_utc: DateTime<Utc>,
    #[serde(serialize_with = "serialize_time")]
    pub end_utc: DateTime<Utc>,
    pub total_duration: f64,
}

fn serialize_time<S: serde::Serializer>(
    time: &DateTime<Utc>,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(&bcc_config::datetime::format_utc(*time))
}

/// A column that bookings can be sorted by
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BookingColumn {
    Id,
    DeviceName,
    UserId,
    StartUtc,
    EndUtc,
    TotalDuration,
}

impl BookingColumn {
    /// The column of the name, if the bookings have one
    pub fn from_name(name: &str) -> Option<Self> {
        match name {
            "id" => Some(Self::Id),
            "device_name" => Some(Self::DeviceName),
            "user_id" => Some(Self::UserId),
            "start_utc" => Some(Self::StartUtc),
            "end_utc" => Some(Self::EndUtc),
            "total_duration" => Some(Self::TotalDuration),
            _ => None,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::DeviceName => "device_name",
            Self::UserId => "user_id",
            Self::StartUtc => "start_utc",
            Self::EndUtc => "end_utc",
            Self::TotalDuration => "total_duration",
        }
    }
}

/// Which of a device's bookings to list, and how
#[derive(Debug, Clone, Default)]
pub struct BookingQuery {
    /// those starting at or after
    pub min_start_utc: Option<DateTime<Utc>>,
    /// those starting at or before
    pub max_start_utc: Option<DateTime<Utc>>,
    pub user_id: Option<String>,
    pub skip: i64,
    pub limit: Option<i64>,
    /// the columns to sort by, each with whether it is descending
    pub sort: Vec<(BookingColumn, bool)>,
}

const BOOKING: &str =
    "SELECT id, device_name, user_id, start_utc, end_utc, total_duration FROM booking";

pub(crate) fn booking(row: &Row) -> Result<Booking, DbError> {
    Ok(Booking {
        id: row.text(0)?,
        device_name: row.text(1)?,
        user_id: row.opt_text(2)?,
        start_utc: row.time(3)?,
        end_utc: row.time(4)?,
        total_duration: row.float(5)?,
    })
}

impl Db {
    pub async fn get_booking(
        &self,
        device_name: &str,
        id: &str,
    ) -> Result<Option<Booking>, DbError> {
        let rows = self
            .fetch(
                &format!("{BOOKING} WHERE device_name = $1 AND id = $2"),
                &[device_name.into(), id.into()],
            )
            .await?;
        rows.first().map(booking).transpose()
    }

    pub async fn delete_booking(&self, device_name: &str, id: &str) -> Result<(), DbError> {
        self.execute(
            "DELETE FROM booking WHERE device_name = $1 AND id = $2",
            &[device_name.into(), id.into()],
        )
        .await?;
        Ok(())
    }

    pub async fn list_bookings(
        &self,
        device_name: &str,
        query: &BookingQuery,
    ) -> Result<Vec<Booking>, DbError> {
        let mut sql = format!("{BOOKING} WHERE device_name = $1");
        let mut values = vec![Value::from(device_name)];
        let mut filter = |condition: &str, value: Value, sql: &mut String| {
            values.push(value);
            *sql += &format!(" AND {condition} ${}", values.len());
        };
        if let Some(time) = query.min_start_utc {
            filter("start_utc >=", time.into(), &mut sql);
        }
        if let Some(time) = query.max_start_utc {
            filter("start_utc <=", time.into(), &mut sql);
        }
        if let Some(user_id) = &query.user_id {
            filter("user_id =", user_id.into(), &mut sql);
        }
        if !query.sort.is_empty() {
            let columns: Vec<String> = query
                .sort
                .iter()
                .map(|(column, is_descending)| {
                    let order = if *is_descending { " DESC" } else { "" };
                    format!("{}{order}", column.name())
                })
                .collect();
            sql += &format!(" ORDER BY {}", columns.join(", "));
        }
        sql += &page(self, query.skip, query.limit, &mut values);
        let rows = self.fetch(&sql, &values).await?;
        rows.iter().map(booking).collect()
    }
}

impl ImmediateTransaction {
    /// The device's bookings that overlap the period, of the user if one is given
    pub async fn overlapping_bookings(
        &mut self,
        device_name: &str,
        start: DateTime<Utc>,
        end: DateTime<Utc>,
        user_id: Option<&str>,
    ) -> Result<Vec<Booking>, DbError> {
        let mut sql =
            format!("{BOOKING} WHERE device_name = $1 AND start_utc < $2 AND end_utc > $3");
        let mut values = vec![Value::from(device_name), end.into(), start.into()];
        if let Some(user_id) = user_id {
            values.push(user_id.into());
            sql += " AND user_id = $4";
        }
        let rows = self.fetch(&sql, &values).await?;
        rows.iter().map(booking).collect()
    }

    pub async fn insert_booking(&mut self, booking: &Booking) -> Result<(), DbError> {
        self.execute(
            "INSERT INTO booking (id, device_name, user_id, start_utc, end_utc, \
             total_duration) VALUES ($1, $2, $3, $4, $5, $6)",
            &[
                (&booking.id).into(),
                (&booking.device_name).into(),
                booking.user_id.as_deref().into(),
                booking.start_utc.into(),
                booking.end_utc.into(),
                booking.total_duration.into(),
            ],
        )
        .await?;
        Ok(())
    }
}
