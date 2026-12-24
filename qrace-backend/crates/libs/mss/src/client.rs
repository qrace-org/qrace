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

//! The websocket client of a device's events

use std::time::Duration;

use bcc_config::DeviceSettings;
use bcc_config::pyjson::float_repr;
use futures_util::{SinkExt, StreamExt};
use serde_json::Value;
use tokio::sync::{Mutex, MutexGuard, mpsc};
use tokio::time::{Instant, MissedTickBehavior, timeout};
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::handshake::client::Request;
use tokio_tungstenite::tungstenite::http::HeaderValue;
use tokio_tungstenite::tungstenite::{Error as WsError, Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, client_async_tls};

use crate::PrivateKey;
use crate::proxy::{self, Proxies, Stream};

const PING_INTERVAL: Duration = Duration::from_secs(20);

/// Why MSS did not take an event
#[derive(Debug, thiserror::Error)]
pub enum MssError {
    #[error("{0}")]
    Rejected(String),
    #[error("{0}")]
    Timeout(String),
}

/// How the client waits and retries
#[derive(Debug, Clone)]
pub struct MssClientOptions {
    /// the seconds opening the websocket may take
    pub open_timeout: f64,
    /// the seconds an event may take to be answered, reconnections included
    pub response_timeout: f64,
    /// the most seconds between reconnections
    pub max_reconnection_delay: f64,
    /// the most times to reconnect; None for no limit
    pub max_reconnections: Option<i64>,
    /// the proxy settings; none for the environment's, read at each connection
    pub proxies: Option<Proxies>,
}

impl Default for MssClientOptions {
    fn default() -> Self {
        Self {
            open_timeout: 5.0,
            response_timeout: 120.0,
            max_reconnection_delay: 60.0,
            max_reconnections: None,
            proxies: None,
        }
    }
}

/// A client of a device's MSS, whose one connection sends one event at a time
pub struct MssClient {
    uri: String,
    device: String,
    private_key: PrivateKey,
    options: MssClientOptions,
    // the one connection, if open; its users take turns (`Mutex`, tokio's, as it is held
    // while waiting for MSS)
    state: Mutex<Option<Socket>>,
}

/// An open websocket, which a task of its own reads, so that MSS's pings are answered
/// while nothing is sent
struct Socket {
    frames: mpsc::Sender<String>,
    replies: mpsc::UnboundedReceiver<Vec<u8>>,
}

impl Socket {
    fn is_open(&self) -> bool {
        !self.frames.is_closed() && !self.replies.is_closed()
    }
}

/// Sends the websocket the frames to send, passes on MSS's messages and pings it, until the
/// connection ends
async fn run_socket(
    // `Box<dyn Stream>`: a plain TCP connection, or one through a proxy, with or without TLS
    stream: WebSocketStream<MaybeTlsStream<Box<dyn Stream>>>,
    mut frames: mpsc::Receiver<String>,
    replies: mpsc::UnboundedSender<Vec<u8>>,
) {
    let (mut sink, mut stream) = stream.split();
    let mut pings = tokio::time::interval_at(Instant::now() + PING_INTERVAL, PING_INTERVAL);
    pings.set_missed_tick_behavior(MissedTickBehavior::Delay);
    let mut is_awaiting_pong = false;
    loop {
        tokio::select! {
            frame = frames.recv() => {
                let Some(frame) = frame else {
                    let _ = sink.close().await;
                    return;
                };
                if sink.send(Message::text(frame)).await.is_err() {
                    return;
                }
            }
            message = stream.next() => match message {
                Some(Ok(Message::Text(text))) => {
                    let _ = replies.send(text.as_bytes().to_vec());
                }
                Some(Ok(Message::Binary(bytes))) => {
                    let _ = replies.send(bytes.to_vec());
                }
                Some(Ok(Message::Pong(_))) => is_awaiting_pong = false,
                Some(Ok(Message::Close(_))) => {
                    // answers the close, then ends
                    let _ = sink.flush().await;
                    return;
                }
                Some(Ok(_)) => {
                    let _ = sink.flush().await;
                }
                Some(Err(_)) | None => return,
            },
            _ = pings.tick() => {
                if is_awaiting_pong || sink.send(Message::Ping(Default::default())).await.is_err() {
                    return;
                }
                is_awaiting_pong = true;
            }
        }
    }
}

/// Why a connection could not be used
enum Failure {
    /// worth trying again
    Lost(String),
    TimedOut(String),
}

fn duration(seconds: f64) -> Duration {
    Duration::try_from_secs_f64(seconds.max(0.0)).unwrap_or(Duration::from_secs(u32::MAX.into()))
}

/// Gives up once the most connections have been tried
fn check_attempts_left(attempts: i64, max_attempts: Option<i64>) -> Result<(), String> {
    match max_attempts {
        Some(most) if attempts >= most => {
            Err(format!("maximum connection attempts {most} exceeded"))
        }
        _ => Ok(()),
    }
}

impl MssClient {
    pub fn new(
        uri: impl Into<String>,
        device: impl Into<String>,
        private_key: PrivateKey,
        options: MssClientOptions,
    ) -> Self {
        Self {
            uri: uri.into(),
            device: device.into(),
            private_key,
            options,
            state: Mutex::new(None),
        }
    }

    /// The client of the device of these settings, which signs its connection with the key
    pub fn from_settings(settings: &DeviceSettings, private_key: PrivateKey) -> Self {
        Self::new(
            &settings.mss_device_events_endpoint,
            &settings.default_prefix,
            private_key,
            MssClientOptions {
                open_timeout: settings.mss_connection_timeout,
                response_timeout: settings.mss_response_timeout,
                max_reconnection_delay: settings.mss_max_reconnection_delay,
                max_reconnections: Some(settings.mss_connection_max_attempts),
                proxies: None,
            },
        )
    }

    /// The name of the device whose events this client sends
    pub fn device(&self) -> &str {
        &self.device
    }

    /// The seconds an event may take to be answered, reconnections included
    pub fn response_timeout(&self) -> f64 {
        self.options.response_timeout
    }

    /// Takes the connection, for one user at a time
    pub(crate) async fn connection(&self) -> Connection<'_> {
        Connection {
            asked_at: Instant::now(),
            socket: self.state.lock().await,
            client: self,
        }
    }

    /// Opens a connection to MSS unless one is open, trying once: MSS counts the device
    /// online only while it has a connection, which nothing else reopens until the device
    /// has an event to send. Gives whether a connection is open.
    pub async fn ensure_connected(&self) -> bool {
        let mut socket = self.state.lock().await;
        if socket.as_ref().is_some_and(Socket::is_open) {
            return true;
        }
        *socket = self.connect().await.ok();
        socket.is_some()
    }

    /// Closes the connection to MSS
    pub async fn close(&self) {
        *self.state.lock().await = None;
    }

    /// Sends MSS an event already written as JSON, and waits for MSS's reply to it
    ///
    /// A connection lost before the reply is reopened, after a growing delay, and the
    /// event sent again on it, as the reply to it on the old one is lost with it
    pub async fn send_event_json(
        &self,
        event_id: &str,
        event_json: &str,
        error_prefix: &str,
        max_reconnections: Option<i64>,
    ) -> Result<Value, MssError> {
        self.connection()
            .await
            .send_event_json(event_id, event_json, error_prefix, max_reconnections)
            .await
    }

    /// Opens a websocket to MSS, and starts the task that runs it
    async fn connect(&self) -> Result<Socket, Failure> {
        let request = self.signed_request()?;
        let stream = self.handshake(request).await?;
        let (frames, frames_receiver) = mpsc::channel(1);
        let (replies_sender, replies) = mpsc::unbounded_channel();
        tokio::spawn(run_socket(stream, frames_receiver, replies_sender));
        Ok(Socket { frames, replies })
    }

    /// The request that opens the websocket, signed so that MSS knows which device it is
    fn signed_request(&self) -> Result<Request, Failure> {
        let request_id = uuid::Uuid::new_v4().to_string();
        let now = chrono::Utc::now().timestamp_micros() as f64 / 1e6;
        let timestamp = float_repr(now);
        let message = format!("{}-{request_id}-{timestamp}", self.device);
        let signature = self
            .private_key
            .sign(message.as_bytes())
            .map_err(|error| Failure::Lost(error.to_string()))?;
        let lost = |error: WsError| Failure::Lost(error.to_string());
        let mut request = self.uri.as_str().into_client_request().map_err(lost)?;
        for (name, value) in [
            ("x-request-id", &request_id),
            ("x-timestamp", &timestamp),
            ("x-signature", &signature),
            ("x-id", &self.device),
        ] {
            let value = HeaderValue::from_bytes(value.as_bytes())
                .map_err(|error| Failure::Lost(error.to_string()))?;
            request.headers_mut().insert(name, value);
        }
        Ok(request)
    }

    /// Connects, through a proxy if the environment gives one, and upgrades to a websocket,
    /// within the time opening may take
    async fn handshake(
        &self,
        request: Request,
    ) -> Result<WebSocketStream<MaybeTlsStream<Box<dyn Stream>>>, Failure> {
        let uri = request.uri();
        let is_secure = uri.scheme_str() == Some("wss");
        let (Some(host), Some(scheme)) = (uri.host(), uri.scheme_str()) else {
            return Err(Failure::Lost(format!("{} isn't a valid URI", self.uri)));
        };
        if !matches!(scheme, "ws" | "wss") {
            return Err(Failure::Lost(format!("{} isn't a valid URI", self.uri)));
        }
        let host = host.to_owned();
        let port = uri.port_u16().unwrap_or(if is_secure { 443 } else { 80 });
        let proxies = match &self.options.proxies {
            Some(proxies) => proxies.clone(),
            None => Proxies::from_environment(),
        };
        let handshake = async {
            let stream = proxy::connect(&proxies, &host, port, is_secure)
                .await
                .map_err(Failure::Lost)?;
            client_async_tls(request, stream)
                .await
                .map_err(|error| Failure::Lost(error.to_string()))
        };
        let (stream, _) = timeout(duration(self.options.open_timeout), handshake)
            .await
            .map_err(|_| {
                Failure::TimedOut("timed out while waiting for handshake response".to_owned())
            })??;
        Ok(stream)
    }
}

/// The client's connection, held by the one sending on it
// it holds the client's lock until dropped, so it cannot outlive the client (`'a`)
pub(crate) struct Connection<'a> {
    asked_at: Instant,
    socket: MutexGuard<'a, Option<Socket>>,
    client: &'a MssClient,
}

impl Connection<'_> {
    pub(crate) async fn send_event_json(
        &mut self,
        event_id: &str,
        event_json: &str,
        error_prefix: &str,
        max_reconnections: Option<i64>,
    ) -> Result<Value, MssError> {
        let options = &self.client.options;
        let response_timeout = duration(options.response_timeout);
        // counted from when the connection was asked for, so that what waits for others to
        // be sent does not wait on top of them
        let deadline = self.asked_at + response_timeout;
        self.asked_at = Instant::now();
        let reply = self
            .exchange(event_id, event_json, deadline, max_reconnections)
            .await
            .map_err(|error| MssError::Timeout(format!("{error_prefix}{error}")))?;
        if reply.get("status").and_then(Value::as_str) != Some("success") {
            let detail = match reply.get("detail") {
                None | Some(Value::Null) => "None".to_owned(),
                Some(Value::String(detail)) => detail.clone(),
                Some(other) => other.to_string(),
            };
            return Err(MssError::Rejected(format!("{error_prefix}{detail}")));
        }
        Ok(reply)
    }

    async fn exchange(
        &mut self,
        event_id: &str,
        event_json: &str,
        deadline: Instant,
        max_reconnections: Option<i64>,
    ) -> Result<Value, String> {
        let options = &self.client.options;
        let max_delay = options.max_reconnection_delay;
        let mut delay = max_delay.min(1.0);
        // the first connection, and each reconnection; none for no limit
        let max_reconnections = max_reconnections.or(options.max_reconnections);
        let max_attempts = max_reconnections.map(|most| most.saturating_add(1));
        let mut attempts = 0;
        loop {
            if Instant::now() > deadline {
                return Err(format!(
                    "response took longer than timeout {}s",
                    float_repr(options.response_timeout)
                ));
            }
            check_attempts_left(attempts, max_attempts)?;
            if self.socket.is_none() {
                attempts += 1;
            }
            match self.attempt(event_id, event_json, deadline).await {
                Ok(reply) => return Ok(reply),
                Err(Failure::TimedOut(error)) => return Err(error),
                Err(Failure::Lost(error)) => {
                    *self.socket = None;
                    check_attempts_left(attempts, max_attempts)?;
                    tracing::warn!("Connection lost ({error}). Reconnecting in {delay} seconds...");
                    tokio::time::sleep(duration(delay)).await;
                    delay = (delay * 2.0).min(max_delay);
                }
            }
        }
    }

    /// Sends the event on the connection, opening it if there is none, and waits for the
    /// reply, skipping the other messages
    async fn attempt(
        &mut self,
        event_id: &str,
        event_json: &str,
        deadline: Instant,
    ) -> Result<Value, Failure> {
        let socket = match &mut *self.socket {
            Some(socket) => socket,
            empty => empty.insert(self.client.connect().await?),
        };
        let lost = || Failure::Lost("the connection closed".to_owned());
        let left = deadline.saturating_duration_since(Instant::now());
        let timed_out = || Failure::TimedOut(format!("timed out in {:.1}s", left.as_secs_f64()));
        if !socket.is_open() {
            return Err(lost());
        }
        let exchange = async {
            socket
                .frames
                .send(event_json.to_owned())
                .await
                .map_err(|_| lost())?;
            loop {
                let bytes = socket.replies.recv().await.ok_or_else(lost)?;
                if let Ok(reply) = serde_json::from_slice::<Value>(&bytes)
                    && reply.get("id").and_then(Value::as_str) == Some(event_id)
                {
                    return Ok(reply);
                }
            }
        };
        timeout(left, exchange).await.map_err(|_| timed_out())?
    }
}
