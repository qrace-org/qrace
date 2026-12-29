# Design

qrace-tuner tunes up a chip of transmons and tunable couplers. It measures, fits and keeps what it finds,
node by node, until the device is calibrated. It is a Rust library with a C ABI, so any language that can call
C can use it, and no Python runs at any point.

It is built on qrace-control, which turns an OpenQASM 3 program into the instructions a radio
frequency (RF) controller runs. A calibration node here is such a program, with its pulses in OpenPulse, and
what it measures is analysed in Rust.

It replaces `tergite-tuner`, which does the same in Python on `qblox-scheduler`, and starts from its nodes,
its graph, its analyses and its files. Applications such as tergite-backend call it; it knows nothing of them.

What is left to build, and in what order, is in [the roadmap](./roadmap.md). This is the design the prototypes
grow into: the datasets, the fitting layer, the session and its graph, the device state and file, the C ABI,
and the single-qubit nodes through a DRAG pulse, its coherence and a two-state readout are built.

## Scope

The first version covers:

- **The nodes of tergite-tuner**: readout, qubit control, characterisation and couplers, listed
  [below](#the-nodes).
- **Chips of fixed-frequency transmons with tunable couplers**, each transmon read through its resonator on
  a shared feedline.
- **Whatever qrace-control controls**: Qblox clusters and Qblox SPI racks.

It leaves out:

- **Plots.** It returns datasets and fits as data, and drawing them is the caller's work. Rust has no
  plotting library to match the ones callers already have.
- **A command line, a GUI and a dataset browser**, as tergite-tuner leaves them out.
- **Instruments.** It opens, sets and runs them through qrace-control only, and speaks no wire protocol itself.
- **A dummy mode.** tergite-tuner replaces what a dummy cluster acquires with made-up data, node by node.
  Here a run without hardware is a run on [the twin](#testing), with no made-up data in the library.

## A calibration run

```
session                               the device, the nodes' settings, the wiring, the addresses
  │  order the graph
  ▼
the nodes up to the target
  │  for each one that is not calibrated:
  ▼
program                               OpenQASM 3, with an `input` for each thing it sweeps
  │  for each external point: set it  (an attenuation, a current)
  │  for each outer point: compile    (qrace-control)
  │  run                              (qrace-control)
  ▼
dataset                               an array with a named axis for each sweep
  │  analyse, element by element
  ▼
fits                                  each a value and its error
  │  store what the node names
  ▼
device state                          the device's values, and each element's status per node
```

Each step is a function that can be called on its own: run one node, or analyse a recorded dataset with no
instrument.

## The device is a file of calibrations

The device state becomes OpenPulse text, the device file: for each element its ports, its frames, and a
`defcal` for each thing that is done to it. A node's program includes it.

```qasm
cal {
    @qrace.port q06:mw
    port q0_mw;
    @qrace.clock q06.01
    frame q0_01 = newframe(q0_mw, 4.1e9, 0.0);
    // ... the readout port, its frame, and one to acquire on
}

defcal x $0 { play(q0_01, drag(0.25, 28ns, 7ns, 2e-10)); }
defcal set_readout_frequency(float frequency) $0 { set_frequency(q0_ro, frequency); }
defcal drive(float amplitude) $0 { play(q0_01, drag(amplitude, 28ns, 7ns, 2e-10)); }
defcal reset $0 { delay[200us] q0_01; }
defcal measure $0 -> bit {
    play(q0_ro, constant(0.1, 2500ns));
    delay[220ns] q0_acquire;
    return capture_v1(q0_acquire, 2500ns);
}
```

- **The qubits of a run are numbered from 0** in the device file, in the order the session names them, since
  a qubit of a program is a number. The ports and clocks keep the device's names, by annotation, so the
  hardware configuration is the one the device already has.
- **A gate is its calibrated pulse** (`x`, `x90`, `rxy`, `cz`, `measure`, `reset`). **A primitive takes what
  a node sweeps**: `drive(amplitude)`, a spectroscopy tone at a frequency, `set_readout_frequency` before a
  `measure`, the same on the transition from 1 to 2. A gate cannot return a bit, so what changes a
  measurement is a gate before it.
- **qrace-control is given no gates of its own.** Its device configuration is empty: every gate a node uses has a
  `defcal`. So nothing here depends on qrace-control's transmon element, which has neither the transition from 1 to
  2 nor a measurement per level.
- **The file is a result too.** With the device calibrated, any OpenQASM 3 program that includes it runs on
  the calibrated gates through qrace-control.

## A node

A node is data:

| Part | Is |
| --- | --- |
| Name | `rabi_oscillations` |
| Element | Whether it calibrates each qubit or each coupler. |
| Program | A file of OpenQASM 3 in the crate. It is a fixed text: what changes between runs is in its `input`s. |
| Sweeps | What it steps through, and each element's values of it, worked out from the device state. |
| Repetitions | How many times the instrument runs the program. |
| Analysis | A function from one element's data to its fits, or to a failure. |
| Stored fits | Which field of the device state each fit goes to. A fit that is not named is not stored. |

The program of a Rabi oscillation, whole:

```qasm
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input array[float, elements, points] amplitudes;

qubit[elements] q;
bit[elements * points] measured;

for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        drive(amplitudes[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
```

qrace-control compiles this today, with `drive`, `reset` and `measure` from a device file as above. The qubits
are driven and read together: what is done to one does not wait for another.

A sweep is one of three kinds:

- **In the program**: an `input` array, and a loop over it; a node of more than one nests their loops. qrace-control writes the loop out, so every point is
  an acquisition of its own. Each repetition of it is kept, and the session averages them.
- **Outer**: for a program too long for a sequencer, which holds 16,384 instructions, or 12,288 where it
  reads out. The program is compiled and run once for each point, with the point as an `input`: a sweep
  of one point, so that the same program serves a sweep in it or outer.
- **External**: what no program says, such as the attenuation of an output or the current of a coupler. It is
  set through qrace-control before each run and put back after the last, however the node ends.

Each outer or external sweep is a further axis of the dataset.

A caller may add a node, with its own program and analysis, and may change what a node runs after. A
node of the library's is not replaced: a caller's node of another name is.

**No number about a chip is written into a program or an analysis.** tergite-tuner fixes such numbers in its
code, as the 61 points and the amplitude of 0.9 that its Rabi oscillation sweeps to, and it was tested on one
kind of chip. So each number a node takes from it is sorted as the node is ported: a sweep's range and its
number of points, a pulse's length, a guess or a bound of a fit, a limit an analysis passes or fails by.

- **It holds for any chip**: a named default of the node, which the node configuration may still set.
- **It follows from the device**: worked out from the device state, as a sweep around a frequency that is
  already known, or a guess of a fit from the data.
- **It is one chip's**: no default here. The node configuration gives it, and the node says so when it is
  missing. Its value for the chip tergite-tuner was tested on is in that chip's test fixture.

## The nodes

The names, and the graph that orders them, are tergite-tuner's; `coupler_dc_spectroscopy` and `zz_coupling`,
which it dropped, are tergite-autocalibration's.

| Group | Nodes |
| --- | --- |
| Readout | `punchout`, `resonator_spectroscopy` and the same with the qubit in 1 and in 2, the readout frequency and amplitude for two and for three states, `three_state_discrimination` |
| Qubit control | `qubit_bring_up_spectroscopy`, `qubit_01_spectroscopy`, `rabi_oscillations`, `ramsey_correction`, `motzoi_parameter`, `n_rabi_oscillations`, and each of these on the transition from 1 to 2 |
| Characterisation | `t1`, `t2`, `t2_echo`, `all_xy`, `randomized_benchmarking`, `purity_benchmarking` |
| Coupler | `resonator_spectroscopy_vs_current`, `qubit_spectroscopy_vs_current`, `coupler_anticrossing`, `coupler_dc_spectroscopy`, `cz_chevron`, `cz_calibration`, `cz_local_phases`, `cz_parametrization`, `cz_rb`, `zz_coupling` |

A node runs after the nodes it depends on. Tuning to a target runs the target's ancestors in order, and skips
an element that is already calibrated for a node. A node that parks a coupler elsewhere leaves its qubits to
be calibrated again, and the tune goes over its nodes again from the first.

## Analysis

- **What a qubit's state moves** is a readout's position in the IQ plane, so an analysis of a qubit node takes
  the line the readout spreads most along, not `|S21|` as tergite-tuner does, which moves little or not at
  all where the readout is not on the resonator's dip.
- **A dataset** is an array of complex or real numbers with a named axis for each sweep and the values of
  each axis. It is a plain struct; there is no xarray to lean on.
- **A fit** is a value and its error. An analysis that cannot fit says so, and the element is marked not
  calibrated: it never stores a number it does not trust.
- **The fitting layer** is one crate, usable alone: a model (a function, its parameters, their first guess
  from the data and their bounds), least squares by Levenberg-Marquardt, and each parameter's error from the
  covariance. This is the part of `lmfit` the nodes use. Unlike lmfit, a fit is restarted where it stopped
  until its chi-square stops falling, since MINPACK stops short of the minimum in a flat valley. The models are tergite-tuner's: a resonator's dip, a
  Lorentzian, a cosine, a decaying cosine, an exponential decay, a benchmarking decay.
- **Discrimination** of two and of three states is linear discriminant analysis, which gives the rotation and
  the threshold a thresholded acquisition takes.
- **Benchmarking** needs the Clifford group on one and on two qubits, and the gate that inverts a sequence.

Each analysis is compared with tergite-tuner's on the same recorded data.

## What the caller supplies

All of it is plain data handed to the function that needs it. The library never reads the environment, and
never reads a file the caller did not name. tergite-tuner's `.env` has no counterpart.

- **Device configuration**: tergite-tuner's `device_config.toml`. Per resonator and per qubit, what is known
  before tuning: rough frequencies, attenuations, pulse and acquisition lengths.
- **Node configuration**: tergite-tuner's `node_config.toml`. Per node, values laid over the device state
  while the node runs.
- **SPI configuration**: tergite-tuner's `spi_config.toml`. Which module and output of a rack biases which
  coupler.
- **Hardware configuration**: `qblox-scheduler`'s, handed to qrace_control as it is.
- **The session**: which qubits and couplers, the target node, the addresses of the instruments, an earlier
  run's results to start from, and where to write.

## What it keeps

- **Device state**: each transmon's and each coupler's values, each stored fit beside its error, and each
  element's status per node, `calibrated` or `not_calibrated`. It starts from the device configuration with an
  earlier run's results laid over it. Nothing else carries over between sessions.
- **A run's folder**, only where the caller names one: `results.json`, which a later session takes as its
  start; the device file; and per measured node, its dataset.
- **A dataset on disk** is a `.npy` file for each variable and each axis, with a `dataset.json` that names
  them. Any language reads it, numpy directly. HDF5 and netCDF, which tergite-tuner writes, need a C library
  that a build would have to carry.

## Crates

One Cargo workspace. A crate depends only on those listed above it.

| Crate | Folder | Does | Knows nothing of |
| --- | --- | --- | --- |
| `qrace-tuner-fit` | `crates/libs/fit` | Datasets, models, least squares, discriminant analysis | Nodes, instruments, qrace-control |
| `qrace-tuner` | `crates/tuner` | The public Rust API: the session, the device state and its file, the nodes, the graph, running and analysing | The C ABI |
| `qrace-tuner-ffi` | `crates/interface/c` | The C ABI and its generated header | |

`qrace-tuner` uses the public API of the `qrace-control` crate only: what any caller has. A thing it needs
and qrace-control lacks is added there, for every caller.

## C ABI

The rules are qrace-control's: what a caller gives is read and checked once, into an opaque handle, and no
function takes JSON a caller assembles; stateful things and what a run gives are opaque handles, read through
getters that fill C structs and arrays; every function returns a status code, and the last error's message is
read by a separate function; the library frees what it allocates; no panic crosses.

```c
QraceTunerStatus qrace_tuner_device_config_read(const char *text, QraceControlFormat format, QraceTunerDeviceConfig **config);
QraceTunerStatus qrace_tuner_open(const QraceTunerSessionConfig *config, QraceTunerSession **session);
QraceTunerStatus qrace_tuner_start_tune(const QraceTunerSession *session, const char *target, QraceTunerTune **tune);
QraceTunerStatus qrace_tuner_tune_advance(QraceTunerTune *tune, bool *has_event);
QraceTunerStatus qrace_tuner_tune_get_event(const QraceTunerTune *tune, QraceTunerEvent *event);
QraceTunerStatus qrace_tuner_run_node(const QraceTunerSession *session, const char *node, QraceTunerRun **run);
QraceTunerStatus qrace_tuner_run_get(const QraceTunerRun *run, size_t index, QraceTunerOutcome *outcome);
QraceTunerStatus qrace_tuner_analyse(const char *node, const QraceTunerDataset *dataset, const char *element,
                                 QraceTunerFits **fits);
QraceTunerStatus qrace_tuner_get_device_state(const QraceTunerSession *session, QraceTunerDeviceState **state);
QraceTunerStatus qrace_tuner_get_device_file(const QraceTunerSession *session, char **openpulse);
void qrace_tuner_stop(const QraceTunerSession *session);
void qrace_tuner_close(QraceTunerSession *session);
const char *qrace_tuner_last_error_message(void);
void qrace_tuner_free_string(char *text);
```

- **A tune-up takes minutes to hours**, so a caller goes through it event by event, as each node starts and ends,
  and `qrace_tuner_stop`, which may be called from another thread, ends it after the run in hand, with every
  external setting put back.
- **It calls no function of the caller's.** A callback from another language's library is unsafe or slow in many
  languages: it may come on a thread they do not know, and may not raise their errors. The nodes run on a thread of
  the library's instead, in step with the caller, who asks for the next event.
- **An option is a function, not a field of a struct.** The next one is added without breaking a program built
  against an older header, and a wrapper can be generated from the source, since a handle in a struct says nothing of
  who frees it.
- **The session opens its own instruments**, from their addresses. A qrace-control connection that a C caller
  holds cannot be lent across the two libraries, since each is built with its own copy of qrace-control. In Rust
  one can be.
- **`libqrace_tuner_ffi` is its own library**, beside `libqrace_control_ffi`. A caller that needs both loads both.

Wrappers follow qrace-control's: Python with PyO3, Go with cgo, adding their language's idioms and no behaviour.
Python's binds the Rust crate, Go's the C ABI. A configuration is a type of each language, which Rust reads
and checks as it is made; a dataset is numpy arrays in Python and slices in Go, a fit a value and its error.
Python's takes qrace-control's own hardware configuration and uses qrace-control's own twin, from qrace-control's Python
package. Go's cannot import qrace-control's Go module, whose packages link libraries inside qrace-control's checkout,
so the C ABI reads the hardware configuration, and a twin's chip and wiring behind its `twin` feature, itself;
qrace-control's Go values marshal to what it reads.

## Behaviour as a library

- **Calls block.** A session is used by one thread at a time; `stop` is the one exception.
- **A session closes what it opened**, however a run ends, and never an instrument it was lent.
- **Errors are one type** in each crate, carrying a kind and a message; the fitting crate's and qrace-control's
  become the tuner's and keep their kind.
- **It never takes over its host**: it does not exit the process, print, install signal handlers, keep
  global state, or write anywhere the caller did not name.

## Testing

- **Each analysis is compared with tergite-tuner's** on the same recorded data: its reanalysis fixtures,
  turned into this library's dataset files by a script. Python is needed for these tests only.
- **Each node is run on the twin**, `qrace-twin`, a chip of known parameters behind emulated
  instruments, and must find those parameters. It is a dependency of the tests only.
- **On several chips, not one.** `tests/chips/` holds a fixture for each: the chip's true parameters and
  wiring for the twin, and the device and node configurations a user of that chip would write. One mirrors
  the chip tergite-tuner was tested on. The others differ from it in frequencies and their spacing,
  anharmonicity, coherence times, resonator linewidth and dispersive shift, drive strength, line gains and
  noise, and in how many qubits and couplers there are and how they are joined. A node is finished when it
  tunes every one of them with no change of code.
- **Each node's pulses are compared with tergite-tuner's**: the timed schedule qrace-control makes of the
  program, against the one tergite-tuner's schedule compiles to, where the two are meant to be the same.
- **Real hardware** is the last check before a release.

## What it is built from

qrace-tuner is Apache-2.0.

- **`tergite-tuner`** and **`tergite-autocalibration`** (Apache-2.0): the nodes, the graph, the sweeps, the
  analyses and the configuration files. Code ported from them keeps its notices and says which file it was
  modified from.
- **qrace-control** (Apache-2.0): everything from a program to its results.
- **`levenberg-marquardt`**, MINPACK's least squares, on **`nalgebra`** for linear algebra; **`npyz`** for
  `.npy` files.

## Risks

- **qrace-control has not run on real hardware**, and neither has its twin. A node that passes on the twin shows
  that the tuner, qrace-control and the twin agree, which is less than that it tunes a chip.
- **Fits that differ from lmfit's**: a different least squares finds a different minimum on noisy data. The
  comparison with recorded data shows where.
- **Size**: tergite-tuner's nodes are about 8,500 lines of Python, and the two-qubit ones are the long tail.
- **Programs written out**: a loop of a program is one acquisition after another, so a long sweep is many
  short runs. If that is too slow on hardware, qrace-control needs a loop the instrument runs over a sweep.
- **Nodes that fit one chip**: tergite-tuner's nodes were tested on one kind of chip, and may hold its values
  where a setting or an argument belongs: in a sweep, in a schedule, or in an analysis that guesses or judges
  by them. A port would carry these over, so each node is tested on several chips as it is ported. A chip
  unlike any of the fixtures can still show one.
- **Drift from tergite-tuner**, which is still changing. Its nodes are the reference only until this library
  is verified on hardware.
