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

//! The files of the jobs.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use qrace_cloud_devices::Answer;
use tokio::fs::{self, DirBuilder, File};
use tokio::io::AsyncWriteExt;

use crate::error::JobError;

/// A folder with two files for each job: the circuits that its program sent, and what they measured.
#[derive(Debug, Clone)]
pub struct JobFiles {
    circuits: PathBuf,
    data: PathBuf,
}

impl JobFiles {
    /// Makes the folder ready.
    ///
    /// # Errors
    ///
    /// Fails if it cannot be made.
    pub async fn open(folder: &Path) -> Result<Self, JobError> {
        let files = Self {
            circuits: folder.join("circuits"),
            data: folder.join("data"),
        };
        let mut folders = DirBuilder::new();
        // What people measure is theirs.
        folders.recursive(true).mode(0o700);
        folders.create(&files.circuits).await?;
        folders.create(&files.data).await?;
        Ok(files)
    }

    /// The file of a job's circuits, which is JSON.
    #[must_use]
    pub fn circuits_of(&self, job_id: &str) -> PathBuf {
        self.circuits.join(format!("{job_id}.json"))
    }

    /// The file of what a job measured, which numpy opens.
    #[must_use]
    pub fn data_of(&self, job_id: &str) -> PathBuf {
        self.data.join(format!("{job_id}.npz"))
    }

    /// Keeps the circuits of a job.
    ///
    /// # Errors
    ///
    /// Fails if they cannot be written.
    pub async fn write_circuits(&self, job_id: &str, content: &[u8]) -> Result<(), JobError> {
        let path = self.circuits_of(job_id);
        let part = path.with_extension("part");
        let mut file = File::create(&part).await?;
        file.write_all(content).await?;
        finish(file, &part, &path).await
    }

    /// Keeps what a job measured, piece by piece as its device sends it.
    ///
    /// # Errors
    ///
    /// Fails if it cannot be written, or if the answer breaks off, which leaves no file.
    pub async fn write_data(&self, job_id: &str, mut answer: Answer) -> Result<(), JobError> {
        let path = self.data_of(job_id);
        let part = path.with_extension("part");
        let mut file = File::create(&part).await?;
        while let Some(piece) = answer.read_piece().await? {
            file.write_all(&piece).await?;
        }
        finish(file, &part, &path).await
    }

    /// Removes the files of a job, as far as it has any.
    ///
    /// # Errors
    ///
    /// Fails if one is there and cannot be removed.
    pub async fn remove(&self, job_id: &str) -> Result<(), JobError> {
        for path in [self.circuits_of(job_id), self.data_of(job_id)] {
            match fs::remove_file(path).await {
                Err(error) if error.kind() != ErrorKind::NotFound => return Err(error.into()),
                _ => {}
            }
        }
        Ok(())
    }
}

/// Gives a file its name once it is whole and on the disk.
async fn finish(file: File, part: &Path, path: &Path) -> Result<(), JobError> {
    file.sync_all().await?;
    fs::rename(part, path).await?;
    Ok(())
}
