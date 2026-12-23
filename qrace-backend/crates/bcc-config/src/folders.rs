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

//! The folders a device keeps its jobs' files in

use std::fs;

use crate::{ConfigError, DeviceSettings};

/// Creates the folders of the device that are missing
pub fn create_device_folders(settings: &DeviceSettings) -> Result<(), ConfigError> {
    for folder in [
        settings.executor_data_dir(),
        settings.preprocessed_job_pool(),
        settings.job_upload_pool(),
        settings.log_file_pool(),
    ] {
        fs::create_dir_all(&folder).map_err(|error| ConfigError::io(&folder, error))?;
    }
    Ok(())
}
