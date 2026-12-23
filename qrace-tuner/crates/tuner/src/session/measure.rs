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

//! Compiling a node's programs, running them on the clusters and reading what they measured.

use std::collections::BTreeMap;

use num_complex::Complex64;
use rfqontrol::qblox::{AcquisitionResult, AcquisitionValues};

use crate::config::SpiDac;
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

    /// Runs programs compiled by `prepare`, at each step of the `biases`.
    pub(super) fn run_prepared(
        &mut self,
        node: &Node,
        prepared: &Prepared,
        biases: &[(SpiDac, Vec<f64>)],
    ) -> Result<Measured, Error> {
        let mut values = vec![Vec::new(); prepared.sweeps.len()];
        let steps = biases.first().map_or(1, |(_, currents)| currents.len());
        for step in 0..steps {
            self.measure_step(
                node,
                &prepared.compiled,
                biases,
                step,
                prepared.count,
                &mut values,
            )?;
        }
        Ok(Measured {
            sweeps: prepared.sweeps.clone(),
            values,
            device_file: prepared.device_file.clone(),
        })
    }

    /// Compiles the node's runs for `records`, each before any runs: of each point of its outer sweeps, or
    /// those of the first at `outer`.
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
        // A node that keeps its shots has a bin for each; one that does not, a bin a point, which the
        // instrument averages the repetitions into.
        let kept = if node.keeps_shots { repetitions } else { 1 };
        let bins = inner.len() as u64 * get_point_count(&inner) as u64 * u64::from(kept);
        if bins > MAX_BINS {
            return Err(Error::invalid_input(format!(
                "it would keep {bins} acquisitions, over the {MAX_BINS} a module holds: \
                 sweep fewer points or repeat fewer times"
            )));
        }
        // Each outer point is compiled before any runs, so that a program that does not compile runs
        // nothing.
        let device_files = (outer.iter())
            .map(|point| {
                let couplers: Vec<device_file::Coupler> = (couplers.iter().enumerate())
                    .map(|(index, (name, record))| device_file::Coupler {
                        name,
                        record,
                        control: 2 * index,
                        target: 2 * index + 1,
                    })
                    .collect();
                let records = get_run_records(node, records, &sweeps, point);
                get_device_file_with(&records, &couplers, Readout::Iq)
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let compiled = (outer.iter().zip(&device_files))
            .map(|(point, device_file)| {
                let run_sweeps = get_run_sweeps(node, &sweeps, point);
                let run_records = get_run_records(node, records, &sweeps, point);
                let inputs = get_inputs(node, &run_records, &run_sweeps)?;
                compile(
                    node,
                    &run_sweeps,
                    &inputs,
                    device_file,
                    repetitions,
                    &self.config,
                )
                .map_err(|error| match node.outer_sweeps {
                    0 => error,
                    _ => Error::new(
                        error.kind,
                        format!(
                            "the run of {}: {}",
                            get_run_name(node, &run_sweeps),
                            error.message
                        ),
                    ),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        Ok(Prepared {
            count: get_point_count(&inner),
            sweeps,
            compiled,
            // The run's folder keeps the device file of the first run.
            device_file: device_files.into_iter().next().expect("a node has a run"),
        })
    }

    /// Sets each bias to its current at `step`, unless the tune was stopped, and runs each program once.
    fn measure_step(
        &mut self,
        node: &Node,
        compiled: &[Program],
        biases: &[(SpiDac, Vec<f64>)],
        step: usize,
        count: usize,
        values: &mut [Vec<Complex64>],
    ) -> Result<(), Error> {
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
        for compiled in compiled {
            let results = self.run(compiled)?;
            for (element, values) in values.iter_mut().enumerate() {
                if node.keeps_shots {
                    for point in 0..count {
                        values.extend_from_slice(get_shots(&results, element * count + point)?);
                    }
                } else {
                    values.extend_from_slice(get_averages(&results, element, count)?);
                }
            }
        }
        Ok(())
    }

    /// Runs the instructions of each cluster, all prepared before any starts, and gathers their results.
    /// Each cluster is waited for as long as the program plays, and the timeout beyond.
    fn run(&mut self, program: &Program) -> Result<BTreeMap<String, AcquisitionResult>, Error> {
        let compiled = &program.instructions;
        for name in compiled.clusters.keys() {
            if !self.clusters.contains_key(name) {
                return Err(Error::invalid_input(format!(
                    "the hardware configuration's cluster {name} has no address"
                )));
            }
        }
        for (name, instructions) in &compiled.clusters {
            self.clusters
                .get_mut(name)
                .expect("checked above")
                .prepare(instructions)?;
        }
        for (name, instructions) in &compiled.clusters {
            self.clusters
                .get_mut(name)
                .expect("checked above")
                .start(instructions)?;
        }
        let mut results = BTreeMap::new();
        for (name, instructions) in &compiled.clusters {
            let cluster = self.clusters.get_mut(name).expect("checked above");
            cluster.wait_done(instructions, program.duration + self.config.timeout)?;
            results.extend(cluster.get_results(instructions)?);
        }
        Ok(results)
    }
}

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

/// Each repetition's measurement into a bit of `measured`.
fn get_shots(
    results: &BTreeMap<String, AcquisitionResult>,
    bit: usize,
) -> Result<&[Complex64], Error> {
    let label = format!("{MEASURED}[{bit}]");
    let missing = || {
        Error::new(
            ErrorKind::Protocol,
            format!("nothing was measured into {label}"),
        )
    };
    let result = results.get(&label).ok_or_else(missing)?;
    match &result.values {
        AcquisitionValues::Iq(values) if !values.is_empty() => Ok(values),
        _ => Err(missing()),
    }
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
