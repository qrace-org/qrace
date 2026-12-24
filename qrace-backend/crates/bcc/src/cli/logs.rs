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

//! The log lines of `bcc`, as Python's logging writes the Python backend's own

use std::fmt;

use chrono::Local;
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::fmt::format::Writer;
use tracing_subscriber::fmt::{FmtContext, FormatEvent, FormatFields};
use tracing_subscriber::registry::LookupSpan;

/// `2026-01-01 12:00:00,000 [INFO    ] root: message`; the logger is `uvicorn.error` for
/// events of that target, else the root's
#[derive(Debug, Clone, Copy)]
pub struct PythonFormat;

struct Message(String);

impl Visit for Message {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if field.name() == "message" {
            self.0 = format!("{value:?}");
        }
    }
}

// the bounds are those `tracing` asks of a formatter: what `S` and `N` must be able to do,
// for a borrow of any length (`for<'a>`); this formatter uses neither
impl<S, N> FormatEvent<S, N> for PythonFormat
where
    S: Subscriber + for<'a> LookupSpan<'a>,
    N: for<'a> FormatFields<'a> + 'static,
{
    fn format_event(
        &self,
        _context: &FmtContext<'_, S, N>,
        mut writer: Writer<'_>,
        event: &Event<'_>,
    ) -> fmt::Result {
        let mut message = Message(String::new());
        event.record(&mut message);
        // uvicorn's own format for the requests it served
        if event.metadata().target() == "uvicorn.access" {
            return writeln!(writer, "INFO:     {}", message.0);
        }
        let level = match *event.metadata().level() {
            Level::ERROR => "ERROR",
            Level::WARN => "WARNING",
            Level::INFO => "INFO",
            _ => "DEBUG",
        };
        let name = match event.metadata().target() {
            "uvicorn.error" => "uvicorn.error",
            _ => "root",
        };
        let time = Local::now().format("%Y-%m-%d %H:%M:%S,%3f");
        writeln!(writer, "{time} [{level:<8}] {name}: {}", message.0)
    }
}
