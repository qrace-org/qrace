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

//! The clusters' hardware config, hardware-config.json

use std::path::Path;

use serde_json::Value;

use crate::ConfigError;

/// Reads the hardware config, its connectivity as the pairs rfqontrol takes where it is
/// networkx's node-link data. rfqontrol checks the rest as it parses it
pub fn load_hardware_config(file: &Path) -> Result<Value, ConfigError> {
    let text = std::fs::read_to_string(file).map_err(|error| ConfigError::io(file, error))?;
    let mut config: Value =
        serde_json::from_str(&text).map_err(|error| ConfigError::parse(file, error))?;
    if let Some(graph) = config.pointer_mut("/connectivity/graph")
        && graph.is_object()
    {
        let links = graph
            .get("links")
            .and_then(Value::as_array)
            .map_or(&[][..], Vec::as_slice);
        let pairs = links
            .iter()
            .map(|link| match (link.get("source"), link.get("target")) {
                (Some(source), Some(target)) => {
                    Ok(Value::from(vec![source.clone(), target.clone()]))
                }
                _ => Err(ConfigError::parse(
                    file,
                    "a link of the connectivity graph has no source or target",
                )),
            })
            .collect::<Result<Vec<Value>, _>>()?;
        *graph = pairs.into();
    }
    Ok(config)
}
