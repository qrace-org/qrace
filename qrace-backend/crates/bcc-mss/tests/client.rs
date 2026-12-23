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

//! Tests for the client that sends the device's events to MSS, as tests/test_mss_client.py

mod common;

use bcc_mss::{DeviceEvent, EventData, MssClient, MssError, SwitchData};
use common::mss::MockMss;
use serde_json::Value;

fn switched_on() -> DeviceEvent {
    DeviceEvent::new(EventData::SwitchedOn(SwitchData {
        date: chrono::Utc::now(),
    }))
}

async fn send(client: &MssClient, event: &DeviceEvent) -> Result<Value, MssError> {
    client
        .send_event_json(&event.id, &event.to_json().unwrap(), "", None)
        .await
}

#[tokio::test]
async fn an_event_is_sent_and_answered() {
    let mss = MockMss::start().await;
    let event = switched_on();

    let response = send(&mss.client("private-bcc-key.pem"), &event)
        .await
        .unwrap();

    assert_eq!(response["status"], "success");
    assert_eq!(mss.sent_ids(), [event.id]);
}

#[tokio::test]
async fn an_event_mss_rejects_is_an_error() {
    let mss = MockMss::start().await;
    mss.state.lock().unwrap().rejected_event_names = vec!["switched_on".to_owned()];

    let error = send(&mss.client("private-bcc-key.pem"), &switched_on())
        .await
        .unwrap_err();

    assert!(matches!(error, MssError::Rejected(detail) if detail.contains("rejected")));
}

#[tokio::test]
async fn an_event_mss_does_not_answer_times_out() {
    let mss = MockMss::start().await;
    mss.state.lock().unwrap().is_silent = true;

    let error = send(&mss.client("private-bcc-key.pem"), &switched_on())
        .await
        .unwrap_err();

    assert!(matches!(error, MssError::Timeout(text) if text.starts_with("timed out in ")));
}

#[tokio::test]
async fn an_event_whose_connection_dropped_before_its_reply_is_resent() {
    let mss = MockMss::start().await;
    mss.state.lock().unwrap().should_drop_next = true;
    let event = switched_on();

    let response = send(&mss.client("private-bcc-key.pem"), &event)
        .await
        .unwrap();

    assert_eq!(response["status"], "success");
    let state = mss.state.lock().unwrap();
    let sent: Vec<usize> = state.connections.iter().map(|c| c.events.len()).collect();
    assert_eq!(sent, [1, 1]);
}

#[tokio::test]
async fn an_open_connection_is_kept() {
    let mss = MockMss::start().await;
    let client = mss.client("private-bcc-key.pem");

    let connected = [
        client.ensure_connected().await,
        client.ensure_connected().await,
    ];

    assert_eq!(connected, [true, true]);
    assert_eq!(mss.state.lock().unwrap().connections.len(), 1);
}

#[tokio::test]
async fn a_connection_mss_dropped_is_reopened_once_mss_is_back() {
    let mss = MockMss::start().await;
    let client = mss.client("private-bcc-key.pem");

    client.ensure_connected().await;
    mss.set_unreachable(true).await;
    let is_connected_while_down = client.ensure_connected().await;
    mss.set_unreachable(false).await;
    let is_connected = client.ensure_connected().await;

    assert_eq!((is_connected_while_down, is_connected), (false, true));
    let state = mss.state.lock().unwrap();
    let open: Vec<bool> = state.connections.iter().map(|c| c.is_open).collect();
    assert_eq!(open, [false, true]);
}

#[tokio::test]
async fn a_connection_signed_with_another_key_is_refused() {
    let mss = MockMss::start().await;

    let error = send(&mss.client("mss_private_key.pem"), &switched_on())
        .await
        .unwrap_err();

    assert!(
        matches!(&error, MssError::Timeout(text) if text == "maximum connection attempts 3 exceeded"),
        "{error}"
    );
    assert!(mss.state.lock().unwrap().connections.is_empty());
}

#[tokio::test]
async fn messages_that_are_not_the_reply_are_skipped() {
    let mss = MockMss::start().await;
    mss.state.lock().unwrap().should_chatter = true;

    let response = send(&mss.client("private-bcc-key.pem"), &switched_on())
        .await
        .unwrap();

    assert_eq!(response["status"], "success");
}
