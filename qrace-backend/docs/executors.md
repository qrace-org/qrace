# Executors

The executor compiles a job's circuits into the device's native programs and runs them. This
page is for contributors who change how circuits compile or run. What the backend does to a
circuit that can change a job's *results* is in [how_circuits_run.md](how_circuits_run.md).

The backend has one executor, `RfqontrolExecutor` (`libs/quantum_executor/rfqontrol/`). It
compiles each circuit as an OpenQASM 3 program with rfqontrol and runs it with rfqontrol's own
driver on Qblox clusters, or on rfqontrol's twin of a simulated chip (see
[below](#simulated-devices)). It recalibrates with rfqontrol-tuner; what is left of it is in
[ROADMAP.md](../ROADMAP.md).

## What an executor does

A `QuantumExecutor` (`libs/quantum_executor/base/executor.py`) holds the state a device's jobs
run with: its instruments, real clusters or the twin of a simulated chip. It implements:

| Method | Does |
| --- | --- |
| `to_circuit_experiments` | compiles a job's circuits into experiments |
| `run_native` | runs the experiments and returns the IQ points |
| `recalibrate` | recalibrates the device, or returns `None` |
| `close` | releases the instruments |

The module functions `preprocess_circuits` and `run_job` drive it, in the heavy worker:

1. **Preprocessing** compiles the job and estimates its duration, which the booking rules need.
2. **Execution** runs it and writes the IQ points.
3. **Postprocessing**, in a light worker, discriminates the IQ points into each shot's
   classical register.

The executor is imported only when a heavy worker builds one. The API loads rfqontrol, to
read the circuits of jobs as they are uploaded, but not the executor or the twin.

## Gate-level jobs

A job file's `params` (`CircuitJobParams`, in `services/scheduler/dtos.py`) hold OpenQASM 3
circuits, with `shots`, `meas_level` (1 or 2) and `meas_return`. Each circuit has a `name`, its
`qasm` and, optionally, `num_clbits`: if given, it must match the classical bits the OpenQASM
declares; if not, the circuit has those.

Each circuit goes to rfqontrol as it was written, with a device configuration built from the
device's calibration (`rfqontrol/configuration.py`). Circuit qubit `i` is the device's `i`-th
qubit, by the number in its id. See [how_circuits_run.md](how_circuits_run.md) for the timing
rules, and [below](#compiling-and-running) for compilation.

**What a circuit may hold** is what rfqontrol converts for this device:

- the gates of OpenQASM's `stdgates.inc` (and `qelib1.inc`), the circuit's own gate
  definitions, and the modifiers `ctrl @`, `negctrl @`, `inv @` and `pow @`;
- `measure`, `reset`, `delay` and `barrier`;
- `for`, `while`, `if` and `switch` on values known before the circuit runs, subroutines,
  `let` aliases, constants and classical variables. A loop is written out, and a circuit may
  write out at most 100,000 operations (`MAX_OPERATIONS` in `rfqontrol/circuits.py`).

**Refused**, among others: an `if` on a measured bit (the device integrates every measurement
and does not threshold it), an `input`, a `defcal` of `measure` or `reset`, a measurement
whose result is kept in no bit declared at the top level (so a subroutine that measures
returns the measurement itself, `return measure q;`, not a bit of its own), and an
assignment to a bit of other than a measurement, a capture or a subroutine's result, which
would not reach the results.

**Refused at upload.** The upload reads each circuit (`read_circuit` in
`rfqontrol/circuits.py`): it counts what the program declares, converts it on a device
configuration with a stand-in for every calibrated pulse, and so refuses with 422 a circuit
the device cannot run before the job is created: one that is not valid OpenQASM 3, a gate
given the wrong parameters or qubits, anything refused above, a `num_clbits` other than the
OpenQASM's, more qubits than the device has, more classical bits than its `max_clbits` (1024
unless its backend config sets it), or a CZ on qubits no coupler couples. The qubits and
classical bits are counted from the registers' declared sizes before the program is
converted, so a huge one, as `qubit[100000000] q;`, is refused at once. The `detail` gives the
reason, the circuit's index in the job file and, for a syntax error, its line (from 1) and
column (from 0); they are `null` for any other error:

```json
{
  "detail": {
    "message": "circuit bell is not valid OpenQASM 3: line 4, column 0: expected ';' after a gate, found 'cx'",
    "circuit_index": 0,
    "line": 4,
    "column": 0
  }
}
```

What depends on the calibration, as a gate on an uncalibrated qubit or a CZ whose coupler is
not calibrated, is checked in preprocessing only: a job may wait in the queue, as behind a
booking, while the device is recalibrated, so the calibration at upload need not be the one
it runs on. Preprocessing reads each circuit again too. What fails there, or a circuit that
measures no qubit, fails the job with the reason as its `failure_reason`.

**Readout.** Each measurement is acquired on its own channel, numbered in the order the
circuit measures. The `CircuitReadout` saved with the results maps each channel to its qubit
and classical bit. Postprocessing puts each measurement in its bit (bit 0 least
significant); a later measurement of a bit replaces an earlier one.

**Old SDKs.** A job file holding a `qobj` (the Pulse Qobj that SDKs before gate-level jobs
sent) is refused at upload with 400, asking the user to upgrade the SDK.

## Pulse-level jobs

A circuit may hold OpenPulse, which rfqontrol converts:

- a `cal` block, or
- a `defcal` that replaces the gate it matches by name, physical qubits and parameters.

These play on the frames the device publishes, named after its ports (`q12_drive`,
`q12_readout`, `q12_q13_coupler`). They support waveform generators or sample arrays, phase
and frequency and scale shifts and sets, delays, barriers, and `capture_v1` into a classical
bit (read out as a measurement of the frame's qubit). `capture_v2` and `capture_v3` are
refused, as are frames of the circuit's own (`newframe`). A frame moved below 0 Hz is
beyond the pulse limit on how far a frame's frequency may move.

A frame the device publishes but its calibration leaves out may not be used, not even by a
`delay` or a `barrier`: the job is refused with the pulse limits, at upload. rfqontrol plays one
sample of a waveform a nanosecond, so a device whose `dt` is not 1 ns fails a job that plays one,
in preprocessing.

**Who may send one.** Pulse-level jobs are allowed only when both hold:

- MSS says the user's project may send them. It says so when it asks for the job token,
  which carries a `pulse` claim (`MSSTokenClaims.is_pulse_allowed`).
- The device's backend config sets `pulse_limits` (`base/pulse_limits.py`): amplitude and
  energy per kind of frame, how far a frame's frequency may move, samples per waveform, and
  the duration of a capture and of a shot's pulse-level blocks. A device without them takes
  no pulse-level jobs. See [configuration.md](configuration.md#pulse-level-limits).

Both are checked at upload. The limits are checked again before the job runs. They are
checked on what rfqontrol converts and times of the circuit, loops written out, so a `defcal`
used in a loop counts each time.

**Published `defcal`s.** A device that takes pulse-level jobs publishes its frames, and its
`x`, `sx`, `rz` and `cz` as `defcal`s, with its calibration (`rfqontrol/defcals.py`). Each is the gate's pulses written out as samples, delays and phase
shifts, so a job that copies one plays exactly what the gate plays. `measure` is not published, as jobs may
not define it.

**Phase directions.** A phase shift moves a drive's carrier ahead or behind, as the device
config's [`phase_directions`](configuration.md#phase-directions) says. Where it is ahead
(`get_ahead_qubits`), the executor negates the shifts of `Rz` and of a `cal` block, and the
published `defcal`s carry the negated shifts. A CZ's phase corrections are not negated: the
calibration keeps them as the shifts to play, which the calibrator, told the directions, finds.

## Checking a device's configs

`dev/check_gate_level.py` checks a device's configs for gate-level jobs without touching its
instruments. It reports missing calibration and LDA values, couplers whose CZ plays no pulse,
and hardware config that rfqontrol refuses or that would put an NCO beyond ±500 MHz.

## Compiling and running

The executor reads the backend config, the hardware config (`hardware-config.json`, a Qblox
hardware compilation config) and the instruments file (`instruments.yml`), for the clusters'
addresses and modules.

**Compiling.** The executor builds rfqontrol's device configuration from the calibration
(`rfqontrol/configuration.py`), again after each recalibration: each transmon's and coupler's
pulses (`rfqontrol/device.py`), with `rxy` the samples of a DRAG pulse
(`rfqontrol/waveforms.py`), which the published `x` and `sx` give, `rz` a phase shift,
negated where the carrier goes ahead, `cz` the coupler's soft square pulse and its phase
corrections, and `measure` the readout pulse and its integration; the frames the device
publishes; and the `program_rules` that time a program as
[how circuits run](how_circuits_run.md) says, as late as possible. rfqontrol converts the
circuit, times it on that configuration and compiles it for the clusters. A job's duration is
its compiled shot's, times the shots.

**Running.** rfqontrol's driver uploads each cluster's program, starts them, waits for them
and reads the acquisitions, which are saved as a variable per channel, its points by
repetition, or their mean.

A readout module with no input wired reads through its first input.

## Simulated devices

A backend config's `[simulator.chip]` section puts a simulated chip behind the device's dummy
cluster. The chip has true parameters that the device's calibration does not see, so the
calibration may be off, as on a real chip. How to configure one is in
[configuration.md](configuration.md#simulated-devices). A device with a dummy cluster and no
chip, or a chip behind an instrument that is not a dummy, refuses to start.

**How it plugs in.** The executor starts rfqontrol's twin with that chip (`rfqontrol/twin.py`),
wired as the hardware config connects the instruments file's cluster, and runs on the twin's
cluster with the driver that runs real ones. The twin plays one cluster: rfqontrol's twin can
play several, wired by a `synq` cable, but the executor does not start them in step. The chip
and the wiring are rfqontrol's own typed objects, built from the parsed chip config, and the
hardware config is read into rfqontrol's once, when the executor starts. A CZ's carrier phase
is rounded to the chip's `flux_phase_bins`, so that a shot of 20 CZs takes some 15 ms.

**What it models**, as rfqontrol's documentation of its twin details: three-level transmons
with T1 and T2, each resonator's response to the readout tone with noise, flux-tunable
couplers, whose DC current from the SPI rack moves them and whose flux pulses give the CZ. A
transmon keeps its state from shot to shot: a reset is a wait, so too short a one leaves it
excited.

**Phase directions.** Each qubit of the chip has its own true `phase_direction`, by default
that of its LO, as for a device's.

## Recalibration

With `BCC_CALIBRATOR=rfqontrol-tuner`, the executor recalibrates with rfqontrol-tuner on its
clusters' addresses, or its twin's, from the calibration configs (see
[Calibrators](configuration.md#calibrators)), and keeps the calibration in the seed file and
for the jobs after it. The twin emulates the SPI rack the instruments file lists, its DACs
those of the SPI config, so that the tuner sets the couplers' currents on the chip as on a
real rack; on real clusters, it sets them on the file's rack unless it is a dummy. The twin's
rack starts at 0 A, so the executor sets each coupler it biases to its calibration's parking
current when it starts, as a real rack keeps it from the recalibration before.

## Adding an executor

1. **Create the class.** Add a package beside `rfqontrol` in `libs/quantum_executor/`, with a
   subclass of `QuantumExecutor` that implements the four methods above. If the backend needs
   a tune-up, such as training a discriminator, do it in the constructor and put the result
   in its `backend_config`; the heavy worker publishes that config to MSS once the executor
   is loaded.
2. **Compile circuits.** `read_circuit` (`rfqontrol/circuits.py`) gives you where a circuit's
   acquisitions go, a channel each, and what its pulse-level blocks do. Compile the circuit's
   OpenQASM, with the device's calibration, into what your backend runs, and return it as
   `CircuitExperiment`s with that readout. Refuse anything you cannot play with an
   `UnsupportedCircuitError`.
3. **Load it** in `_init_executor` in `services/scheduler/utils.py`, by a new setting in
   `utils/config.py` or a section of the backend config.
4. **Wire it up.** Add its dependencies to `pyproject.toml`. Add its settings to
   `.env.example` and example configs beside `hardware-config.example.json`, and have
   `pkg/provision.sh` write them for a new instance. Document it here.
5. **Test it.** Run the whole suite.
