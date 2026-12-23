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

//! Tests for the events kept for MSS until it can be reached, and for the claims on MSS's
//! nonces, as tests/test_mss_events.py and tests/test_mss_nonces.py

mod common;

use std::time::Duration;

use bcc_db::{Db, migrate};
use bcc_mss::{DeviceEvent, EventData, SwitchData, send_kept_mss_events, send_mss_event};
use common::mss::MockMss;

async fn database(folder: &tempfile::TempDir) -> Db {
    let db = Db::connect(&format!("sqlite:///{}/bcc.db", folder.path().display()))
        .await
        .unwrap();
    migrate(&db, None).await.unwrap();
    db
}

fn switched_on() -> DeviceEvent {
    DeviceEvent::new(EventData::SwitchedOn(SwitchData {
        date: chrono::Utc::now(),
    }))
}

#[tokio::test]
async fn an_event_mss_cannot_take_is_kept_until_it_can() {
    let folder = tempfile::tempdir().unwrap();
    let db = database(&folder).await;
    let mss = MockMss::start().await;
    let client = mss.client("private-bcc-key.pem");
    let event = switched_on();

    mss.set_unreachable(true).await;
    send_mss_event(&db, &client, &event).await.unwrap();
    let is_reached_while_down = send_kept_mss_events(&db, &client, None).await.unwrap();
    mss.set_unreachable(false).await;
    let is_reached = send_kept_mss_events(&db, &client, None).await.unwrap();

    assert_eq!((is_reached_while_down, is_reached), (false, true));
    assert_eq!(mss.sent_ids(), [event.id]);
    assert!(!db.is_any_event_kept("loke").await.unwrap());
}

#[tokio::test]
async fn an_event_waits_behind_the_kept_ones() {
    let folder = tempfile::tempdir().unwrap();
    let db = database(&folder).await;
    let mss = MockMss::start().await;
    let client = mss.client("private-bcc-key.pem");
    let events = [switched_on(), switched_on(), switched_on()];

    mss.set_unreachable(true).await;
    send_mss_event(&db, &client, &events[0]).await.unwrap();
    mss.set_unreachable(false).await;
    send_mss_event(&db, &client, &events[1]).await.unwrap();
    send_mss_event(&db, &client, &events[2]).await.unwrap();

    assert!(mss.sent_ids().is_empty());
    send_kept_mss_events(&db, &client, None).await.unwrap();
    assert_eq!(mss.sent_ids(), events.map(|event| event.id));
}

#[tokio::test]
async fn an_event_mss_refuses_is_dropped() {
    let folder = tempfile::tempdir().unwrap();
    let db = database(&folder).await;
    let mss = MockMss::start().await;
    mss.state.lock().unwrap().rejected_event_names = vec!["switched_on".to_owned()];

    send_mss_event(&db, &mss.client("private-bcc-key.pem"), &switched_on())
        .await
        .unwrap();

    assert!(!db.is_any_event_kept("loke").await.unwrap());
}

#[tokio::test]
async fn a_kept_event_another_sender_claimed_is_left_to_it_until_its_claim_lapses() {
    let folder = tempfile::tempdir().unwrap();
    let db = database(&folder).await;
    let mss = MockMss::start().await;
    let client = mss.client("private-bcc-key.pem");
    let event = switched_on();
    mss.set_unreachable(true).await;
    send_mss_event(&db, &client, &event).await.unwrap();
    mss.set_unreachable(false).await;
    db.claim_oldest_event("loke", Duration::from_secs(2))
        .await
        .unwrap()
        .unwrap();

    send_kept_mss_events(&db, &client, None).await.unwrap();
    let sent_while_claimed = mss.sent_ids();
    // past twice the client's response timeout
    tokio::time::sleep(Duration::from_millis(2100)).await;
    send_kept_mss_events(&db, &client, None).await.unwrap();

    assert!(sent_while_claimed.is_empty());
    assert_eq!(mss.sent_ids(), [event.id]);
}

#[tokio::test]
async fn a_nonce_is_claimed_once() {
    let folder = tempfile::tempdir().unwrap();
    let db = database(&folder).await;
    let ttl = Duration::from_secs(60);

    let claims = [
        db.claim_nonce("device", "nonce", ttl).await.unwrap(),
        db.claim_nonce("device", "nonce", ttl).await.unwrap(),
    ];

    assert_eq!(claims, [true, false]);
}

#[tokio::test]
async fn an_expired_nonce_is_swept_and_can_be_claimed_again() {
    let folder = tempfile::tempdir().unwrap();
    let db = database(&folder).await;
    let long = Duration::from_secs(60);
    db.claim_nonce("device", "expired", Duration::from_millis(1))
        .await
        .unwrap();
    db.claim_nonce("device", "current", long).await.unwrap();
    tokio::time::sleep(Duration::from_millis(10)).await;

    db.delete_expired_nonces().await.unwrap();
    let claims = [
        db.claim_nonce("device", "expired", long).await.unwrap(),
        db.claim_nonce("device", "current", long).await.unwrap(),
    ];

    assert_eq!(claims, [true, false]);
}

#[tokio::test]
async fn a_nonce_of_another_device_is_its_own() {
    let folder = tempfile::tempdir().unwrap();
    let db = database(&folder).await;
    let ttl = Duration::from_secs(60);

    let claims = [
        db.claim_nonce("device-a", "nonce", ttl).await.unwrap(),
        db.claim_nonce("device-b", "nonce", ttl).await.unwrap(),
    ];

    assert_eq!(claims, [true, true]);
}
