// This code is part of rfqontrol.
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

mod common;

use std::ffi::CStr;
use std::ptr;

use common::get_last_error;
use rfqontrol_ffi::*;

#[test]
fn the_version_is_that_of_the_crate() {
    let mut version = ptr::null_mut();
    // SAFETY: `version` can be written to, and what it is given is read and freed once.
    unsafe {
        assert_eq!(rfq_get_version(&mut version), RfqStatus::RFQ_OK);
        let text = CStr::from_ptr(version).to_str().unwrap().to_owned();
        rfq_free_string(version);
        assert_eq!(text, env!("CARGO_PKG_VERSION"));
    }
}

#[test]
fn a_version_with_nowhere_to_go_is_refused() {
    // SAFETY: the function takes null for a failure.
    let status = unsafe { rfq_get_version(ptr::null_mut()) };

    assert_eq!(status, RfqStatus::RFQ_INVALID_INPUT);
    assert_eq!(get_last_error(), "invalid input: 'version' is null");
}
