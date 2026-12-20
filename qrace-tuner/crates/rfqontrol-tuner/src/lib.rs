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

//! Tunes up a chip of transmons and tunable couplers: it measures, fits and keeps what it finds, node by
//! node, until the device is calibrated.
//!
//! The fitting layer, which knows nothing of nodes, is [`fit`].

mod error;
pub mod nodes;

use std::collections::BTreeMap;

pub use error::{Error, ErrorKind};
pub use rfqontrol_tuner_fit as fit;
pub use rfqontrol_tuner_fit::Fit;

/// What an analysis found of one element, by name: tergite-tuner's names.
pub type Fits = BTreeMap<String, Fit>;
