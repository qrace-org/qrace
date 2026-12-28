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

//! Text for C: strings that end at a zero byte, one or an array of them.

use std::ffi::{CString, c_char};

use rfqontrol_tuner::Error;

use crate::get_start;

/// An array of strings that C reads through one pointer.
pub(crate) struct Texts {
    /// Owns the strings that `pointers` points to.
    _texts: Vec<CString>,
    pointers: Vec<*const c_char>,
}

// Rust takes no type with a raw pointer to be safe to send to another thread, or to read from several.
// SAFETY: the pointers are to strings on the heap that `Texts` owns and never changes.
unsafe impl Send for Texts {}
// SAFETY: as above.
unsafe impl Sync for Texts {}

impl Texts {
    pub(crate) fn new(texts: &[String]) -> Result<Self, Error> {
        let mut owned = Vec::new();
        for text in texts {
            owned.push(get_c_string(text)?);
        }
        Ok(Self {
            // A string stays where it is on the heap as `owned` moves into `_texts`.
            pointers: owned.iter().map(|text| text.as_ptr()).collect(),
            _texts: owned,
        })
    }

    pub(crate) fn as_ptr(&self) -> *const *const c_char {
        get_start(&self.pointers)
    }

    pub(crate) fn len(&self) -> usize {
        self.pointers.len()
    }
}

/// Text for C, which ends at a zero byte, so cannot hold one.
pub(crate) fn get_c_string(text: &str) -> Result<CString, Error> {
    CString::new(text).map_err(|_| Error::invalid_input(format!("{text:?} holds a zero byte")))
}
