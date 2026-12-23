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

//! A file answered as Starlette's `FileResponse` answers one, with its ranges

use std::io::SeekFrom;
use std::path::Path;
use std::time::UNIX_EPOCH;

use axum::body::{Body, Bytes};
use axum::http::StatusCode;
use bcc_config::pyjson::float_repr;
use futures_util::stream::{self, Stream, StreamExt};
use md5::{Digest, Md5};
use rand::Rng;
use tokio::fs::File;
use tokio::io::{AsyncReadExt, AsyncSeekExt};

use crate::http::reply::{ApiError, Reply};
use crate::http::request::Request;

const CHUNK: u64 = 64 * 1024;
const MAX_RANGES: usize = 100;
const CONTENT_TYPE: &str = "application/octet-stream";

enum RangeError {
    Malformed(&'static str),
    Unsatisfiable,
}

/// The ranges a `Range` header asks of a file of the size, merged where they overlap
fn ranges(header: &str, size: u64) -> Result<Vec<(u64, u64)>, RangeError> {
    let (units, ranges) = header
        .split_once('=')
        .ok_or(RangeError::Malformed("Malformed range header."))?;
    if !units.trim().eq_ignore_ascii_case("bytes") {
        return Err(RangeError::Malformed("Only support bytes range"));
    }
    if ranges.split(',').count() > MAX_RANGES {
        return Ok(Vec::new());
    }
    let size = size as i64;
    let number = |text: &str| text.parse::<i64>().ok();
    let asked: Vec<(i64, i64)> = ranges
        .split(',')
        .filter_map(|part| {
            let (start, end) = part.trim().split_once('-')?;
            let (start, end) = (start.trim(), end.trim());
            if start.is_empty() {
                Some(((size - number(end)?).max(0), size))
            } else if end.is_empty() {
                Some((number(start)?, size))
            } else {
                let end = number(end)?;
                Some((number(start)?, if end < size { end + 1 } else { size }))
            }
        })
        .collect();
    if asked.is_empty() {
        return Err(RangeError::Malformed(
            "Range header: range must be requested",
        ));
    }
    if asked.iter().any(|(start, _)| !(0..size).contains(start)) {
        return Err(RangeError::Unsatisfiable);
    }
    if asked.iter().any(|(start, end)| start >= end) {
        return Err(RangeError::Malformed(
            "Range header: start must be less than end",
        ));
    }
    let mut asked: Vec<(u64, u64)> = asked
        .iter()
        .map(|(start, end)| (*start as u64, *end as u64))
        .collect();
    asked.sort_unstable();
    let mut merged: Vec<(u64, u64)> = Vec::new();
    for (start, end) in asked {
        match merged.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => merged.push((start, end)),
        }
    }
    Ok(merged)
}

/// The bytes of the file from `start` to before `end`, a chunk at a time
fn read(
    path: &Path,
    start: u64,
    end: u64,
) -> impl Stream<Item = std::io::Result<Bytes>> + Send + use<> {
    let path = path.to_owned();
    stream::try_unfold((None::<File>, start), move |(file, at)| {
        let path = path.clone();
        async move {
            if at >= end {
                return Ok(None);
            }
            let mut file = match file {
                Some(file) => file,
                None => {
                    let mut file = File::open(&path).await?;
                    file.seek(SeekFrom::Start(at)).await?;
                    file
                }
            };
            let mut chunk = vec![0; CHUNK.min(end - at) as usize];
            let read = file.read(&mut chunk).await?;
            if read == 0 {
                return Err(std::io::Error::from(std::io::ErrorKind::UnexpectedEof));
            }
            chunk.truncate(read);
            Ok(Some((Bytes::from(chunk), (Some(file), at + read as u64))))
        }
    })
}

pub(crate) async fn respond(path: &Path, request: &Request) -> Result<Reply, ApiError> {
    let metadata = tokio::fs::metadata(path).await?;
    if !metadata.is_file() {
        return Err(ApiError::Unexpected(format!(
            "File at path {} is not a file.",
            path.display()
        )));
    }
    let size = metadata.len();
    let modified = metadata.modified()?;
    let since_epoch = modified.duration_since(UNIX_EPOCH).unwrap_or_default();
    // as CPython computes st_mtime
    let mtime = since_epoch.as_secs() as f64 + 1e-9 * f64::from(since_epoch.subsec_nanos());
    let last_modified = httpdate::fmt_http_date(modified);
    let etag = format!(
        "\"{}\"",
        Md5::digest(format!("{}-{size}", float_repr(mtime)))
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    );

    let asked = request.header("range").filter(|_| {
        request
            .header("if-range")
            .is_none_or(|condition| condition == last_modified || condition == etag)
    });
    let asked = match asked.map(|header| ranges(&header, size)).transpose() {
        Ok(asked) => asked.unwrap_or_default(),
        Err(RangeError::Malformed(message)) => {
            return Ok(Reply::text(StatusCode::BAD_REQUEST, message));
        }
        Err(RangeError::Unsatisfiable) => {
            return Ok(Reply::text(StatusCode::RANGE_NOT_SATISFIABLE, "")
                .header("content-range", format!("bytes */{size}")));
        }
    };

    let (status, content_type, length, body, content_range) = match asked.as_slice() {
        [] => (
            StatusCode::OK,
            CONTENT_TYPE.to_owned(),
            size,
            Body::from_stream(read(path, 0, size)),
            None,
        ),
        &[(start, end)] => (
            StatusCode::PARTIAL_CONTENT,
            CONTENT_TYPE.to_owned(),
            end - start,
            Body::from_stream(read(path, start, end)),
            Some(format!("bytes {start}-{}/{size}", end - 1)),
        ),
        several => {
            let boundary: String = rand::thread_rng()
                .r#gen::<[u8; 13]>()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            let mut length = 0;
            let mut body = stream::empty().boxed();
            for &(start, end) in several {
                let header = format!(
                    "--{boundary}\r\nContent-Type: {CONTENT_TYPE}\r\nContent-Range: bytes \
                     {start}-{}/{size}\r\n\r\n",
                    end - 1
                );
                length += header.len() as u64 + (end - start) + 2;
                body = body
                    .chain(once(header))
                    .chain(read(path, start, end))
                    .chain(once("\r\n".to_owned()))
                    .boxed();
            }
            let last = format!("--{boundary}--");
            length += last.len() as u64;
            (
                StatusCode::PARTIAL_CONTENT,
                format!("multipart/byteranges; boundary={boundary}"),
                length,
                Body::from_stream(body.chain(once(last))),
                None,
            )
        }
    };
    let mut reply = Reply::new(status, &content_type, body)
        .header("accept-ranges", "bytes")
        .header("content-length", length.to_string())
        .header("last-modified", last_modified)
        .header("etag", etag);
    if let Some(content_range) = content_range {
        reply = reply.header("content-range", content_range);
    }
    Ok(reply)
}

fn once(text: String) -> impl Stream<Item = std::io::Result<Bytes>> + Send {
    stream::iter([Ok(Bytes::from(text))])
}
