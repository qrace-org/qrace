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

//! Talking to a Qblox cluster over its SCPI port. Knows nothing of schedules.

mod acquisition;
mod cluster;
mod identity;
mod parameters;
mod run_control;
mod scpi;
mod sequence;
mod sequence_file;
mod status;

pub use acquisition::{Acquisition, AcquisitionData, Bins, Integration, Scope, ScopePath};
pub use cluster::Cluster;
pub(crate) use cluster::Oscillator;
pub use identity::{Identity, Module, ScpiVersion, has_acquisitions, has_waveforms, is_timetag};
pub(crate) use parameters::NCO_FREQUENCY;
pub use parameters::{ChannelMap, ModuleParameter};
pub use run_control::RunControl;
pub use sequence::{AcquisitionSpec, Sequence, Waveform};
pub use status::{SequencerStates, SequencerStatus, SequencerStatuses, is_running};
