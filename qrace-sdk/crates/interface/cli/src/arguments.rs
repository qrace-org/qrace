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

//! What is typed after `qrace`. The `derive` lines have clap write the code that reads them, and
//! the comments on the fields are the help it prints.

use std::path::PathBuf;

use clap::error::ErrorKind;
use clap::{Args, CommandFactory, Parser, Subcommand};
use clap_complete::Shell;

use crate::logo::draw_logo;
use crate::values::{
    Cluster, Input, parse_chance, parse_cluster, parse_input, parse_lifetime, parse_seconds,
};

/// The name of the command that runs a program.
const RUN: &str = "run";

#[derive(Parser)]
#[command(
    name = "qrace",
    version,
    before_help = draw_logo(),
    about = "Draws, runs, fits and formats OpenQASM 3 programs, and calibrates chips"
)]
pub(crate) struct Arguments {
    #[command(subcommand)]
    pub(crate) command: Command,
}

/// The command line as its command and options. A command that is typed wrongly, or given a
/// value an option cannot have, ends here with what is wrong and status 2.
pub(crate) fn parse() -> Arguments {
    let arguments = Arguments::parse();
    if let Command::Run(run) = &arguments.command
        && let (Some(t1), Some(t2)) = (run.noise.t1, run.noise.t2)
        && t2 > 2.0 * t1
    {
        let message = format!("--t2 is at most twice --t1, and {t2} is more than twice {t1}");
        refuse_run(message);
    }
    arguments
}

/// Ends the command as clap ends one typed wrongly, with how `qrace run` is used.
fn refuse_run(message: String) -> ! {
    let mut command = Arguments::command();
    // Building the command gives its subcommands their full names, as `qrace run`.
    command.build();
    match command.find_subcommand_mut(RUN) {
        Some(run_command) => run_command
            .error(ErrorKind::ValueValidation, message)
            .exit(),
        None => command.error(ErrorKind::ValueValidation, message).exit(),
    }
}

#[derive(Subcommand)]
pub(crate) enum Command {
    /// Draws the circuit of a program, as text, SVG or LaTeX
    #[command(after_help = "Example:\n  qrace draw bell.qasm --svg > bell.svg")]
    Draw(DrawArguments),
    /// Simulates a program, and counts what it measures
    #[command(after_help = "Example:\n  qrace run bell.qasm --shots 1000 --seed 7")]
    Run(RunArguments),
    /// Fits a program to the gates and the couplings of a device
    #[command(after_help = "Example:\n  qrace transpile bell.qasm --device device.json")]
    Transpile(TranspileArguments),
    /// Writes a program a statement a line, with its comments
    #[command(after_help = "Example:\n  qrace fmt bell.qasm --write")]
    Fmt(FmtArguments),
    /// Serves an editor: finds mistakes, finishes words, and shows what a name is
    #[command(after_help = "An editor starts it, and talks to it in the Language Server Protocol.")]
    Lsp {
        /// Talks over the standard input and output, as it always does. Editors may ask for it
        #[arg(long, hide = true)]
        stdio: bool,
    },
    /// Calibrates a chip, and prints each node as it runs
    #[command(after_help = "Example:\n  qrace tuner examples/twin ramsey_correction --twin")]
    Tuner(TunerArguments),
    /// Prints what lets a shell complete the commands of `qrace` as they are typed
    #[command(after_help = "Example:\n  source <(qrace completions zsh)")]
    Completions {
        /// The shell they are for
        shell: Shell,
    },
    /// Writes the pages of the manual to a folder, for a package to install
    #[command(hide = true)]
    Manual {
        /// The folder, which must exist
        folder: PathBuf,
    },
}

#[derive(Args)]
pub(crate) struct DrawArguments {
    /// The program's file, or - to read what is piped in
    pub(crate) file: String,
    /// The most a line has before the drawing goes on below: 80 characters of text, or 25
    /// columns of an SVG or of LaTeX
    #[arg(long, value_name = "WIDTH")]
    pub(crate) fold: Option<usize>,
    /// Draws lines as long as the circuit
    #[arg(long, conflicts_with = "fold")]
    pub(crate) no_fold: bool,
    /// Draws an SVG, for a page, in place of text
    #[arg(long, conflicts_with = "latex")]
    pub(crate) svg: bool,
    /// Draws LaTeX, for a paper, in place of text
    #[arg(long)]
    pub(crate) latex: bool,
    /// A value for an input of the program. Given once for each input
    #[arg(long = "input", value_name = "NAME=VALUE", value_parser = parse_input)]
    pub(crate) inputs: Vec<Input>,
}

#[derive(Args)]
pub(crate) struct FmtArguments {
    /// The files of the programs, or - to read what is piped in
    #[arg(required = true)]
    pub(crate) files: Vec<String>,
    /// Writes each program back to its file, in place of printing it
    #[arg(long, conflicts_with = "check")]
    pub(crate) write: bool,
    /// Prints the files that would change, and ends with status 1 if there are any
    #[arg(long)]
    pub(crate) check: bool,
}

#[derive(Args)]
pub(crate) struct RunArguments {
    /// The program's file, or - to read what is piped in
    pub(crate) file: String,
    /// How many times the program is run: once or more
    #[arg(long, default_value_t = 1024, value_parser = clap::value_parser!(u64).range(1..))]
    pub(crate) shots: u64,
    /// What the random numbers start from: the same seed counts the same
    #[arg(long)]
    pub(crate) seed: Option<u64>,
    /// The most qubits simulated, unless all gates are Clifford gates: each one more doubles the
    /// memory, and 28 take 4 GiB
    #[arg(long, default_value_t = 28)]
    pub(crate) max_qubits: usize,
    /// A value for an input of the program. Given once for each input
    #[arg(long = "input", value_name = "NAME=VALUE", value_parser = parse_input)]
    pub(crate) inputs: Vec<Input>,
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

#[derive(Args)]
pub(crate) struct TranspileArguments {
    /// The program's file, or - to read what is piped in
    pub(crate) file: String,
    /// The device configuration of qrace-control that the program is fitted to, in JSON or YAML
    #[arg(long, value_name = "FILE")]
    pub(crate) device: String,
    /// How much is done to make the program short, from 0 to 3
    #[arg(
        long,
        default_value_t = 2,
        value_name = "LEVEL",
        value_parser = clap::value_parser!(u8).range(0..=3)
    )]
    pub(crate) optimization_level: u8,
    /// Leaves out the resets at the start, for a device that is reset in another way
    #[arg(long)]
    pub(crate) no_reset: bool,
    /// A value for an input of the program. Given once for each input
    #[arg(long = "input", value_name = "NAME=VALUE", value_parser = parse_input)]
    pub(crate) inputs: Vec<Input>,
}

/// What goes wrong with the qubits. A chance is from 0 to 1, and nothing goes wrong unless set.
#[derive(Args)]
pub(crate) struct TunerArguments {
    /// The chip's folder, with its device_config.toml, node_config.toml and hardware.json, and
    /// its spi_config.toml if it has couplers
    pub(crate) chip: PathBuf,
    /// The node to calibrate for, as cz_rb. The nodes it depends on run before it
    pub(crate) node: String,
    /// The address of a cluster of hardware.json. Given once for each cluster
    #[arg(
        long = "cluster",
        value_name = "NAME=ADDRESS",
        value_parser = parse_cluster,
        required_unless_present = "twin"
    )]
    pub(crate) clusters: Vec<Cluster>,
    /// Calibrates a digital twin of the chip, from the chip.toml and the wiring.toml of its
    /// folder, in place of the instruments
    #[arg(long, conflicts_with_all = ["clusters", "spi_port"])]
    pub(crate) twin: bool,
    /// A qubit to calibrate. Given once for each: all are calibrated if none is given
    #[arg(long = "qubit", value_name = "NAME")]
    pub(crate) qubits: Vec<String>,
    /// A coupler to calibrate, with its two qubits. Given once for each
    #[arg(long = "coupler", value_name = "NAME")]
    pub(crate) couplers: Vec<String>,
    /// The serial port of the SPI rack that biases the couplers. Needed with --coupler, unless
    /// --twin is given
    #[arg(long, value_name = "PORT")]
    pub(crate) spi_port: Option<String>,
    /// The folder the results are written to. Of a twin, twin-results if none is given
    #[arg(
        long,
        value_name = "FOLDER",
        default_value = "results",
        default_value_if("twin", "true", "twin-results")
    )]
    pub(crate) output: PathBuf,
    /// Goes on from the results in the output folder: what is calibrated is not run again
    #[arg(long)]
    pub(crate) resume: bool,
}

#[derive(Args)]
pub(crate) struct NoiseArguments {
    /// The chance that a gate flips a qubit it is on
    #[arg(
        long,
        default_value_t = 0.0,
        value_name = "CHANCE",
        value_parser = parse_chance,
        allow_negative_numbers = true
    )]
    pub(crate) bit_flip: f64,
    /// The chance that a gate flips the phase of a qubit it is on
    #[arg(
        long,
        default_value_t = 0.0,
        value_name = "CHANCE",
        value_parser = parse_chance,
        allow_negative_numbers = true
    )]
    pub(crate) phase_flip: f64,
    /// The chance that a gate on one qubit is followed by an X, a Y or a Z
    #[arg(
        long,
        default_value_t = 0.0,
        value_name = "CHANCE",
        value_parser = parse_chance,
        allow_negative_numbers = true
    )]
    pub(crate) depolarizing: f64,
    /// The same chance for each qubit of a gate on two qubits or more
    #[arg(
        long,
        default_value_t = 0.0,
        value_name = "CHANCE",
        value_parser = parse_chance,
        allow_negative_numbers = true
    )]
    pub(crate) depolarizing_two_qubit: f64,
    /// The chance that a gate on two qubits is followed by an error on the pair
    #[arg(
        long,
        default_value_t = 0.0,
        value_name = "CHANCE",
        value_parser = parse_chance,
        allow_negative_numbers = true
    )]
    pub(crate) depolarizing_pair: f64,
    /// The chance that a qubit is read as what it is not
    #[arg(
        long,
        default_value_t = 0.0,
        value_name = "CHANCE",
        value_parser = parse_chance,
        allow_negative_numbers = true
    )]
    pub(crate) readout_error: f64,
    /// T1 in seconds: how fast a qubit at 1 falls to 0. Given with --t2
    #[arg(
        long,
        requires = "t2",
        value_name = "SECONDS",
        value_parser = parse_lifetime,
        allow_negative_numbers = true
    )]
    pub(crate) t1: Option<f64>,
    /// T2 in seconds: how fast the phase of a qubit fades. Given with --t1
    #[arg(
        long,
        requires = "t1",
        value_name = "SECONDS",
        value_parser = parse_lifetime,
        allow_negative_numbers = true
    )]
    pub(crate) t2: Option<f64>,
    /// How long a gate lasts, for a qubit to relax in
    #[arg(
        long,
        default_value_t = 0.0,
        requires = "t1",
        value_name = "SECONDS",
        value_parser = parse_seconds,
        allow_negative_numbers = true
    )]
    pub(crate) gate_seconds: f64,
}
