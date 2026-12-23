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

//! What a device publishes of itself, and whether it is switched off

use crate::{Db, DbError};

/// A device's properties and calibration, as JSON
#[derive(Debug, Clone, PartialEq)]
pub struct DeviceParameters {
    pub device_info: String,
    pub calibration_info: String,
}

impl Db {
    pub async fn get_device_parameters(
        &self,
        backend_name: &str,
    ) -> Result<Option<DeviceParameters>, DbError> {
        let rows = self
            .fetch(
                "SELECT device_info, calibration_info FROM device_parameters \
                 WHERE backend_name = $1",
                &[backend_name.into()],
            )
            .await?;
        rows.first()
            .map(|row| {
                Ok(DeviceParameters {
                    device_info: row.text(0)?,
                    calibration_info: row.text(1)?,
                })
            })
            .transpose()
    }

    pub async fn save_device_parameters(
        &self,
        backend_name: &str,
        parameters: &DeviceParameters,
    ) -> Result<(), DbError> {
        self.execute(
            "INSERT INTO device_parameters (backend_name, device_info, calibration_info) \
             VALUES ($1, $2, $3) ON CONFLICT (backend_name) DO UPDATE SET \
             device_info = excluded.device_info, calibration_info = excluded.calibration_info",
            &[
                backend_name.into(),
                (&parameters.device_info).into(),
                (&parameters.calibration_info).into(),
            ],
        )
        .await?;
        Ok(())
    }

    pub async fn is_switched_off(&self, device_name: &str) -> Result<bool, DbError> {
        let rows = self
            .fetch(
                "SELECT device_name FROM switched_off_device WHERE device_name = $1",
                &[device_name.into()],
            )
            .await?;
        Ok(!rows.is_empty())
    }

    pub async fn switch_off(&self, device_name: &str) -> Result<(), DbError> {
        self.execute(
            "INSERT INTO switched_off_device (device_name) VALUES ($1) \
             ON CONFLICT (device_name) DO NOTHING",
            &[device_name.into()],
        )
        .await?;
        Ok(())
    }

    pub async fn switch_on(&self, device_name: &str) -> Result<(), DbError> {
        self.execute(
            "DELETE FROM switched_off_device WHERE device_name = $1",
            &[device_name.into()],
        )
        .await?;
        Ok(())
    }
}
