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

//! Compiling a node's programs, running them on the clusters and reading what they measured.

use std::collections::BTreeMap;

use num_complex::Complex64;
use qrace_control::qblox::{AcquisitionResult, AcquisitionValues, Cluster, CompiledInstructions};
use qrace_control::spirack::SpiDac;

use crate::device_file::{self, Readout, get_device_file_with};
use crate::nodes::Node;
use crate::state::Record;
use crate::{Error, ErrorKind};

use super::Session;
use super::program::{Program, compile};
use super::stop::lock;
use super::sweeps::{
    Sweeps, get_inputs, get_outer_points, get_point_count, get_run_name, get_run_records,
    get_run_sweeps, get_sweeps,
};

/// The bits each node's program measures into.
const MEASURED: &str = "measured";
/// The acquisitions a QRM's sequencers hold together, each repetition of each point one.
const MAX_BINS: u64 = 3_000_000;

/// What a node measured of its elements, and the device file of its first run.
pub(super) struct Measured {
    pub(super) sweeps: Vec<Sweeps>,
    pub(super) values: Vec<Vec<Complex64>>,
    pub(super) device_file: String,
}

/// A node's runs, compiled: each element's sweeps, the programs, the points of a run, and the first device file.
pub(super) struct Prepared {
    pub(super) sweeps: Vec<Sweeps>,
    pub(super) compiled: Vec<Program>,
    pub(super) count: usize,
    pub(super) device_file: String,
}

impl Session {
    /// Compiles the node's runs for `records`, each before any runs, and runs them: at each step of the
    /// `biases`, each a coupler's DAC and its currents, all of them once. The caller puts the currents back.
    /// `couplers` are between the qubits of `records`, each between two in a row: the first its control and
    /// the second its target. `outer`, if given, are the points of the first sweep, an outer one, to run, in
    /// that order.
    pub(super) fn measure(
        &mut self,
        node: &Node,
        records: &[(String, Record)],
        couplers: &[(String, Record)],
        biases: &[(SpiDac, Vec<f64>)],
        outer: Option<&[usize]>,
    ) -> Result<Measured, Error> {
        let prepared = self.prepare(node, records, couplers, outer)?;
        self.run_prepared(node, &prepared, biases)
    }

    /// Runs a node's compiled programs, as [`Self::measure`] does once it has compiled them.
    pub(super) fn run_prepared(
        &mut self,
        node: &Node,
        prepared: &Prepared,
        biases: &[(SpiDac, Vec<f64>)],
    ) -> Result<Measured, Error> {
        let mut values = vec![Vec::new(); prepared.sweeps.len()];
        // One run without biases; with them, one for each of their currents.
        let steps = match biases.first() {
            Some((_, currents)) => currents.len(),
            None => 1,
        };
        self.add_usage(prepared, steps)?;
        for step in 0..steps {
            self.set_biases(biases, step)?;
            for program in &prepared.compiled {
                let results = self.run(program)?;
                keep_measured(node, &results, prepared.count, &mut values)?;
            }
        }
        Ok(Measured {
            sweeps: prepared.sweeps.clone(),
            values,
            device_file: prepared.device_file.clone(),
        })
    }

    /// Compiles the node's runs, with the arguments of [`Self::measure`], and runs none.
    pub(super) fn prepare(
        &mut self,
        node: &Node,
        records: &[(String, Record)],
        couplers: &[(String, Record)],
        outer: Option<&[usize]>,
    ) -> Result<Prepared, Error> {
        let sweeps = get_sweeps(node, records, &self.config)?;
        let repetitions = self.get_repetitions(node, records)?;
        let outer = match outer {
            Some(points) => points.iter().map(|point| vec![*point]).collect(),
            None => get_outer_points(node, &sweeps),
        };
        let inner: Vec<Sweeps> = get_run_sweeps(node, &sweeps, &outer[0]);
        check_bins(node, &inner, repetitions)?;
        // Each outer point is compiled before any runs, so that a program that does not compile runs
        // nothing.
        let device_files = get_device_files(node, records, couplers, &sweeps, &outer)?;
        let mut compiled = Vec::new();
        for (point, device_file) in outer.iter().zip(&device_files) {
            let run_sweeps = get_run_sweeps(node, &sweeps, point);
            let run_records = get_run_records(node, records, &sweeps, point);
            let inputs = get_inputs(node, &run_records, &run_sweeps)?;
            let program = compile(
                node,
                &run_sweeps,
                &inputs,
                device_file,
                repetitions,
                &self.config,
            )
            .map_err(|error| name_run(node, &run_sweeps, error))?;
            compiled.push(program);
        }
        Ok(Prepared {
            count: get_point_count(&inner),
            sweeps,
            compiled,
            // The run's folder keeps the device file of the first run.
            device_file: device_files.into_iter().next().expect("a node has a run"),
        })
    }

    /// Sets each bias to its current at `step`, unless the tune was stopped.
    fn set_biases(&mut self, biases: &[(SpiDac, Vec<f64>)], step: usize) -> Result<(), Error> {
        for (dac, currents) in biases {
            if lock(&self.tuning).is_stopped {
                return Err(Error::new(
                    ErrorKind::Stopped,
                    format!("the tune was stopped at the current {}", currents[step]),
                ));
            }
            self.get_rack()?
                .set_current(dac.module, dac.dac, currents[step])?;
        }
        Ok(())
    }

    /// Runs the instructions of each cluster, all prepared before any starts, and gathers their results.
    fn run(&mut self, program: &Program) -> Result<BTreeMap<String, AcquisitionResult>, Error> {
        self.check_connected(&program.instructions)?;
        self.start(&program.instructions)?;
        self.wait_for_results(program)
    }

    /// That the session is connected to each cluster the instructions are for.
    fn check_connected(&self, compiled: &CompiledInstructions) -> Result<(), Error> {
        for name in compiled.clusters.keys() {
            if !self.clusters.contains_key(name) {
                return Err(Error::invalid_input(format!(
                    "the hardware configuration's cluster {name} has no address"
                )));
            }
        }
        Ok(())
    }

    /// Prepares every cluster with its instructions, then starts them.
    fn start(&mut self, compiled: &CompiledInstructions) -> Result<(), Error> {
        for (name, instructions) in &compiled.clusters {
            self.get_cluster(name).prepare(instructions)?;
        }
        for (name, instructions) in &compiled.clusters {
            self.get_cluster(name).start(instructions)?;
        }
        Ok(())
    }

    /// The results of every cluster, each waited for as long as the program plays, and the timeout beyond.
    fn wait_for_results(
        &mut self,
        program: &Program,
    ) -> Result<BTreeMap<String, AcquisitionResult>, Error> {
        let mut results = BTreeMap::new();
        for (name, instructions) in &program.instructions.clusters {
            let limit = program.duration + self.config.timeout;
            let cluster = self.get_cluster(name);
            cluster.wait_done(instructions, limit)?;
            results.extend(cluster.get_results(instructions)?);
        }
        Ok(results)
    }

    /// The cluster of a name that [`Self::check_connected`] has found among the session's.
    fn get_cluster(&mut self, name: &str) -> &mut Cluster {
        self.clusters.get_mut(name).expect("checked above")
    }
}

/// The device file of each run, one for each point of `outer`.
fn get_device_files(
    node: &Node,
    records: &[(String, Record)],
    couplers: &[(String, Record)],
    sweeps: &[Sweeps],
    outer: &[Vec<usize>],
) -> Result<Vec<String>, Error> {
    let mut device_files = Vec::new();
    for point in outer {
        let records = get_run_records(node, records, sweeps, point);
        device_files.push(get_run_device_file(&records, couplers)?);
    }
    Ok(device_files)
}

/// Appends to each element's `values` what one run of `count` points measured of it.
fn keep_measured(
    node: &Node,
    results: &BTreeMap<String, AcquisitionResult>,
    count: usize,
    values: &mut [Vec<Complex64>],
) -> Result<(), Error> {
    for (element, values) in values.iter_mut().enumerate() {
        if node.keeps_shots {
            for point in 0..count {
                values.extend_from_slice(get_shots(results, element * count + point)?);
            }
        } else {
            values.extend_from_slice(get_averages(results, element, count)?);
        }
    }
    Ok(())
}

/// Each repetition's measurement into a bit of `measured`.
// The values returned are the results' own, borrowed: they are copied only into the dataset.
fn get_shots(
    results: &BTreeMap<String, AcquisitionResult>,
    bit: usize,
) -> Result<&[Complex64], Error> {
    let label = format!("{MEASURED}[{bit}]");
    if let Some(result) = results.get(&label)
        && let AcquisitionValues::Iq(values) = &result.values
        && !values.is_empty()
    {
        return Ok(values);
    }
    Err(Error::new(
        ErrorKind::Protocol,
        format!("nothing was measured into {label}"),
    ))
}

/// What the instrument averaged over the repetitions of the program's `element`-th qubit, which a `measure`
/// with no bit keeps under the qubit's name: one value a point, in the order the program measures them.
fn get_averages(
    results: &BTreeMap<String, AcquisitionResult>,
    element: usize,
    count: usize,
) -> Result<&[Complex64], Error> {
    let label = format!("q{element}");
    let result = results.get(&label).ok_or_else(|| {
        Error::new(
            ErrorKind::Protocol,
            format!("nothing was measured of {label}"),
        )
    })?;
    match &result.values {
        AcquisitionValues::Iq(values) if values.len() == count => Ok(values),
        AcquisitionValues::Iq(values) => Err(Error::new(
            ErrorKind::Protocol,
            format!(
                "{label} has {} averaged values, not one for each of its {count} points",
                values.len()
            ),
        )),
        _ => Err(Error::new(
            ErrorKind::Protocol,
            format!("{label} was not measured as points in the IQ plane"),
        )),
    }
}

/// That a run of the `inner` sweeps keeps no more acquisitions than a module holds.
fn check_bins(node: &Node, inner: &[Sweeps], repetitions: u32) -> Result<(), Error> {
    // A node that keeps its shots has a bin for each; one that does not, a bin a point, which the instrument
    // averages the repetitions into.
    let kept = if node.keeps_shots { repetitions } else { 1 };
    let bins = inner.len() as u64 * get_point_count(inner) as u64 * u64::from(kept);
    if bins > MAX_BINS {
        return Err(Error::invalid_input(format!(
            "it would keep {bins} acquisitions, over the {MAX_BINS} a module holds: \
             sweep fewer points or repeat fewer times"
        )));
    }
    Ok(())
}

/// The device file of one run: its qubits' records, and each coupler between two of them in a row.
fn get_run_device_file(
    records: &[(String, Record)],
    couplers: &[(String, Record)],
) -> Result<String, Error> {
    let mut pairs = Vec::new();
    for (index, (name, record)) in couplers.iter().enumerate() {
        pairs.push(device_file::Coupler {
            name,
            record,
            control: 2 * index,
            target: 2 * index + 1,
        });
    }
    get_device_file_with(records, &pairs, Readout::Iq)
}

/// Names the run in a compile error, where the node has more than one.
fn name_run(node: &Node, run_sweeps: &[Sweeps], error: Error) -> Error {
    if node.outer_sweeps == 0 {
        return error;
    }
    Error::new(
        error.kind,
        format!(
            "the run of {}: {}",
            get_run_name(node, run_sweeps),
            error.message
        ),
    )
}
