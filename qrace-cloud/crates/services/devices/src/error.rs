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

//! Why something about a device is not done.

use qrace_cloud_db::DbError;

/// Why something about a device is not done. Its text is for the one who asked.
#[derive(Debug, thiserror::Error)]
pub enum DeviceError {
    #[error("there is no such {0}")]
    NotFound(&'static str),
    /// Its backend has no link to the cloud now.
    #[error("the device is offline")]
    Offline,
    /// The link was lost before the answer was whole. The backend may have done what was asked.
    #[error("the connection to the device was lost")]
    Lost,
    /// The backend took too long. It may still do what was asked.
    #[error("the device does not answer")]
    Silent,
    /// The backend does not do it, and says why.
    #[error("{detail}")]
    Refused { status: u16, detail: String },
    /// The backend answered what makes no sense.
    #[error("the device's answer cannot be read: {0}")]
    Unreadable(String),
    #[error(transparent)]
    Database(#[from] DbError),
}

impl From<sqlx::Error> for DeviceError {
    fn from(error: sqlx::Error) -> Self {
        Self::Database(error.into())
    }
}
