// This code is part of qrace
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

use hdf5::plist::group_create::{AttrCreationOrder, LinkCreationOrder};
use hdf5::types::VarLenUnicode;
use hdf5::{Dataset as Hdf5Dataset, File, Group, H5Type, Location};
use indexmap::IndexMap;
use num_complex::Complex64;
use qrace_backend_circuits::CircuitReadout;

use crate::job::{Acquisitions, Dataset, QuantumJob};
use crate::{MeasLevel, MeasReturn, ResultsError, invalid};

const READOUTS_GROUP: &str = "header/readouts";
const EXPERIMENTS: &str = "experiments";
const KEY_DELIMITER: &str = "~";
/// the bits of a register in a file that does not say
const DEFAULT_MEMORY_SLOT_SIZE: i64 = 100;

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

/// Reads the job of a result file
pub fn read_job_from_hdf5(path: &Path) -> Result<QuantumJob, ResultsError> {
    let file = File::open(path)?;
    let tuid = read_string(&file, "tuid")?;
    let meas_return = read_meas_return(&file)?;
    let meas_level = read_meas_level(&file)?;
    let meas_return_cols = read_scalar(&file, "meas_return_cols")?;
    let n_qubits = read_scalar(&file, "n_qubits")?;
    let names = file.attr_names()?;
    let job_id = if has_name(&names, "job_id") {
        Some(read_string(&file, "job_id")?)
    } else {
        None
    };
    let shots = if has_name(&names, "shots") {
        Some(read_scalar(&file, "shots")?)
    } else {
        None
    };
    let memory_slot_size = if has_name(&names, "memory_slot_size") {
        read_scalar(&file, "memory_slot_size")?
    } else {
        DEFAULT_MEMORY_SLOT_SIZE
    };
    let results = read_results(&file)?;
    let readouts = read_readouts(&file)?;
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

/// Writes the job's own values as the file's attributes
fn write_attributes(file: &File, job: &QuantumJob) -> Result<(), ResultsError> {
    write_string(file, "tuid", &job.tuid)?;
    write_scalar(file, "meas_return", &i64::from(job.meas_return))?;
    write_scalar(file, "meas_level", &i64::from(job.meas_level))?;
    write_scalar(file, "meas_return_cols", &job.meas_return_cols)?;
    write_scalar(file, "n_qubits", &job.n_qubits)?;
    write_scalar(file, "memory_slot_size", &job.memory_slot_size)?;
    let Some(job_id) = &job.job_id else {
        return Err(invalid("a job with no job_id cannot be saved"));
    };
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
    let json = qrace_backend_config::pyjson::to_dumps(&job.readouts)
        .map_err(|error| invalid(error.to_string()))?;
    write_string(&readouts, "readouts", &json)
}

/// Writes each experiment's acquisitions, a group per channel
fn write_experiments(file: &File, job: &QuantumJob) -> Result<(), ResultsError> {
    let experiments = create_experiments_group(file)?;
    for (name, dataset) in &job.results {
        let experiment = create_experiment_group(&experiments, name)?;
        for (channel, acquisitions) in dataset {
            let slot = experiment.create_group(&format!("slot{KEY_DELIMITER}{channel}"))?;
            write_acquisitions(&slot, acquisitions)?;
        }
    }
    Ok(())
}

/// Creates the group of the experiments, which tracks their order as h5py leaves it
fn create_experiments_group(file: &File) -> Result<Group, ResultsError> {
    // HDF5 gives each experiment's group the same, but not its channels' groups
    let experiments = file
        .create_group_builder()
        .with_gcpl(|gcpl| {
            gcpl.obj_track_times(false)
                .link_creation_order(LinkCreationOrder::Indexed)
                .attr_creation_order(AttrCreationOrder::Indexed)
        })
        .create(EXPERIMENTS)?;
    Ok(experiments)
}

/// Creates an experiment's group, which tracks its channels' order
fn create_experiment_group(experiments: &Group, name: &str) -> Result<Group, ResultsError> {
    let experiment = experiments
        .create_group_builder()
        .with_gcpl(|gcpl| gcpl.link_creation_order(LinkCreationOrder::Indexed))
        .create(name)?;
    Ok(experiment)
}

/// Writes a channel's IQ points as its `measurement` dataset
fn write_acquisitions(group: &Group, acquisitions: &Acquisitions) -> Result<(), ResultsError> {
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

/// Writes a text as an attribute of a file or a group
fn write_string(at: &Location, name: &str, value: &str) -> Result<(), ResultsError> {
    let value: VarLenUnicode = value.parse().map_err(|error| invalid(format!("{error}")))?;
    write_scalar(at, name, &value)
}

/// Writes one value as an attribute of a file or a group
// generic over `T`: any type HDF5 can hold, such as `i64` or a string
fn write_scalar<T: H5Type>(at: &Location, name: &str, value: &T) -> Result<(), ResultsError> {
    at.new_attr::<T>().create(name)?.write_scalar(value)?;
    Ok(())
}

/// Whether the file has an attribute of this name
fn has_name(names: &[String], name: &str) -> bool {
    names.iter().any(|found| found == name)
}

/// The file's `meas_return`
fn read_meas_return(file: &File) -> Result<MeasReturn, ResultsError> {
    let number = read_scalar::<i64>(file, "meas_return")?;
    MeasReturn::try_from(number).map_err(invalid)
}

/// The file's `meas_level`
fn read_meas_level(file: &File) -> Result<MeasLevel, ResultsError> {
    let number = read_scalar::<i64>(file, "meas_level")?;
    MeasLevel::try_from(number).map_err(invalid)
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
    results.sort_by_cached_key(|(name, _)| get_experiment_order(name));
    Ok(results.into_iter().collect())
}

/// The acquisitions of the experiment's channels, one a group `slot~<channel>`
fn read_experiment(experiment: &Group) -> Result<Dataset, ResultsError> {
    let mut slots = experiment.member_names()?;
    slots.sort_unstable();
    let mut dataset = Dataset::new();
    for slot in slots {
        let Some(channel) = parse_channel_number(&slot) else {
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

/// The channel of a group named `slot~<channel>`
fn parse_channel_number(slot: &str) -> Option<u32> {
    slot.strip_prefix("slot~")?.parse().ok()
}

/// Where the experiment sorts: by the index in its name, and those without one after, by name
fn get_experiment_order(name: &str) -> (u8, i64, String) {
    let index = match name.rsplit_once(KEY_DELIMITER) {
        Some((_, index)) => index.trim().parse::<i64>().ok(),
        None => None,
    };
    match index {
        Some(index) => (0, index, String::new()),
        None => (1, 0, name.to_owned()),
    }
}

/// Where each experiment's acquisitions go, from the header's JSON
fn read_readouts(file: &File) -> Result<Vec<CircuitReadout>, ResultsError> {
    let header = file.group(READOUTS_GROUP)?;
    let json = read_string(&header, "readouts")?;
    serde_json::from_str(&json).map_err(|error| invalid(error.to_string()))
}

/// The text of an attribute
fn read_string(at: &Location, name: &str) -> Result<String, ResultsError> {
    Ok(read_scalar::<VarLenUnicode>(at, name)?.as_str().to_owned())
}

/// The value of an attribute
fn read_scalar<T: H5Type>(at: &Location, name: &str) -> Result<T, ResultsError> {
    Ok(at.attr(name)?.read_scalar()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn experiments_sort_by_index_then_unindexed_by_name() {
        let mut names = ["plain", "b~10", "c", "a~2"];

        names.sort_by_key(|name| get_experiment_order(name));

        assert_eq!(names, ["a~2", "b~10", "c", "plain"]);
    }
}
