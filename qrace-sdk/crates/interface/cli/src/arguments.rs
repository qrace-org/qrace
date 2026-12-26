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

use clap::{Args, Parser, Subcommand};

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
    /// Draws the circuit of a program, as text or as SVG
    Draw(DrawArguments),
    /// Simulates a program, and counts what it measures
    Run(RunArguments),
    /// Writes a program a statement a line. Comments are not kept
    Fmt {
        /// The program's file, or - to read what is piped in
        file: String,
    },
}

#[derive(Args)]
pub(crate) struct DrawArguments {
    /// The program's file, or - to read what is piped in
    pub(crate) file: String,
    /// The most a line has before the drawing goes on below: 80 characters of text, or 25
    /// columns of an SVG
    #[arg(long, value_name = "WIDTH")]
    pub(crate) fold: Option<usize>,
    /// Draws lines as long as the circuit
    #[arg(long, conflicts_with = "fold")]
    pub(crate) no_fold: bool,
    /// Draws an SVG, for a page, in place of text
    #[arg(long)]
    pub(crate) svg: bool,
    /// A value for an input of the program. Given once for each input
    #[arg(long = "input", value_name = "NAME=VALUE")]
    pub(crate) inputs: Vec<String>,
}

#[derive(Args)]
pub(crate) struct RunArguments {
    /// The program's file, or - to read what is piped in
    pub(crate) file: String,
    /// How many times the program is run
    #[arg(long, default_value_t = 1024)]
    pub(crate) shots: u64,
    /// What the random numbers start from: the same seed counts the same
    #[arg(long)]
    pub(crate) seed: Option<u64>,
    /// The most qubits simulated: each one more doubles the memory, and 28 take 4 GiB
    #[arg(long, default_value_t = 28)]
    pub(crate) max_qubits: usize,
    /// A value for an input of the program. Given once for each input
    #[arg(long = "input", value_name = "NAME=VALUE")]
    pub(crate) inputs: Vec<String>,
    /// Prints the shots, the seed and the counts as JSON
    #[arg(long, conflicts_with = "svg")]
    pub(crate) json: bool,
    /// Prints the counts as an SVG histogram, for a page
    #[arg(long)]
    pub(crate) svg: bool,
    // `flatten` puts the options of the noise among these, as if they were written here.
    #[command(flatten)]
    pub(crate) noise: NoiseArguments,
}

/// What goes wrong with the qubits. A chance is from 0 to 1, and nothing goes wrong unless set.
#[derive(Args)]
pub(crate) struct NoiseArguments {
    /// The chance that a gate flips a qubit it is on
    #[arg(long, default_value_t = 0.0, value_name = "CHANCE")]
    pub(crate) bit_flip: f64,
    /// The chance that a gate flips the phase of a qubit it is on
    #[arg(long, default_value_t = 0.0, value_name = "CHANCE")]
    pub(crate) phase_flip: f64,
    /// The chance that a gate on one qubit is followed by an X, a Y or a Z
    #[arg(long, default_value_t = 0.0, value_name = "CHANCE")]
    pub(crate) depolarizing: f64,
    /// The same chance for each qubit of a gate on two qubits or more
    #[arg(long, default_value_t = 0.0, value_name = "CHANCE")]
    pub(crate) depolarizing_two_qubit: f64,
    /// The chance that a qubit is read as what it is not
    #[arg(long, default_value_t = 0.0, value_name = "CHANCE")]
    pub(crate) readout_error: f64,
    /// T1 in seconds: how fast a qubit at 1 falls to 0. Given with --t2
    #[arg(long, requires = "t2", value_name = "SECONDS")]
    pub(crate) t1: Option<f64>,
    /// T2 in seconds: how fast the phase of a qubit fades. Given with --t1
    #[arg(long, requires = "t1", value_name = "SECONDS")]
    pub(crate) t2: Option<f64>,
    /// How long a gate lasts, for a qubit to relax in
    #[arg(long, default_value_t = 0.0, requires = "t1", value_name = "SECONDS")]
    pub(crate) gate_seconds: f64,
}
