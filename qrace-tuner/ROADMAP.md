# Roadmap

What is left to do, which today is everything. Development is a series of prototypes, each more capable than
the last. A prototype is working software: it runs end to end, has automated tests, is shown working, and is
tagged.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

What each prototype needs of rfqontrol, whose roadmap numbers its own:

| Here | Needs of rfqontrol |
| --- | --- |
| 1 | Nothing. |
| 2 | What it has today: its emulator, with a test saying what is acquired. |
| 3 to 8 | Its prototype 24: the twin of a transmon and its resonator. |
| 9 and 10 | Its prototype 25: couplers in the twin. |
| 12 | Its prototype 25 too, for chips of other parameters. |
| 13 | Its prototype 20: rfqontrol on real hardware. |

## Prototype 1: analyse a recorded resonator spectroscopy

A dataset that tergite-tuner recorded is read and fitted, and the fits are tergite-tuner's.

- The repository: the Cargo workspace, the licence (Apache-2.0), `README.md`, `CONTRIBUTING.md` with
  rfqontrol's conventions, `CHANGELOG.md`, and the checks every commit passes.
- A documentation site as rfqontrol's: an mdBook in `docs/`, published per version.
- The dataset: named axes, complex or real values, written and read as `.npy` files with a `dataset.json`.
- The fitting layer: a model with its first guess and bounds, least squares, and each parameter's error.
  Choose the least squares and linear algebra crates here.
- The resonator's dip as a model, and the analysis of `resonator_spectroscopy`: its fits, or a failure.
- A script that turns tergite-tuner's recorded datasets into this library's files, and a test that compares
  the fits with tergite-tuner's on each.

## Prototype 2: measure a resonator

`resonator_spectroscopy` is run through rfqontrol, on its emulated cluster, and stores what it finds.

- The session, and the device and hardware configurations.
- The device state, and the device file written from it: ports, frames, `reset` and `measure`, and a
  measurement at a given frequency.
- A node as data, its program as a file, and the sweep in the program as an `input`.
- Compile, run and read through rfqontrol; make the dataset from the results; analyse; store the fits; write
  `results.json` and the run's folder.
- Several qubits in one program, read together on one feedline.
- Pin one version of rfqontrol.

## Prototype 3: tune a qubit to a pi pulse

Tuning to `rabi_oscillations` on the twin finds the chip's resonator, its qubit frequency and its pi
amplitude, from rough values.

- The graph: order the ancestors of a target, skip what is calibrated, mark what fails.
- `qubit_01_spectroscopy`, `rabi_oscillations` and `ramsey_correction`, with their models.
- The node configuration, laid over the state while its node runs.
- Start from an earlier run's `results.json`.
- Compare each node's pulses with tergite-tuner's, as timed schedules.
- From here on, each number a ported node takes from tergite-tuner is a named field of the node, with that
  value as its default.

## Prototype 4: the C ABI

A C program tunes a qubit on the twin and prints its results.

- `rfqontrol-tuner-ffi`, its generated header, and the rules rfqontrol's ABI keeps.
- Progress by callback, and `stop` from another thread, with every external setting put back.
- The device file as a result: an OpenQASM 3 program that includes it runs calibrated gates through
  rfqontrol.

## Prototype 5: the rest of one qubit

A qubit is tuned through its DRAG coefficient and characterised.

- `punchout`, the first external sweep: an attenuation set through rfqontrol and put back.
- Outer sweeps: a program compiled and run once for each point.
- `qubit_bring_up_spectroscopy`, `motzoi_parameter`, `n_rabi_oscillations`, `t1`, `t2`, `t2_echo`, `all_xy`
  and `resonator_spectroscopy_1`.
- A caller's own node, and a caller's change to the graph.

## Prototype 6: readout

A measurement returns a bit: the readout frequency and amplitude are optimised for two states, and the
rotation and threshold are stored.

- Discriminant analysis of two states, compared with scikit-learn's on recorded data.
- `ro_frequency_two_state_optimization` and `ro_amplitude_two_state_optimization`.
- The device file's `measure` as a thresholded acquisition, once it is calibrated.

## Prototype 7: the second excited state

The transition from 1 to 2 is tuned, and three states are told apart.

- `qubit_12_spectroscopy`, `rabi_oscillations_12`, `ramsey_correction_12`, `motzoi_12_parameter`,
  `n_rabi_12_oscillations` and `resonator_spectroscopy_2`.
- `ro_frequency_three_state_optimization`, `ro_amplitude_three_state_optimization` and
  `three_state_discrimination`.

## Prototype 8: benchmarking

A single-qubit gate fidelity is measured.

- The Clifford group on one qubit, and the gate that inverts a sequence.
- `randomized_benchmarking`, also interleaved with a gate, and `purity_benchmarking`, each seed an outer
  point.

## Prototype 9: couplers

A coupler's crossing is found by its current.

- The SPI configuration, and a current as an external sweep: ramped through rfqontrol, and put back.
- Nodes whose element is a coupler, each with its control and its target qubit.
- `resonator_spectroscopy_vs_current`, `qubit_spectroscopy_vs_current` and `coupler_anticrossing`.

## Prototype 10: a CZ

A CZ is calibrated on a pair of the twin's transmons and benchmarked.

- The flux pulse on a coupler's line, and `cz` in the device file.
- `cz_chevron`, `cz_calibration`, `cz_local_phases` and `cz_parametrization`.
- The Clifford group on two qubits, and `cz_rb`.

## Prototype 11: Python and Go

A Python script and a Go program tune a qubit on the twin.

- The Python wrapper with PyO3 and the Go wrapper with cgo, as rfqontrol's.
- Datasets and fits as each language's own arrays and values.

## Prototype 12: any chip

Chips that differ from the one tergite-tuner was tested on are tuned on the twin, with no change of code.
Prototypes 1 to 11 port the nodes as they are; this one finds what they assume.

- Tune twins that differ in each of: frequencies and their spacing, anharmonicity, coherence times,
  resonator linewidth and dispersive shift, drive strength, line gains and noise, and the number of qubits
  and couplers and how they are joined.
- For each node that fails or fits badly, find the value it assumed, in its sweep, its program or its
  analysis, and make it a setting worked out from the device state or given by the node configuration.
- Go through every default that came from tergite-tuner: keep it, work it out from the device, or ask for it.
- First guesses and bounds of the fits that hold for any chip, and limits an analysis judges by that scale
  with the data.
- Names: a qubit or a coupler is whatever the device configuration calls it, in any number.

## Prototype 13: real hardware

A chip is tuned from rough values to a CZ. This is the first release meant for use.

- Compare each node's values with tergite-tuner's on the same chip, the same day.
- Time a full tune-up against tergite-tuner's. If programs written out are too slow, ask rfqontrol for a loop
  the instrument runs over a sweep.

## Open questions

Answers these prototypes wait on. None is a prototype.

- How rfqontrol is depended on before either is published: a git dependency on one commit is assumed. Needed
  by prototype 2.
- Whether `results.json` keeps tergite-tuner's shape, so tergite-backend reads either, and who writes the
  seed file tergite-backend takes: this library, or its caller from the results. Needed by prototype 2.
- Whether a dataset must stay readable by tergite-autocalibration's tools, which read HDF5. `.npy` files are
  assumed. Needed by prototype 1.
- Whether the device also comes out as a `qblox-scheduler` device configuration, for callers that run gates
  through rfqontrol's own transmon element. Needed by prototype 4.
- What `tof`, the time of flight, measures: tergite-tuner names the node and does not implement it.
- The Go module path, and how the wrappers are packaged: as rfqontrol answers them.

## Later

- A plot of each node, as a crate or a wrapper's module of its own, outside the library.
- A command line.
- Other elements than a fixed-frequency transmon with a tunable coupler.
- Other controllers, as rfqontrol gains them.
