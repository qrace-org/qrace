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

//! The API's routes, matched in the order the Python backend declares them

mod bookings;
mod devices;
mod docs;
mod jobs;
mod logfiles;
mod recalibration;
mod switch;
mod users;

use axum::http::Method;

use crate::http::device::Device;
use crate::http::middleware::auth;
use crate::http::reply::{ApiError, Reply, plain};
use crate::http::request::Request;
use crate::http::server::Api;

/// A route: its method, and its path, a segment of `*` being a parameter
struct Route {
    method: Method,
    path: &'static str,
    name: Name,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Name {
    Openapi,
    Docs,
    DocsRedirect,
    Redoc,
    Root,
    Health,
    Logfile,
    StaticProperties,
    DynamicProperties,
    ViewProfile,
    DeleteProfile,
    Token,
    CreateUser,
    RemoveUser,
    ViewUsers,
    CreateBooking,
    CancelBooking,
    ViewBookings,
    BookingsConfig,
    SubmitJob,
    ViewJob,
    CancelJob,
    RemoveJob,
    ViewJobs,
    InitRecalibration,
    RecalibrationInfo,
    CancelRecalibration,
    SwitchOff,
    SwitchOn,
    SwitchStatus,
}

const fn get(path: &'static str, name: Name) -> Route {
    Route {
        method: Method::GET,
        path,
        name,
    }
}

const fn post(path: &'static str, name: Name) -> Route {
    Route {
        method: Method::POST,
        path,
        name,
    }
}

const fn delete(path: &'static str, name: Name) -> Route {
    Route {
        method: Method::DELETE,
        path,
        name,
    }
}

const ROUTES: &[Route] = &[
    get("/openapi.json", Name::Openapi),
    get("/docs", Name::Docs),
    get("/docs/oauth2-redirect", Name::DocsRedirect),
    get("/redoc", Name::Redoc),
    get("/", Name::Root),
    get("/health", Name::Health),
    get("/logfiles/*", Name::Logfile),
    get("/static-properties", Name::StaticProperties),
    get("/dynamic-properties", Name::DynamicProperties),
    get("/me", Name::ViewProfile),
    delete("/me", Name::DeleteProfile),
    post("/token", Name::Token),
    post("/users", Name::CreateUser),
    delete("/users/*", Name::RemoveUser),
    get("/users", Name::ViewUsers),
    post("/bookings", Name::CreateBooking),
    post("/bookings/*/cancel", Name::CancelBooking),
    get("/bookings", Name::ViewBookings),
    get("/bookings/config", Name::BookingsConfig),
    post("/jobs", Name::SubmitJob),
    get("/jobs/*", Name::ViewJob),
    post("/jobs/*/cancel", Name::CancelJob),
    delete("/jobs/*", Name::RemoveJob),
    get("/jobs", Name::ViewJobs),
    post("/recalibration/init", Name::InitRecalibration),
    get("/recalibration/info", Name::RecalibrationInfo),
    post("/recalibration/cancel", Name::CancelRecalibration),
    post("/switch/off", Name::SwitchOff),
    post("/switch/on", Name::SwitchOn),
    get("/switch/status", Name::SwitchStatus),
];

/// The route's parameter, empty if it has none, if the path is the route's
fn matches<'p>(route: &Route, path: &'p str) -> Option<&'p str> {
    let mut segments = path.split('/');
    let mut parameter = "";
    for expected in route.path.split('/') {
        let segment = segments.next()?;
        if expected == "*" && !segment.is_empty() {
            parameter = segment;
        } else if expected != segment {
            return None;
        }
    }
    segments.next().is_none().then_some(parameter)
}

/// The documentation's routes take HEAD too, as Starlette's plain routes do
fn takes(route: &Route, method: &Method) -> bool {
    route.method == *method || (*method == Method::HEAD && docs::is_documentation(route.name))
}

/// Whether any route has the path
pub(crate) fn has_path(path: &str) -> bool {
    ROUTES.iter().any(|route| matches(route, path).is_some())
}

pub(crate) enum Matched<'p> {
    Route(usize, &'p str),
    /// the methods of the first route of the path
    WrongMethod(&'static str),
    None,
}

pub(crate) fn find<'p>(method: &Method, path: &'p str) -> Matched<'p> {
    let mut wrong_method = None;
    for (index, route) in ROUTES.iter().enumerate() {
        let Some(parameter) = matches(route, path) else {
            continue;
        };
        if takes(route, method) {
            return Matched::Route(index, parameter);
        }
        wrong_method.get_or_insert(match route.method.as_str() {
            _ if docs::is_documentation(route.name) => "GET, HEAD",
            "GET" => "GET",
            "POST" => "POST",
            _ => "DELETE",
        });
    }
    wrong_method.map_or(Matched::None, Matched::WrongMethod)
}

/// What a route answers a request for a device
pub(crate) async fn handle(
    api: &Api,
    device: &Device,
    prefix: &str,
    index: usize,
    parameter: &str,
    request: &Request,
) -> Result<Reply, ApiError> {
    match ROUTES[index].name {
        Name::Openapi => Ok(docs::openapi(api, prefix)),
        Name::Docs => Ok(docs::swagger(prefix)),
        Name::DocsRedirect => Ok(docs::oauth2_redirect()),
        Name::Redoc => Ok(docs::redoc(prefix)),
        Name::Root => {
            auth::mss_user(device, request).await?;
            plain(&Message {
                message: "Welcome to BCC machine",
            })
        }
        Name::Health => plain(&Health { status: "ok" }),
        Name::Logfile => logfiles::download(device, request, parameter).await,
        Name::StaticProperties => devices::static_properties(device, request).await,
        Name::DynamicProperties => devices::dynamic_properties(device, request).await,
        Name::ViewProfile => users::view_profile(device, request).await,
        Name::DeleteProfile => users::delete_profile(device, request).await,
        Name::Token => users::token(device, request).await,
        Name::CreateUser => users::create(device, request).await,
        Name::RemoveUser => users::remove(device, request, parameter).await,
        Name::ViewUsers => users::view(device, request).await,
        Name::CreateBooking => bookings::create(device, request).await,
        Name::CancelBooking => bookings::cancel(device, request, parameter).await,
        Name::ViewBookings => bookings::view(device, request).await,
        Name::BookingsConfig => bookings::config(device, request).await,
        Name::SubmitJob => jobs::submit(api, device, request).await,
        Name::ViewJob => jobs::view_one(device, request, parameter).await,
        Name::CancelJob => jobs::cancel(device, request, parameter).await,
        Name::RemoveJob => jobs::remove(device, request, parameter).await,
        Name::ViewJobs => jobs::view(device, request).await,
        Name::InitRecalibration => recalibration::init(device, request).await,
        Name::RecalibrationInfo => recalibration::info(device, request).await,
        Name::CancelRecalibration => recalibration::cancel(device, request).await,
        Name::SwitchOff => switch::off(device, request).await,
        Name::SwitchOn => switch::on(device, request).await,
        Name::SwitchStatus => switch::status(device, request).await,
    }
}

#[derive(serde::Serialize)]
struct Message {
    message: &'static str,
}

#[derive(serde::Serialize)]
struct Health {
    status: &'static str,
}

pub(crate) use docs::Openapi;

/// The answer of a route that only says it did what was asked
#[derive(serde::Serialize)]
pub(crate) struct Success {
    status: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    detail: Option<String>,
}

pub(crate) fn success(detail: impl Into<Option<String>>) -> Result<Reply, ApiError> {
    crate::http::reply::model(&Success {
        status: "success",
        detail: detail.into(),
    })
}
