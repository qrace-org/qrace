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

//! The API's documentation: its committed OpenAPI schema and the pages that show it

use axum::http::StatusCode;
use bcc_config::pyjson::to_response;

use super::Name;
use crate::http::reply::Reply;
use crate::http::server::Api;
use bcc_validation::json::{self, Dialect, Json};

/// The schema the Python backend generates, which a test of its keeps this file equal to
const SCHEMA: &str = include_str!("../../../openapi/openapi.json");
const SWAGGER: &str = include_str!("../../../openapi/docs.html");
const REDOC: &str = include_str!("../../../openapi/redoc.html");
const OAUTH2_REDIRECT: &str = include_str!("../../../openapi/oauth2-redirect.html");
const HTML: &str = "text/html; charset=utf-8";

pub(super) fn is_documentation(name: Name) -> bool {
    matches!(
        name,
        Name::Openapi | Name::Docs | Name::DocsRedirect | Name::Redoc
    )
}

/// The schema as each device's routes serve it
pub(crate) struct Openapi {
    schema: String,
}

impl Openapi {
    pub fn read() -> Self {
        let schema = json::parse(SCHEMA.as_bytes(), Dialect::Python)
            .ok()
            .and_then(|schema| to_response(&schema).ok())
            .unwrap_or_default();
        Self { schema }
    }

    /// The schema, naming the device's prefix as its server
    fn under(&self, prefix: &str) -> String {
        let schema = self.schema.strip_suffix('}').unwrap_or_default();
        let server = Json::Str(prefix.to_owned());
        let server = to_response(&server).unwrap_or_default();
        format!("{schema},\"servers\":[{{\"url\":{server}}}]}}")
    }
}

pub(super) fn openapi(api: &Api, prefix: &str) -> Reply {
    let schema = if prefix.is_empty() {
        api.openapi.schema.clone()
    } else {
        api.openapi.under(prefix)
    };
    Reply::json(StatusCode::OK, schema)
}

fn page(html: &str, prefix: &str) -> Reply {
    Reply::new(StatusCode::OK, HTML, html.replace("{root_path}", prefix))
}

pub(super) fn swagger(prefix: &str) -> Reply {
    page(SWAGGER, prefix)
}

pub(super) fn redoc(prefix: &str) -> Reply {
    page(REDOC, prefix)
}

pub(super) fn oauth2_redirect() -> Reply {
    Reply::new(StatusCode::OK, HTML, OAUTH2_REDIRECT)
}
