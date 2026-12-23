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

//! The API's root, which says who it is, and its health

use crate::http::device::Device;
use crate::http::middleware::auth::mss_user;
use crate::http::reply::{ApiError, Reply, plain};
use crate::http::request::Request;
use crate::http::router::{Route, routes};

pub(super) const ROUTES: &[Route] = routes![
    GET "/" => welcome(device, request),
    GET "/health" => health(),
];

#[derive(serde::Serialize)]
struct Message {
    message: &'static str,
}

#[derive(serde::Serialize)]
struct Health {
    status: &'static str,
}

async fn welcome(device: &Device, request: &Request) -> Result<Reply, ApiError> {
    mss_user(device, request).await?;
    plain(&Message {
        message: "Welcome to BCC machine",
    })
}

async fn health() -> Result<Reply, ApiError> {
    plain(&Health { status: "ok" })
}
