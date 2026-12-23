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

//! The API of the devices, and the server that serves it

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use axum::Router;
use axum::extract::{ConnectInfo, Request as HttpRequest, State};
use axum::http::{Method, StatusCode};
use axum::response::Response;
use bcc_circuits::CircuitPool;
use bcc_config::Devices;
use indexmap::IndexMap;

use crate::http::device::{Device, StartError};
use crate::http::middleware::cors::Cors;
use crate::http::openapi::Openapi;
use crate::http::reply::{ApiError, Reply};
use crate::http::request::{Request, percent_decode};
use crate::http::router::{self, Call, Matched};

/// Why the API could not be served
#[derive(Debug, thiserror::Error)]
pub enum ServeError {
    #[error(transparent)]
    Start(#[from] StartError),
    #[error("cannot serve on {0}: {1}")]
    Io(String, std::io::Error),
}

/// How the API is served
#[derive(Debug, Clone)]
pub struct ServeOptions {
    pub host: String,
    /// the port; none for the first device's
    pub port: Option<i64>,
    /// the proxies whose `x-forwarded-proto` is believed, separated by commas, or `*`
    pub forwarded_allow_ips: Option<String>,
}

/// The API of the devices, the first of which is the default
pub struct Api {
    devices: IndexMap<String, Device>,
    cors: Option<Cors>,
    forwarded_allow_ips: String,
    pub(crate) openapi: Openapi,
    /// the threads that read the circuits of uploads
    pub(crate) circuits: CircuitPool,
}

impl Api {
    /// Starts each of the devices
    pub async fn start(devices: &Devices) -> Result<Self, StartError> {
        let cors = Cors::new(
            devices
                .iter()
                .flat_map(|settings| settings.cors_origins.clone())
                .collect(),
        );
        let mut started = IndexMap::new();
        for settings in devices.iter() {
            let name = settings.default_prefix.clone();
            started.insert(name, Device::start(settings.clone()).await?);
        }
        let processors = std::thread::available_parallelism().map_or(1, usize::from);
        Ok(Self {
            devices: started,
            cors,
            forwarded_allow_ips: std::env::var("FORWARDED_ALLOW_IPS")
                .unwrap_or_else(|_| "127.0.0.1".to_owned()),
            openapi: Openapi::read(),
            circuits: CircuitPool::new(processors)
                .map_err(|error| StartError::Io("circuit threads".to_owned(), error))?,
        })
    }

    /// The routes of the API, as a service of every path
    pub fn router(self) -> Router {
        Router::new()
            .fallback(serve_request)
            .with_state(Arc::new(self))
    }

    /// The device the path names, the prefix that named it and the rest of the path
    fn route<'p>(&self, path: &'p str) -> Option<(&Device, String, &'p str)> {
        let segment = path
            .strip_prefix('/')
            .and_then(|path| path.split('/').next())
            .unwrap_or_default();
        match self.devices.get(segment) {
            Some(device) => {
                let prefix = format!("/{segment}");
                let rest = &path[prefix.len()..];
                Some((device, prefix, rest))
            }
            None => Some((self.devices.first()?.1, String::new(), path)),
        }
    }

    fn scheme(&self, request: &Request, client: Option<IpAddr>) -> &'static str {
        let is_trusted = self.forwarded_allow_ips.split(',').any(|trusted| {
            let trusted = trusted.trim();
            trusted == "*" || client.is_some_and(|client| trusted.parse() == Ok(client))
        });
        let forwarded = is_trusted
            .then(|| request.header("x-forwarded-proto"))
            .flatten();
        match forwarded.as_deref().map(str::trim) {
            Some("https" | "wss") => "https",
            _ => "http",
        }
    }

    /// The answer to a path no route has: a redirect to the path with its trailing slash
    /// added or removed, if a route has that
    fn not_found(
        &self,
        request: &Request,
        client: Option<IpAddr>,
        prefix: &str,
        rest: &str,
    ) -> Result<Reply, ApiError> {
        if rest != "/" {
            let path = if rest.ends_with('/') {
                request.path.trim_end_matches('/').to_owned()
            } else {
                format!("{}/", request.path)
            };
            let other = path.strip_prefix(prefix).unwrap_or(&path);
            if router::has_path(other) {
                let host = request.header("host").unwrap_or_default();
                let mut url = format!("{}://{host}{path}", self.scheme(request, client));
                if !request.query.is_empty() {
                    url = format!("{url}?{}", request.query);
                }
                return Ok(Reply::empty(StatusCode::TEMPORARY_REDIRECT)
                    .header("content-length", "0")
                    .header("location", quote(&url)));
            }
        }
        Err(ApiError::Status(
            StatusCode::NOT_FOUND,
            "Not Found".to_owned(),
        ))
    }

    async fn dispatch(&self, request: &Request, client: Option<IpAddr>) -> Result<Reply, ApiError> {
        let (device, prefix, rest) = self
            .route(&request.path)
            .ok_or_else(|| ApiError::Internal("no device is served".to_owned()))?;
        match router::find(&request.method, rest) {
            Matched::Route(route, parameter) => {
                let call = Call {
                    api: self,
                    device,
                    prefix: &prefix,
                    parameter,
                    request,
                };
                (route.handle)(&call).await
            }
            Matched::WrongMethod(allowed) => {
                let body = "{\"detail\":\"Method Not Allowed\"}".to_owned();
                Ok(Reply::json(StatusCode::METHOD_NOT_ALLOWED, body).header("allow", allowed))
            }
            Matched::None => self.not_found(request, client, &prefix, rest),
        }
    }

    /// Answers a request, with what the Python backend's middleware adds
    async fn answer(&self, request: Request, client: Option<IpAddr>) -> Response {
        let preflight = self.cors.as_ref().and_then(|cors| cors.preflight(&request));
        let outcome = match preflight {
            Some(reply) => Ok(reply),
            None => self.dispatch(&request, client).await,
        };
        let (mut reply, is_unhandled) = match outcome {
            Ok(reply) => {
                let is_preflight = request.method == Method::OPTIONS
                    && request.header("access-control-request-method").is_some()
                    && request.header("origin").is_some();
                match &self.cors {
                    Some(cors) if !is_preflight => (cors.apply(&request, reply), false),
                    _ => (reply, false),
                }
            }
            Err(error @ ApiError::Internal(_)) => (error.into_reply(), true),
            Err(error) => {
                let reply = error.into_reply();
                match &self.cors {
                    Some(cors) => (cors.apply(&request, reply), false),
                    None => (reply, false),
                }
            }
        };
        if !is_unhandled {
            let id = request
                .header("x-mss-request-id")
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            reply = reply.header("x-request-id", id);
        }
        reply.into_response()
    }
}

/// The URL with what a URL may not hold escaped
fn quote(url: &str) -> String {
    const SAFE: &[u8] = b"_.-~:/%#?=@[]!$&'()*+,;";
    url.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || SAFE.contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

async fn serve_request(State(api): State<Arc<Api>>, request: HttpRequest) -> Response {
    let client = request
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|info| info.0);
    let (parts, body) = request.into_parts();
    let line = format!("{} {} {:?}", parts.method, parts.uri, parts.version);
    // a task of its own, so that a client that goes away does not leave a request half done,
    // and one that panics is answered
    let task = tokio::spawn(async move {
        // the client gave up on the body, so nothing is to be done
        let body = axum::body::to_bytes(body, usize::MAX).await.ok()?;
        let request = Request {
            method: parts.method,
            path: percent_decode(parts.uri.path()),
            query: parts.uri.query().unwrap_or_default().to_owned(),
            headers: parts.headers,
            body,
        };
        Some(api.answer(request, client.map(|client| client.ip())).await)
    });
    let response = match task.await {
        Ok(Some(response)) => response,
        Ok(None) => Reply::empty(StatusCode::BAD_REQUEST).into_response(),
        Err(error) => ApiError::Internal(error.to_string())
            .into_reply()
            .into_response(),
    };
    let client = client.map_or_else(|| "-".to_owned(), |client| client.to_string());
    let status = response.status();
    // as uvicorn logs each request, whatever the log level
    tracing::info!(
        target: ACCESS_LOG,
        "{client} - \"{line}\" {} {}",
        status.as_u16(),
        status.canonical_reason().unwrap_or_default()
    );
    response
}

/// The target of the lines that log each request served
pub const ACCESS_LOG: &str = "uvicorn.access";

/// Resolves when the process is told to stop
async fn stop_signal() {
    use tokio::signal::unix::{SignalKind, signal};

    let terminate = signal(SignalKind::terminate());
    let interrupted = tokio::signal::ctrl_c();
    match terminate {
        Ok(mut terminate) => {
            tokio::select! {
                _ = terminate.recv() => {}
                _ = interrupted => {}
            }
        }
        Err(_) => {
            let _ = interrupted.await;
        }
    }
}

/// Starts the devices and serves their API until the process is told to stop
pub async fn serve(devices: &Devices, options: &ServeOptions) -> Result<(), ServeError> {
    let mut api = Api::start(devices).await?;
    if let Some(trusted) = &options.forwarded_allow_ips {
        api.forwarded_allow_ips.clone_from(trusted);
    }
    let port = options.port.unwrap_or(devices.default_device().port);
    let address = format!("{}:{port}", options.host);
    let failed = |error| ServeError::Io(address.clone(), error);
    let port = u16::try_from(port)
        .map_err(|_| failed(std::io::Error::other("the port is out of range")))?;
    let listener = tokio::net::TcpListener::bind((options.host.as_str(), port))
        .await
        .map_err(failed)?;
    tracing::info!("starting app at {}", bcc_config::datetime::utc_now_str());
    tracing::info!("serving on http://{address}");
    let service = api
        .router()
        .into_make_service_with_connect_info::<SocketAddr>();
    axum::serve(listener, service)
        .with_graceful_shutdown(stop_signal())
        .await
        .map_err(failed)
}
