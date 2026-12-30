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

//! The backend of the device `loke`, as a cloud sees it.

use std::net::SocketAddr;
use std::path::Path;

use chrono::Utc;
use futures_util::{SinkExt, StreamExt};
use qrace_cloud_devices::CloudKey;
use serde_json::{Value, json};
use tokio::net::TcpStream;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::{Error, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async};
use uuid::Uuid;

/// The settings of a cloud that knows the device.
pub const SETTINGS: &str = concat!(
    "server.private_key = \"",
    env!("CARGO_MANIFEST_DIR"),
    "/tests/api/fixtures/cloud-key.pem\"\n[[devices]]\nname = \"loke\"\npublic_key = \"",
    env!("CARGO_MANIFEST_DIR"),
    "/tests/api/fixtures/loke.pem\"\n"
);

/// A WebSocket that the backend has opened.
pub struct Socket(WebSocketStream<MaybeTlsStream<TcpStream>>);

impl Socket {
    /// Opens a WebSocket as the backend of a device does: `ws` for its events, or `links`.
    pub async fn open(cloud: SocketAddr, kind: &str, device: &str) -> Result<Self, Error> {
        // A key of a cloud signs as one of a backend does.
        let file = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/tests/api/fixtures/loke-key.pem"
        );
        let key = CloudKey::read_or_make(Path::new(file)).unwrap();
        let id = Uuid::new_v4().to_string();
        let timestamp = format!("{:.6}", Utc::now().timestamp_micros() as f64 / 1e6);
        let url = format!("ws://{cloud}/api/v1/devices/{kind}/{device}");
        let mut request = url.into_client_request()?;
        let signature = key.sign(&format!("{device}-{id}-{timestamp}"));
        for (name, value) in [
            ("x-id", device),
            ("x-request-id", &id),
            ("x-timestamp", &timestamp),
            ("x-signature", &signature),
        ] {
            request.headers_mut().insert(name, value.parse().unwrap());
        }
        Ok(Self(connect_async(request).await?.0))
    }

    /// Sends an event, and gives the reply.
    pub async fn tell(&mut self, name: &str, data: Value) -> Value {
        let id = Uuid::new_v4().to_string();
        let event = json!({"id": id, "name": name, "data": data});
        let reply = self.send(&event.to_string()).await;
        assert_eq!(reply["id"], id);
        reply
    }

    pub async fn send(&mut self, text: &str) -> Value {
        self.0.send(Message::text(text)).await.unwrap();
        loop {
            if let Message::Text(text) = self.0.next().await.unwrap().unwrap() {
                return serde_json::from_str(&text).unwrap();
            }
        }
    }

    pub async fn close(mut self) {
        self.0.close(None).await.unwrap();
    }
}

/// What the backend tells of its device when it starts.
pub fn describe_device(name: &str) -> Value {
    json!({
        "name": name,
        "version": "2027.1.0",
        "description": "A chip",
        "number_of_qubits": 2,
        "is_online": true,
        "is_simulator": true,
        "basis_gates": ["x", "cz"],
        "coupling_map": [[0, 1]],
        "coordinates": [[0, 0], [1, 0]],
        "coupling_dict": {"u0": ["q0", "q1"]},
        "characterized": true,
        "open_pulse": false,
        "meas_map": [[0, 1]],
        "last_online": null,
        "what_a_later_backend_tells": 7,
    })
}
