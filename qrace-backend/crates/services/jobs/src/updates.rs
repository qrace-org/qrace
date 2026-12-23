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

//! What MSS is told of the jobs: each change it should see

use bcc_config::pyjson::to_model_json;
use bcc_db::{Db, DbError, SqlError};
use bcc_mss::{DeviceEvent, EventData, MssClient, send_mss_event};
use serde_json::value::RawValue;

use crate::Job;

/// Sends MSS the job, or keeps it for MSS until MSS can be reached
pub async fn send(db: &Db, mss: &MssClient, job: &Job) -> Result<(), DbError> {
    let encoding = |error: serde_json::Error| DbError::Sql(SqlError::Encode(Box::new(error)));
    let json = RawValue::from_string(to_model_json(job).map_err(encoding)?).map_err(encoding)?;
    let event = DeviceEvent::new(EventData::JobUpdated(json));
    send_mss_event(db, mss, &event).await
}
