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

//! The WebSockets that backends open: those of a device's events, and its link.
//!
//! An event is `{"id": "<uuid>", "name": "<event>", "data": {…}}` in a text message, and is answered with
//! `{"id": "<its id>", "status": "success" | "error", "detail": "<reason>"}`. A backend sends an event again until it is
//! answered, so the same event may come twice.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::ws::{Message, WebSocket};
use axum::extract::{Path, State, WebSocketUpgrade};
use axum::http::HeaderMap;
use axum::response::Response;
use qrace_cloud_db::DbError;
use qrace_cloud_devices::{Calibration, DeviceError, Properties};
use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::Shared;
use crate::error::ApiError;

/// How long a backend may say nothing: it sends a ping every 20 seconds.
const MAX_SILENCE: Duration = Duration::from_secs(60);
/// The longest message on a link, where a body comes in pieces.
const MAX_LINK_MESSAGE: usize = 1024 * 1024;

#[derive(Debug, Deserialize)]
struct Event {
    id: String,
    name: String,
    data: Value,
}

#[derive(Debug, Serialize)]
struct Reply {
    id: String,
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

/// Takes the events of a device.
pub async fn take_events(
    State(shared): State<Arc<Shared>>,
    Path(device): Path<String>,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    check_backend(&shared, &device, &headers)?;
    Ok(upgrade.on_upgrade(async move |socket| {
        let reason = answer_events(&shared, &device, socket).await;
        tracing::debug!("a connection for the events of {device} ended: {reason}");
    }))
}

/// Keeps the link of a device.
pub async fn keep_link(
    State(shared): State<Arc<Shared>>,
    Path(device): Path<String>,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Result<Response, ApiError> {
    check_backend(&shared, &device, &headers)?;
    let upgrade = upgrade.max_message_size(MAX_LINK_MESSAGE);
    Ok(upgrade.on_upgrade(async move |socket| {
        tracing::info!("{device} has a link");
        note_online(&shared, &device).await;
        let reason = shared.links.keep(&device, socket).await;
        tracing::warn!("{device} lost its link: {reason}");
        note_online(&shared, &device).await;
    }))
}

fn check_backend(shared: &Shared, device: &str, headers: &HeaderMap) -> Result<(), ApiError> {
    if shared.handshakes.is_from(device, headers) {
        return Ok(());
    }
    tracing::warn!("a connection for {device:?} was refused: its backend did not sign it");
    Err(ApiError::Forbidden(
        "only the backend of the device may do that".to_owned(),
    ))
}

async fn note_online(shared: &Shared, device: &str) {
    if let Err(error) = shared.devices.note_online(device).await {
        tracing::error!("when {device} was online is not kept: {error}");
    }
}

/// Answers the events of a WebSocket until it ends, and gives why it did.
async fn answer_events(shared: &Shared, device: &str, mut socket: WebSocket) -> String {
    loop {
        let text = match tokio::time::timeout(MAX_SILENCE, socket.recv()).await {
            Err(_) => return "the backend is silent".to_owned(),
            Ok(None | Some(Ok(Message::Close(_)))) => return "the backend closed it".to_owned(),
            Ok(Some(Err(error))) => return error.to_string(),
            Ok(Some(Ok(Message::Text(text)))) => text,
            Ok(Some(Ok(_))) => continue,
        };
        let reply = match answer_event(shared, device, &text).await {
            Ok(reply) => reply,
            Err(error) => {
                // Without an answer, the backend keeps the event and sends it again.
                tracing::error!("an event of {device} is not kept: {error}");
                return "the cloud has a fault".to_owned();
            }
        };
        let reply = serde_json::to_string(&reply).expect("a reply is plain data");
        if let Err(error) = socket.send(Message::Text(reply.into())).await {
            return error.to_string();
        }
    }
}

/// Does what an event says. An event that makes no sense is refused, and does not come again.
async fn answer_event(shared: &Shared, device: &str, text: &str) -> Result<Reply, DbError> {
    let event: Event = match serde_json::from_str(text) {
        Ok(event) => event,
        Err(error) => return Ok(Reply::refuse("unknown".to_owned(), error.to_string())),
    };
    match handle_event(shared, device, &event).await {
        Ok(()) => Ok(Reply {
            id: event.id,
            status: "success",
            detail: None,
        }),
        Err(DeviceError::Database(error)) => Err(error),
        Err(error) => {
            tracing::warn!("{device}'s event {} is refused: {error}", event.name);
            Ok(Reply::refuse(event.id, error.to_string()))
        }
    }
}

async fn handle_event(shared: &Shared, device: &str, event: &Event) -> Result<(), DeviceError> {
    let devices = &shared.devices;
    match event.name.as_str() {
        "initialized" => {
            let properties: Properties = read_data(&event.data)?;
            check_name(device, &properties.name)?;
            devices.set_properties(&properties).await
        }
        "recalibrated" => {
            let calibration: Calibration = read_data(&event.data)?;
            check_name(device, &calibration.name)?;
            devices.set_calibration(&calibration).await
        }
        "switched_off" => devices.set_switched_off(device, true).await,
        "switched_on" => devices.set_switched_off(device, false).await,
        _ => Err(DeviceError::NotFound("event")),
    }
}

fn read_data<T: DeserializeOwned>(data: &Value) -> Result<T, DeviceError> {
    T::deserialize(data).map_err(|error| DeviceError::Unreadable(error.to_string()))
}

/// Refuses what a backend says of another's device.
fn check_name(device: &str, name: &str) -> Result<(), DeviceError> {
    if device == name {
        return Ok(());
    }
    Err(DeviceError::Unreadable(format!(
        "it is of {name:?}, not of {device:?}"
    )))
}

impl Reply {
    fn refuse(id: String, detail: String) -> Self {
        Self {
            id,
            status: "error",
            detail: Some(detail),
        }
    }
}
