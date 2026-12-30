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

//! Changes, told while someone looks.

use axum::http::{Method, StatusCode};
use futures_util::StreamExt;
use serde_json::{Value, json};
use std::time::Duration;

use crate::utils::browser::SharedCloud;

#[tokio::test]
async fn someone_who_looks_is_told_of_their_own_changes_only() {
    let shared = SharedCloud::start().await;
    let root = shared.sign_in("root").await;
    let ada = shared.sign_in("ada").await;
    let address = shared.cloud.serve().await;
    let watch = async |cookie: &str| {
        let request = reqwest::Client::new()
            .get(format!("http://{address}/api/v1/events"))
            .header("cookie", cookie);
        request.send().await.unwrap()
    };

    assert_eq!(watch("none").await.status(), StatusCode::UNAUTHORIZED);
    let mut of_ada = watch(&ada.cookie).await.bytes_stream();
    let mut of_root = watch(&root.cookie).await.bytes_stream();
    let new = json!({"title": "Hello", "body": "Ada", "emails": ["ada@example.com"]});
    root.change(Method::POST, "/api/v1/notices", &new).await;

    let heard = of_ada.next().await.unwrap().unwrap();
    let text = std::str::from_utf8(&heard).unwrap();
    let change: Value = serde_json::from_str(text.trim().strip_prefix("data: ").unwrap()).unwrap();
    assert_eq!(change, json!({"kind": "notice"}));
    let nothing = tokio::time::timeout(Duration::from_millis(200), of_root.next()).await;
    assert!(nothing.is_err(), "{nothing:?}");
}

#[tokio::test]
async fn nobody_holds_all_connections() {
    let shared = SharedCloud::start().await;
    let ada = shared.sign_in("ada").await;
    let eve = shared.sign_in("eve").await;
    let address = shared.cloud.serve().await;
    let client = reqwest::Client::new();
    let watch = async |cookie: &str| {
        let request = client.get(format!("http://{address}/api/v1/events"));
        request.header("cookie", cookie).send().await.unwrap()
    };
    let mut open = Vec::new();
    for _ in 0..20 {
        let answer = watch(&ada.cookie).await;
        assert_eq!(answer.status(), StatusCode::OK);
        open.push(answer);
    }

    assert_eq!(watch(&ada.cookie).await.status(), StatusCode::CONFLICT);
    assert_eq!(watch(&eve.cookie).await.status(), StatusCode::OK);
}
