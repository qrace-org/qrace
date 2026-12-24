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

//! The HDF5 result file, written as h5py writes it, attribute for attribute

use std::path::Path;

use bcc_circuits::CircuitReadout;
use hdf5::plist::group_create::{AttrCreationOrder, LinkCreationOrder};
use hdf5::types::VarLenUnicode;
use hdf5::{Dataset as Hdf5Dataset, File, Group, H5Type, Location};
use indexmap::IndexMap;
use num_complex::Complex64;

use crate::job::{Acquisitions, Dataset, QuantumJob};
use crate::{MeasLevel, MeasReturn, ResultsError, invalid};

const READOUTS_GROUP: &str = "header/readouts";
const EXPERIMENTS: &str = "experiments";
const KEY_DELIMITER: &str = "~";

/// Saves the job to an HDF5 file, over any file there
pub fn save_job_in_hdf5(job: &QuantumJob, path: &Path) -> Result<(), ResultsError> {
    // h5py's bounds, so that older readers open the file
    let file = File::with_options()
        .with_fapl(|fapl| fapl.libver_earliest())
        .create(path)?;
    write_attributes(&file, job)?;
    write_readouts(&file, job)?;
    write_experiments(&file, job)
}

/// Writes the job's own values as the file's attributes
fn write_attributes(file: &File, job: &QuantumJob) -> Result<(), ResultsError> {
    write_string(file, "tuid", &job.tuid)?;
    write_scalar(file, "meas_return", &i64::from(job.meas_return))?;
    write_scalar(file, "meas_level", &i64::from(job.meas_level))?;
    write_scalar(file, "meas_return_cols", &job.meas_return_cols)?;
    write_scalar(file, "n_qubits", &job.n_qubits)?;
    write_scalar(file, "memory_slot_size", &job.memory_slot_size)?;
    let job_id = job
        .job_id
        .as_deref()
        .ok_or_else(|| invalid("a job with no job_id cannot be saved"))?;
    write_string(file, "job_id", job_id)?;
    if let Some(shots) = job.shots {
        write_scalar(file, "shots", &shots)?;
    }
    write_scalar(file, "local", &false)
}

/// Writes where each experiment's acquisitions go, as JSON in the header
fn write_readouts(file: &File, job: &QuantumJob) -> Result<(), ResultsError> {
    let header = file.create_group("header")?;
    let readouts = header.create_group("readouts")?;
    let json =
        bcc_config::pyjson::to_dumps(&job.readouts).map_err(|error| invalid(error.to_string()))?;
    write_string(&readouts, "readouts", &json)
}

/// Writes each experiment's acquisitions, a group per channel
fn write_experiments(file: &File, job: &QuantumJob) -> Result<(), ResultsError> {
    // as h5py leaves them: the experiments' order is tracked, and HDF5 gives each experiment's
    // group the same, but not its channels' groups
    let experiments = file
        .create_group_builder()
        .with_gcpl(|gcpl| {
            gcpl.obj_track_times(false)
                .link_creation_order(LinkCreationOrder::Indexed)
                .attr_creation_order(AttrCreationOrder::Indexed)
        })
        .create(EXPERIMENTS)?;
    for (name, dataset) in &job.results {
        let experiment = experiments
            .create_group_builder()
            .with_gcpl(|gcpl| gcpl.link_creation_order(LinkCreationOrder::Indexed))
            .create(name.as_str())?;
        for (channel, acquisitions) in dataset {
            let slot = experiment.create_group(&format!("slot{KEY_DELIMITER}{channel}"))?;
            save_acquisitions(&slot, acquisitions)?;
        }
    }
    Ok(())
}

/// Reads the job of a result file
pub fn read_job_from_hdf5(path: &Path) -> Result<QuantumJob, ResultsError> {
    let file = File::open(path)?;
    let tuid = read_string(&file, "tuid")?;
    let meas_return =
        MeasReturn::try_from(read_scalar::<i64>(&file, "meas_return")?).map_err(invalid)?;
    let meas_level =
        MeasLevel::try_from(read_scalar::<i64>(&file, "meas_level")?).map_err(invalid)?;
    let meas_return_cols = read_scalar(&file, "meas_return_cols")?;
    let n_qubits = read_scalar(&file, "n_qubits")?;
    let names = file.attr_names()?;
    let has = |name: &str| names.iter().any(|found| found == name);
    let job_id = if has("job_id") {
        Some(read_string(&file, "job_id")?)
    } else {
        None
    };
    let shots = if has("shots") {
        Some(read_scalar(&file, "shots")?)
    } else {
        None
    };
    let memory_slot_size = if has("memory_slot_size") {
        read_scalar(&file, "memory_slot_size")?
    } else {
        100
    };
    let results = read_results(&file)?;
    let header = file.group(READOUTS_GROUP)?;
    let json = read_string(&header, "readouts")?;
    let readouts: Vec<CircuitReadout> =
        serde_json::from_str(&json).map_err(|error| invalid(error.to_string()))?;
    Ok(QuantumJob {
        tuid,
        meas_return,
        meas_level,
        meas_return_cols,
        n_qubits,
        readouts,
        job_id,
        memory_slot_size,
        results,
        shots,
    })
}

fn save_acquisitions(group: &Group, acquisitions: &Acquisitions) -> Result<(), ResultsError> {
    let dataset: Hdf5Dataset = group
        .new_dataset_builder()
        .empty::<Complex64>()
        .shape(acquisitions.shape.clone())
        .create("measurement")?;
    let view = ndarray::ArrayViewD::from_shape(acquisitions.shape.clone(), &acquisitions.values)
        .map_err(|error| invalid(error.to_string()))?;
    dataset.write(view)?;
    Ok(())
}

// generic over `T`: any type HDF5 can hold, such as `i64` or a string
fn write_scalar<T: H5Type>(at: &Location, name: &str, value: &T) -> Result<(), ResultsError> {
    at.new_attr::<T>().create(name)?.write_scalar(value)?;
    Ok(())
}

fn write_string(at: &Location, name: &str, value: &str) -> Result<(), ResultsError> {
    let value: VarLenUnicode = value.parse().map_err(|error| invalid(format!("{error}")))?;
    write_scalar(at, name, &value)
}

fn read_scalar<T: H5Type>(at: &Location, name: &str) -> Result<T, ResultsError> {
    Ok(at.attr(name)?.read_scalar()?)
}

fn read_string(at: &Location, name: &str) -> Result<String, ResultsError> {
    Ok(read_scalar::<VarLenUnicode>(at, name)?.as_str().to_owned())
}

/// Each experiment's acquisitions, the experiments in the order of the index in their names
fn read_results(file: &File) -> Result<IndexMap<String, Dataset>, ResultsError> {
    let mut results: Vec<(String, Dataset)> = Vec::new();
    if !file.link_exists(EXPERIMENTS) {
        return Ok(IndexMap::new());
    }
    let experiments = file.group(EXPERIMENTS)?;
    let mut names = experiments.member_names()?;
    names.sort_unstable();
    for name in names {
        let dataset = read_experiment(&experiments.group(&name)?)?;
        if !dataset.is_empty() {
            results.push((name, dataset));
        }
    }
    // "~10" sorts before "~2" by name, which would pair results with another's readout
    results.sort_by_cached_key(|(name, _)| experiment_order(name));
    Ok(results.into_iter().collect())
}

/// The acquisitions of the experiment's channels, one a group `slot~<channel>`
fn read_experiment(experiment: &Group) -> Result<Dataset, ResultsError> {
    let mut slots = experiment.member_names()?;
    slots.sort_unstable();
    let mut dataset = Dataset::new();
    for slot in slots {
        let Some(channel) = channel_number(&slot) else {
            continue;
        };
        let data = experiment.group(&slot)?.dataset("measurement")?;
        let acquisitions = Acquisitions {
            shape: data.shape(),
            values: data.read_raw()?,
        };
        dataset.insert(channel, acquisitions);
    }
    Ok(dataset)
}

fn channel_number(slot: &str) -> Option<u32> {
    slot.strip_prefix("slot~")?.parse().ok()
}

/// Where the experiment sorts: by the index in its name, and those without one after, by name
fn experiment_order(name: &str) -> (u8, i64, String) {
    let index = match name.rsplit_once(KEY_DELIMITER) {
        Some((_, index)) => index.trim().parse::<i64>().ok(),
        None => None,
    };
    match index {
        Some(index) => (0, index, String::new()),
        None => (1, 0, name.to_owned()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn experiments_sort_by_index_then_unindexed_by_name() {
        let mut names = ["plain", "b~10", "c", "a~2"];

        names.sort_by_key(|name| experiment_order(name));

        assert_eq!(names, ["a~2", "b~10", "c", "plain"]);
    }
}
