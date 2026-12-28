// This code is part of rfqontrol-tuner.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! What a run writes into its folder.

use std::fs;
use std::path::Path;

use crate::device_file::{self, Readout, get_device_file};
use crate::fit::dataset;
use crate::nodes::Node;
use crate::state::DeviceState;
use crate::{Error, ErrorKind};

use super::records::get_records;
use super::{NodeRun, Session};

/// The results of a run, in its folder.
const RESULTS_FILE: &str = "results.json";

impl Session {
    /// Writes the node's dataset and device file into the run's folder, in place of an earlier run's, and
    /// the results beside them.
    pub(super) fn write_run(
        &self,
        node: &Node,
        run: &NodeRun,
        device_file: &str,
        state: &DeviceState,
    ) -> Result<(), Error> {
        let Some(folder) = &self.config.output else {
            return Ok(());
        };
        replace_node_folder(&folder.join(node.name), run, device_file)?;
        self.write_device_file(folder, state)?;
        write_results(folder, state)
    }

    /// Writes the device as calibrated so far, for programs of the caller's. A qubit without the values of a
    /// measurement yet has none.
    fn write_device_file(&self, folder: &Path, state: &DeviceState) -> Result<(), Error> {
        if let Ok(text) = get_device_file(&get_records(&self.config.qubits, state), Readout::Bits) {
            write_file(&folder.join(device_file::FILE_NAME), &text)?;
        }
        Ok(())
    }
}

/// Makes the run's `folder`, if it is not there, and writes `state` as its results: a folder that cannot be
/// written is found before anything is measured.
pub(super) fn create_output(folder: &Path, state: &DeviceState) -> Result<(), Error> {
    fs::create_dir_all(folder).map_err(|error| Error::from_io(folder, error))?;
    write_results(folder, state)
}

/// A node's folder is replaced only if a run wrote it: one holding no dataset is someone else's.
pub(super) fn check_node_folder(folder: &Path) -> Result<(), Error> {
    if folder.exists() && !folder.join(dataset::DESCRIPTION_FILE).exists() {
        return Err(Error::new(
            ErrorKind::Io,
            format!(
                "{} holds no dataset, so it is not a run's and is not replaced: move it",
                folder.display()
            ),
        ));
    }
    Ok(())
}

/// Writes the run's dataset and device file into `node_folder`, removing an earlier run's.
fn replace_node_folder(node_folder: &Path, run: &NodeRun, device_file: &str) -> Result<(), Error> {
    check_node_folder(node_folder)?;
    if node_folder.exists() {
        fs::remove_dir_all(node_folder).map_err(|error| Error::from_io(node_folder, error))?;
    }
    dataset::write(&run.dataset, node_folder)?;
    // A node that measures nothing has no device file.
    if !device_file.is_empty() {
        write_file(&node_folder.join(device_file::FILE_NAME), device_file)?;
    }
    Ok(())
}

/// Writes `state` as the results of the run's `folder`.
fn write_results(folder: &Path, state: &DeviceState) -> Result<(), Error> {
    write_file(&folder.join(RESULTS_FILE), &state.to_json())
}

/// Writes `text` into the file at `path`.
fn write_file(path: &Path, text: &str) -> Result<(), Error> {
    fs::write(path, text).map_err(|error| Error::from_io(path, error))
}
