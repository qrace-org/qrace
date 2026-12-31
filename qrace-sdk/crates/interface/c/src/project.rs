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

//! The C ABI's projects, which have the time that jobs take, and requests for more of it.

use std::ffi::{CString, c_char};

use qrace::{Project, Request, RequestStatus, Result};

use crate::error::{QraceStatus, get_invalid, run};
use crate::handles::{free, get, put, set};
use crate::provider::QraceProvider;
use crate::text::{get_c_string, get_text, put_text};
use crate::time::get_seconds;

/// The projects a user had when the cloud was asked.
pub struct QraceProjects(Vec<HeldProject>);

/// A project, with its text as C reads it.
struct HeldProject {
    project: Project,
    id: CString,
    name: CString,
    description: CString,
}

/// A group of users with time on the backends of a cloud.
#[repr(C)]
#[derive(Debug)]
pub struct QraceProject {
    /// Zero-terminated text the projects own, valid until they are freed, as are the two below.
    pub id: *const c_char,
    pub name: *const c_char,
    /// It may be empty text.
    pub description: *const c_char,
    /// Whether it is the one that a user has to themselves.
    pub is_personal: bool,
    /// Whether it may run jobs.
    pub is_active: bool,
    /// Whether its jobs may have pulses of their own.
    pub is_pulse_allowed: bool,
    /// The seconds left on the backends, which its last job may have made negative.
    pub qpu_seconds: f64,
}

/// What a user had asked a cloud for when it was asked.
pub struct QraceRequests(Vec<HeldRequest>);

/// A request, with its text as C reads it.
struct HeldRequest {
    request: Request,
    id: CString,
    kind: CString,
    project_name: CString,
    reason: CString,
    answer: CString,
}

/// What a user asked a cloud for, and what became of it.
#[repr(C)]
#[derive(Debug)]
pub struct QraceRequest {
    /// Zero-terminated text the requests own, valid until they are freed, as is each below.
    pub id: *const c_char,
    /// What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
    pub kind: *const c_char,
    /// The name of the project it is about.
    pub project_name: *const c_char,
    /// The seconds that it asks for, or 0 if it is for something else.
    pub qpu_seconds: f64,
    /// Why, as its user said.
    pub reason: *const c_char,
    pub status: QraceRequestStatus,
    /// What the one who decided had to say, or empty text.
    pub answer: *const c_char,
    /// The seconds that it was granted, or 0.
    pub granted_qpu_seconds: f64,
    /// In seconds since 1970, in UTC.
    pub created_at: f64,
}

/// Where a request is.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(non_camel_case_types, clippy::upper_case_acronyms)]
pub enum QraceRequestStatus {
    /// Nobody has decided on it yet.
    QRACE_REQUEST_PENDING = 0,
    QRACE_REQUEST_GRANTED = 1,
    QRACE_REQUEST_DECLINED = 2,
    /// The one who asked took it back.
    QRACE_REQUEST_WITHDRAWN = 3,
}

impl QraceProjects {
    /// Refuses a text that C cannot hold.
    fn new(projects: Vec<Project>) -> Result<Self> {
        let mut held = Vec::new();
        for project in projects {
            held.push(HeldProject {
                id: get_c_string(&project.id)?,
                name: get_c_string(&project.name)?,
                description: get_c_string(&project.description)?,
                project,
            });
        }
        Ok(Self(held))
    }
}

impl QraceRequests {
    /// Refuses a text that C cannot hold.
    fn new(requests: Vec<Request>) -> Result<Self> {
        let mut held = Vec::new();
        for request in requests {
            held.push(HeldRequest {
                id: get_c_string(&request.id)?,
                kind: get_c_string(&request.kind)?,
                project_name: get_c_string(&request.project_name)?,
                reason: get_c_string(&request.reason)?,
                answer: get_c_string(&request.answer)?,
                request,
            });
        }
        Ok(Self(held))
    }
}

impl From<RequestStatus> for QraceRequestStatus {
    fn from(status: RequestStatus) -> Self {
        match status {
            RequestStatus::Pending => Self::QRACE_REQUEST_PENDING,
            RequestStatus::Granted => Self::QRACE_REQUEST_GRANTED,
            RequestStatus::Declined => Self::QRACE_REQUEST_DECLINED,
            RequestStatus::Withdrawn => Self::QRACE_REQUEST_WITHDRAWN,
        }
    }
}

/// Asks the cloud for the projects of the token's user, by name. The token must be for no project.
///
/// On success `*projects` is a handle to free with `qrace_projects_free`; on failure it is null.
///
/// # Safety
///
/// `provider` must be a handle of a provider, and `projects` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_get_projects(
    provider: *const QraceProvider,
    projects: *mut *mut QraceProjects,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(projects, "projects", || {
            QraceProjects::new(get(provider, "provider")?.0.projects()?)
        })
    }
}

/// Asks the cloud for what the token's user asked for, the newest first, with the answers. The token
/// must be for no project.
///
/// On success `*requests` is a handle to free with `qrace_requests_free`; on failure it is null.
///
/// # Safety
///
/// `provider` must be a handle of a provider, and `requests` must point to memory a pointer can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_get_requests(
    provider: *const QraceProvider,
    requests: *mut *mut QraceRequests,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put(requests, "requests", || {
            QraceRequests::new(get(provider, "provider")?.0.requests()?)
        })
    }
}

/// Asks the administrators of the cloud for `qpu_seconds` more for a project, for a reason that they
/// read. Their answer is in `qrace_provider_get_requests`, once they have decided. The token must be
/// for no project.
///
/// On success `*request_id` is the id of the request, text to free with `qrace_free_string`; on
/// failure it is null.
///
/// # Safety
///
/// `provider` must be a handle of a provider, `project_id` and `reason` zero-terminated text, and
/// `request_id` must point to memory a pointer can be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_provider_create_time_request(
    provider: *const QraceProvider,
    project_id: *const c_char,
    qpu_seconds: f64,
    reason: *const c_char,
    request_id: *mut *mut c_char,
) -> QraceStatus {
    // SAFETY: as the caller guarantees.
    unsafe {
        put_text(request_id, "request_id", || {
            let provider = get(provider, "provider")?;
            let project_id = get_text(project_id, "project_id")?;
            let reason = get_text(reason, "reason")?;
            provider
                .0
                .create_time_request(project_id, qpu_seconds, reason)
        })
    }
}

/// Writes to `*count` how many projects there are.
///
/// # Safety
///
/// `projects` must be a handle of projects, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_projects_get_count(
    projects: *const QraceProjects,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let projects = unsafe { get(projects, "projects") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", projects.0.len()) }
    })
}

/// Writes to `*project` the project at `index`, from 0.
///
/// # Safety
///
/// `projects` must be a handle of projects, and `project` must point to memory a `QraceProject` can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_projects_get_project(
    projects: *const QraceProjects,
    index: usize,
    project: *mut QraceProject,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let projects = unsafe { get(projects, "projects") }?;
        let Some(held) = projects.0.get(index) else {
            let count = projects.0.len();
            let message = format!("there is no project {index}: there are {count}");
            return Err(get_invalid(message));
        };
        let found = QraceProject {
            id: held.id.as_ptr(),
            name: held.name.as_ptr(),
            description: held.description.as_ptr(),
            is_personal: held.project.is_personal,
            is_active: held.project.is_active,
            is_pulse_allowed: held.project.is_pulse_allowed,
            qpu_seconds: held.project.qpu_seconds,
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(project, "project", found) }
    })
}

/// Writes to `*count` how many requests there are.
///
/// # Safety
///
/// `requests` must be a handle of requests, and `count` must point to memory a `size_t` can be
/// written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_requests_get_count(
    requests: *const QraceRequests,
    count: *mut usize,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let requests = unsafe { get(requests, "requests") }?;
        // SAFETY: as the caller guarantees.
        unsafe { set(count, "count", requests.0.len()) }
    })
}

/// Writes to `*request` the request at `index`, from 0.
///
/// # Safety
///
/// `requests` must be a handle of requests, and `request` must point to memory a `QraceRequest` can
/// be written to.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_requests_get_request(
    requests: *const QraceRequests,
    index: usize,
    request: *mut QraceRequest,
) -> QraceStatus {
    run(|| {
        // SAFETY: as the caller guarantees.
        let requests = unsafe { get(requests, "requests") }?;
        let Some(held) = requests.0.get(index) else {
            let count = requests.0.len();
            let message = format!("there is no request {index}: there are {count}");
            return Err(get_invalid(message));
        };
        let found = QraceRequest {
            id: held.id.as_ptr(),
            kind: held.kind.as_ptr(),
            project_name: held.project_name.as_ptr(),
            qpu_seconds: held.request.qpu_seconds,
            reason: held.reason.as_ptr(),
            status: held.request.status.into(),
            answer: held.answer.as_ptr(),
            granted_qpu_seconds: held.request.granted_qpu_seconds,
            created_at: get_seconds(held.request.created_at),
        };
        // SAFETY: as the caller guarantees.
        unsafe { set(request, "request", found) }
    })
}

/// Frees projects. Passing null does nothing.
///
/// # Safety
///
/// `projects` must be null or a handle of projects that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_projects_free(projects: *mut QraceProjects) {
    // SAFETY: as the caller guarantees.
    unsafe { free(projects) }
}

/// Frees requests. Passing null does nothing.
///
/// # Safety
///
/// `requests` must be null or a handle of requests that was not freed before.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn qrace_requests_free(requests: *mut QraceRequests) {
    // SAFETY: as the caller guarantees.
    unsafe { free(requests) }
}
