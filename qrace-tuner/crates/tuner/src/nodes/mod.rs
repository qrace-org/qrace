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

//! The calibration nodes, each a folder: its program, its sweep and its analysis.

pub mod all_xy;
mod coherence;
pub(crate) mod common;
pub mod coupler_dc_spectroscopy;
pub mod coupler_spectroscopy;
pub mod cz;
mod graph;
pub mod motzoi_12_parameter;
pub mod motzoi_parameter;
pub mod n_rabi_12_oscillations;
pub mod n_rabi_oscillations;
pub mod punchout;
pub mod purity_benchmarking;
pub mod qubit_01_spectroscopy;
pub mod qubit_12_spectroscopy;
pub mod qubit_bring_up_spectroscopy;
pub mod rabi_oscillations;
pub mod rabi_oscillations_12;
pub mod ramsey_correction;
pub mod ramsey_correction_12;
pub mod randomized_benchmarking;
mod repetitions;
pub mod resonator_spectroscopy;
pub mod resonator_spectroscopy_1;
pub mod resonator_spectroscopy_2;
pub mod ro_amplitude_three_state_optimization;
pub mod ro_amplitude_two_state_optimization;
pub mod ro_frequency_three_state_optimization;
pub mod ro_frequency_two_state_optimization;
pub mod t1;
pub mod t2;
pub mod t2_echo;
pub mod three_state_discrimination;
pub mod zz_coupling;

pub use common::get_projection;
pub use graph::Graph;

use crate::config::DeviceConfig;
use crate::fit::Dataset;
use crate::state::Record;
use crate::{Error, Fits};
use common::VARIABLE_PREFIX;

/// A node, as data.
///
/// Each node is a constant of this struct: its functions are plain function pointers, and `'static` marks what
/// is written into the program itself, so a node can be passed about without copying or freeing it.
///
/// Its program sweeps each element through its points as an `input`, and measures each point into the bit
/// `measured[element * points + point]`. Its inputs are `elements`, `points`, and the sweep: an array of
/// each element's points, under the name of the sweep.
#[derive(Debug, Clone, Copy)]
pub struct Node {
    pub name: &'static str,
    /// What the node calibrates: a qubit, or a coupler by its two qubits.
    pub element: Element,
    /// The program's OpenQASM 3, which includes the device file.
    pub program: &'static str,
    /// The names of the sweeps, the outermost first: each is an input of the program, and the start of an
    /// axis of each element in the dataset.
    pub sweeps: &'static [&'static str],
    /// How many of the first sweeps are outer: the program is compiled and run once for each of their
    /// points, given as a sweep of that one point, so that a run's points are only the inner sweeps'.
    pub outer_sweeps: usize,
    /// The device state's field each outer sweep sets, for each run: the device file is written with the
    /// sweep's point in it, as qblox-scheduler's overrides of an operation's values.
    pub outer_fields: &'static [(&'static str, &'static str)],
    /// Fields the node's device file reads from other fields of the device state, `(field, from)`, as the
    /// nodes of the transition from 1 to 2 read out at `extended_clock_freqs:readout_1`. Each `from` is in
    /// `needs`.
    pub reads_from: &'static [(&'static str, &'static str)],
    /// The nodes it runs after, for an element.
    pub depends_on: &'static [&'static str],
    /// The values of the device state its program's gates need, which each element must have.
    pub needs: &'static [&'static str],
    /// How many times the program runs, unless the `all` section of the node configuration says
    /// `repetitions`.
    pub repetitions: u32,
    /// Whether the dataset keeps each repetition, a shot, over an axis `shots<element>` after the sweeps', in
    /// place of their mean.
    pub keeps_shots: bool,
    /// Values of the device state the analysis reads, each a number the node needs: the dataset keeps each
    /// element's in its variable's attributes, so that the dataset is analysed again on its own.
    pub keeps_fields: &'static [&'static str],
    /// The program's inputs besides its sweeps, for one run: each an array of the element's numbers, from its
    /// record and the run's points of each sweep. The program is given each as an array over the elements, as
    /// long as the longest element's and padded with 0, and its length as `<name>_points`.
    pub get_inputs: Option<GetInputs>,
    /// The node's own settings, which the node configuration may give. Any other value it gives must be one
    /// of the element's.
    pub settings: &'static [&'static str],
    /// An element's points of each sweep, from its record and the device configuration.
    pub get_points:
        fn(element: &str, record: &Record, device: &DeviceConfig) -> Result<Points, Error>,
    /// One element's fits, from the dataset.
    pub analyse: fn(dataset: &Dataset, element: &str) -> Result<Fits, Error>,
    /// The field of the device state each fit is stored in. A fit not named is not stored. A list, such as a
    /// coupler's crossings, is the fits `<fit>[]`, its length, and `<fit>[<index>]`, each item, and is
    /// stored as an array.
    pub stored: &'static [(&'static str, &'static str)],
}

/// What a node calibrates.
#[derive(Debug, Clone, Copy)]
pub enum Element {
    Qubit,
    /// A coupler, which the node measures by its control and its target qubit, each with its own sweeps. The
    /// coupler's currents, from its record, are an external sweep: the SPI rack is set to each before the
    /// node's runs at it, and put back after the last, however the node ends. They are the first axis of
    /// each of its qubits in the dataset, `dc_currents`.
    Coupler {
        get_currents: fn(coupler: &str, record: &Record) -> Result<Vec<f64>, Error>,
        /// How the node measures a part of its grid, if it can.
        search: Option<Search>,
    },
    /// A coupler, which the node does not measure: it fits what the coupler's other nodes stored, which its
    /// dataset keeps in its qubits' attributes, as a coupler node's, over no points.
    CouplerFit,
}

impl Element {
    /// Whether the node calibrates a coupler.
    pub fn is_coupler(&self) -> bool {
        !matches!(self, Element::Qubit)
    }
}

/// A search that measures a part of a node's grid along one axis: every `stride`-th point and the last,
/// then more as its [`Strategy`] says, until there are none to add. The coupler's `search` sets the
/// strategy and its `coarse_stride` the stride. The analysis is the node's own, of the points measured.
#[derive(Debug, Clone, Copy)]
pub struct Search {
    pub axis: SearchAxis,
    pub stride: usize,
    pub strategy: Strategy,
    /// Of the dataset of the points measured so far, the intervals of the axis, each between two neighbouring
    /// points, that may hold what the analysis looks for. `step` is the grid's step along the axis.
    pub refine: Refine,
    /// Of the dataset of the first pass, where along the axis what the analysis looks for is predicted to
    /// be: the `fit` strategy measures the grid's points within `stride` steps of each.
    pub predict: fn(dataset: &Dataset, coupler: &str) -> Result<Vec<f64>, Error>,
    /// Of the dataset of the points measured so far, each of the coupler's levels the analysis follows along
    /// the axis: `adaptive`'s sweep of the currents steps by them.
    pub get_levels: fn(dataset: &Dataset, coupler: &str) -> Result<Vec<Levels>, Error>,
    /// For a search of the outer sweep: of a dataset over a part of the currents, the one the analysis would
    /// keep. A sweep of many currents then measures every `stride`-th first, and goes on near that one.
    pub find_current: Option<FindCurrent>,
    /// For a search of the currents that follows each qubit: the field of its record that its last sweep is
    /// around. At each current the sweep is moved to where `get_levels` found the qubit at the nearest current.
    pub follows: Option<&'static str>,
}

/// The current a node's analysis would keep, of those in a dataset.
pub type FindCurrent = fn(dataset: &Dataset, coupler: &str) -> Result<f64, Error>;

/// A level the analysis follows along a search's axis: its frequency at each point measured, NaN where it is
/// not found, and the jump the analysis looks for between neighbours of the grid.
#[derive(Debug, Clone, PartialEq)]
pub struct Levels {
    pub found: Vec<f64>,
    pub threshold: f64,
}

/// A search's flags: of a dataset, a coupler and the grid's step, intervals of the axis.
pub type Refine = fn(dataset: &Dataset, coupler: &str, step: f64) -> Result<Vec<[f64; 2]>, Error>;

/// How a search picks the points it measures after its first pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Strategy {
    /// The whole grid, as tergite-tuner's.
    Grid,
    /// Every point between two neighbours `refine` flags, pass by pass.
    Coarse,
    /// Over the currents, one rising sweep, by single steps of the grid where a level moves and by `stride`
    /// where it does not; then, as `coarse`, any interval `refine` still flags. Over an outer sweep, the point
    /// midway between two neighbours `refine` flags, pass by pass.
    Adaptive,
    /// The points `predict` gives, from a model fitted to the first pass; `coarse` if it does not fit.
    Fit,
}

impl Strategy {
    /// Each strategy by the name a coupler's `search` gives it.
    pub const NAMES: [(&str, Strategy); 4] = [
        ("grid", Strategy::Grid),
        ("coarse", Strategy::Coarse),
        ("adaptive", Strategy::Adaptive),
        ("fit", Strategy::Fit),
    ];
}

/// The axis a search measures a part of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SearchAxis {
    /// The coupler's currents.
    Currents,
    /// The first sweep, an outer one, at a single current.
    Outer,
}

/// An element's points of each sweep of a node, the outermost first.
pub type Points = Vec<Vec<f64>>;

/// A node's inputs for one element and run, by name.
pub type GetInputs = fn(
    element: &str,
    record: &Record,
    points: &[Vec<f64>],
) -> Result<Vec<(&'static str, Vec<f64>)>, Error>;

/// The most points a node sweeps for an element.
pub const MAX_POINTS: f64 = 1_000.0;

/// The nodes this library runs.
pub const NODES: [&Node; 36] = [
    &resonator_spectroscopy::NODE,
    &qubit_01_spectroscopy::NODE,
    &rabi_oscillations::NODE,
    &ramsey_correction::NODE,
    &motzoi_parameter::NODE,
    &n_rabi_oscillations::NODE,
    &all_xy::NODE,
    &resonator_spectroscopy_1::NODE,
    &qubit_bring_up_spectroscopy::NODE,
    &punchout::NODE,
    &ro_frequency_two_state_optimization::NODE,
    &ro_amplitude_two_state_optimization::NODE,
    &qubit_12_spectroscopy::NODE,
    &rabi_oscillations_12::NODE,
    &ramsey_correction_12::NODE,
    &motzoi_12_parameter::NODE,
    &n_rabi_12_oscillations::NODE,
    &resonator_spectroscopy_2::NODE,
    &ro_frequency_three_state_optimization::NODE,
    &ro_amplitude_three_state_optimization::NODE,
    &three_state_discrimination::NODE,
    &randomized_benchmarking::NODE,
    &t1::NODE,
    &t2::NODE,
    &t2_echo::NODE,
    &purity_benchmarking::NODE,
    &coupler_spectroscopy::RESONATOR_SPECTROSCOPY_VS_CURRENT,
    &coupler_spectroscopy::COUPLER_ANTICROSSING,
    &coupler_spectroscopy::QUBIT_SPECTROSCOPY_VS_CURRENT,
    &coupler_dc_spectroscopy::NODE,
    &zz_coupling::NODE,
    &cz::CZ_PARAMETRIZATION,
    &cz::CZ_CHEVRON,
    &cz::CZ_CALIBRATION,
    &cz::CZ_LOCAL_PHASES,
    &cz::CZ_RB,
];

/// This library's node called `name`; any other name is an error.
pub fn get_node(name: &str) -> Result<&'static Node, Error> {
    Graph::default().get_node(name)
}

/// `target` and the nodes it depends on in this library's graph, each after those it depends on.
pub fn get_ancestors(target: &str) -> Result<Vec<&'static Node>, Error> {
    Graph::default().get_ancestors(target)
}

/// What `node` finds of `element` in `dataset`, such as one it measured or one recorded by tergite-tuner.
pub fn analyse(node: &str, dataset: &Dataset, element: &str) -> Result<Fits, Error> {
    get_node(node)?.analyse_dataset(dataset, element)
}

impl Node {
    /// Whether the node measures a coupler at or around its parking current: a coupler node but those that
    /// sweep currents of their own, from `current_start` to `current_stop`.
    pub fn is_parked(&self) -> bool {
        matches!(self.element, Element::Coupler { .. }) && !self.settings.contains(&"current_start")
    }

    /// The node's analysis of `element` in `dataset`, once its variable is over the node's sweeps in their
    /// order; a fit whose value is not finite fails it.
    pub fn analyse_dataset(&self, dataset: &Dataset, element: &str) -> Result<Fits, Error> {
        self.check_axes(dataset, element)?;
        let fits = (self.analyse)(dataset, element)?;
        if let Some((fit, value)) = fits.iter().find(|(_, fit)| !fit.value.is_finite()) {
            return Err(Error::analysis_failed(format!(
                "{} found {fit} {} for {element}: the data are not finite or say nothing of it",
                self.name, value.value
            )));
        }
        Ok(fits)
    }

    /// That the element's variable, if the dataset has one, is over the node's sweeps in their order, then its
    /// shots if the node keeps them.
    fn check_axes(&self, dataset: &Dataset, element: &str) -> Result<(), Error> {
        let name = format!("{VARIABLE_PREFIX}{element}");
        let Some(variable) = dataset.variables.get(&name) else {
            return Ok(());
        };
        let mut expected: Vec<String> = (self.sweeps.iter())
            .map(|sweep| format!("{sweep}{element}"))
            .collect();
        if self.keeps_shots {
            expected.push(format!("shots{element}"));
        }
        if variable.axes != expected {
            return Err(Error::invalid_input(format!(
                "{name} is over {:?}, where {} analyses one over {expected:?}",
                variable.axes, self.name
            )));
        }
        Ok(())
    }
}
