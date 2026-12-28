// This code is part of alqontrol.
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

//! Prints the URL of a stand-in, and keeps it running until the standard input ends, as it does
//! when the test that started it stops.

use std::io::{self, Read};

fn main() -> io::Result<()> {
    println!("{}", alqontrol_stand_in::start()?);
    io::stdin().read_to_end(&mut Vec::new())?;
    Ok(())
}
