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
//
// Modified from tergite_twin/sequencer/setup.py of tergite-twin,
// (C) Copyright Chalmers Next Labs AB 2026, licensed under the Apache License, Version 2.0.

//! What a module and its sequencers hold when a run starts.

use std::collections::BTreeMap;

use num_complex::Complex64;

use super::network::{ADDRESS_COUNT, Counting};
use crate::emulator::qblox::module::ModuleType;
use crate::emulator::qblox::q1asm::Program;

/// The slots that the ids of one cluster's modules take.
pub(crate) const CLUSTER_STRIDE: u32 = 100;

/// A sequencer as it starts a run.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct SequencerSetup {
    pub(crate) index: usize,
    pub(crate) program: Program,
    /// The samples of each waveform, by its index.
    pub(crate) waveforms: BTreeMap<u32, Vec<f64>>,
    pub(crate) weights: BTreeMap<u32, Vec<f64>>,
    /// How many bins each acquisition has, by its index.
    pub(crate) bin_counts: BTreeMap<u32, usize>,
    /// In quarter hertz.
    pub(crate) nco_frequency: i64,
    /// The phase set on the NCO before the run, in phase units.
    pub(crate) nco_offset: i64,
    pub(crate) is_modulated: bool,
    pub(crate) is_demodulated: bool,
    pub(crate) gains: [f64; 2],
    pub(crate) offsets: [f64; 2],
    /// What path 1 is multiplied by, after the NCO, to make up for a mixer that treats the paths unequally.
    pub(crate) correction: Option<Complex64>,
    /// Of an acquisition without weights, in ns.
    pub(crate) integration_length: usize,
    /// The first row of the matrix that turns an integration before it is thresholded.
    pub(crate) rotation: [f64; 2],
    pub(crate) threshold: f64,
    /// How far back the NCO is read to demodulate, in ns.
    pub(crate) demodulation_delay: i64,
    /// The markers, if they are set whatever the program says.
    pub(crate) marker_override: Option<u32>,
    /// The channels each path plays on, path 0 then 1.
    pub(crate) outputs: [Vec<u32>; 2],
    /// The channels each path acquires from.
    pub(crate) inputs: [Vec<u32>; 2],
    /// The address, 1 to 15, that its thresholded results are sent to, and whether they are
    /// inverted first; none if they are not sent.
    pub(crate) trigger_sending: Option<(u8, bool)>,
    /// How it counts the triggers of each address, 1 to 15 at 0 to 14.
    pub(crate) trigger_counting: [Counting; ADDRESS_COUNT],
    /// The input whose triggers `acquire_ttl` counts: the times it rises above the threshold,
    /// as a fraction of full scale.
    pub(crate) ttl_input: u32,
    pub(crate) ttl_threshold: f64,
    /// Whether each trigger of a window steps to the next bin, rather than adding to one.
    pub(crate) is_ttl_stepping: bool,
}

/// The scope of a module: which sequencer starts a trace, and which paths are averaged.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ScopeSetup {
    pub(crate) sequencer: usize,
    pub(crate) is_averaged: [bool; 2],
}

/// A module as it starts a run, with those of its sequencers that run.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ModuleSetup {
    /// Which of the clusters that run together it is in, from 0.
    pub(crate) cluster: usize,
    pub(crate) slot: u32,
    pub(crate) module_type: ModuleType,
    pub(crate) sequencers: Vec<SequencerSetup>,
    /// The frequency of the local oscillator of each RF output, in Hz.
    pub(crate) output_frequencies: [f64; 2],
    /// That of the RF input.
    pub(crate) input_frequency: f64,
    /// In dB, of each RF output.
    pub(crate) output_attenuations: [f64; 2],
    /// Of each baseband output, as a fraction of full scale.
    pub(crate) output_offsets: [f64; 4],
    /// In dB, of the RF input.
    pub(crate) input_attenuation: f64,
    /// In dB, of each baseband input.
    pub(crate) input_gains: [f64; 2],
    pub(crate) scope: ScopeSetup,
}

/// What tells the module in a slot of a cluster apart from the modules of every cluster of a
/// run: its slot, for a module of the first.
pub(crate) fn get_module_id(cluster: usize, slot: u32) -> u32 {
    cluster as u32 * CLUSTER_STRIDE + slot
}

/// The cluster of the module of an id.
pub(crate) fn get_cluster(id: u32) -> usize {
    (id / CLUSTER_STRIDE) as usize
}

impl ModuleSetup {
    /// The id of the module among those of the run.
    pub(crate) fn get_id(&self) -> u32 {
        get_module_id(self.cluster, self.slot)
    }

    /// Whether it has RF connectors, each of which carries both paths of a sequencer.
    pub(crate) fn is_rf(&self) -> bool {
        matches!(self.module_type, ModuleType::QcmRf | ModuleType::QrmRf)
    }
}
