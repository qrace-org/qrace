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

//! What is typed after `alq`. The `derive` lines have clap write the code that reads them, and
//! the comments on the fields are the help it prints.

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "alq",
    version,
    about = "Draws, runs and formats OpenQASM 3 programs"
)]
pub(crate) struct Arguments {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Draws the circuit of a program as text
    Draw {
        /// The program's file, or - to read what is piped in
        file: String,
        /// The most characters a line has, before the drawing goes on below
        #[arg(long, default_value_t = 80, value_name = "CHARACTERS")]
        fold: usize,
        /// Draws lines as long as the circuit
        #[arg(long, conflicts_with = "fold")]
        no_fold: bool,
        /// A value for an input of the program. Given once for each input
        #[arg(long = "input", value_name = "NAME=VALUE")]
        inputs: Vec<String>,
    },
    /// Simulates a program with exact gates, and counts what it measures
    Run {
        /// The program's file, or - to read what is piped in
        file: String,
        /// How many times the program is run
        #[arg(long, default_value_t = 1024)]
        shots: u64,
        /// What the random numbers start from: the same seed counts the same
        #[arg(long)]
        seed: Option<u64>,
        /// The most qubits simulated: each one more doubles the memory, and 28 take 4 GiB
        #[arg(long, default_value_t = 28)]
        max_qubits: usize,
        /// A value for an input of the program. Given once for each input
        #[arg(long = "input", value_name = "NAME=VALUE")]
        inputs: Vec<String>,
    },
    /// Writes a program a statement a line. Comments are not kept
    Fmt {
        /// The program's file, or - to read what is piped in
        file: String,
    },
}
