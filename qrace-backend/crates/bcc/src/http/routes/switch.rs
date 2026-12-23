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

//! Switching the device off and on, which MSS is told of at once

use bcc_mss::{DeviceEvent, EventData, SwitchData};
use chrono::Utc;
use serde::Serialize;

use super::success;
use crate::http::device::Device;
use crate::http::middleware::auth::{check_online, mss_admin, mss_user};
use crate::http::reply::{ApiError, Reply, plain};
use crate::http::request::Request;

async fn tell_mss(device: &Device, data: EventData, error_prefix: &str) -> Result<(), ApiError> {
    let event = DeviceEvent::new(data);
    let json = event.to_json()?;
    device
        .mss
        .send_event_json(&event.id, &json, error_prefix, None)
        .await?;
    Ok(())
}

pub(super) async fn off(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    check_online(device).await?;
    device.db.switch_off(device.name()).await?;
    let data = EventData::SwitchedOff(SwitchData { date: Utc::now() });
    tell_mss(device, data, "error sending switch off data: ").await?;
    success(None)
}

pub(super) async fn on(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_admin(device, request).await?;
    device.db.switch_on(device.name()).await?;
    let data = EventData::SwitchedOn(SwitchData { date: Utc::now() });
    tell_mss(device, data, "error sending switch on data: ").await?;
    device.wake_heavy_worker();
    success(None)
}

#[derive(Serialize)]
struct Status {
    status: &'static str,
}

pub(super) async fn status(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_user(device, request).await?;
    let is_off = device.db.is_switched_off(device.name()).await?;
    plain(&Status {
        status: if is_off { "OFF" } else { "ON" },
    })
}
