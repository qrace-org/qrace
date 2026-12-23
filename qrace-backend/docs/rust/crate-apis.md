# Python bindings the backend uses → Rust crate APIs

Backend: `tergite-backend-rfqonly/libs/quantum_executor/rfqontrol/` (paths below relative to it).
rfqontrol read at main `1db6903`, tuner at `e0011ec`. Bindings: `rfqontrol/bindings/python/src/` (RB), `rfqontrol-tuner/bindings/python/src/` (TB).
Status: **direct** = public Rust item does it; **glue** = public items exist, the backend writes what the binding adds; **missing** = not public.

**Result: nothing is missing. No logic the backend needs is private.** The glue is a handful of small functions (listed at the end).

## Cargo dependencies

```toml
# All must use the same URL and the same rev string as rfqontrol-tuner's own Cargo.toml, else cargo builds two
# copies and `HardwareConfig` given to the tuner is a different type from the one the executor compiled with.
rfqontrol       = { git = "ssh://git@gitlab.quantum.chalmersnextlabs.se/ch-ahindura/rfqontrol.git", rev = "a1d29361be023d8c2dd208e127317d1c97322947" }
rfqontrol-twin  = { git = "ssh://git@gitlab.quantum.chalmersnextlabs.se/ch-ahindura/rfqontrol.git", rev = "a1d29361be023d8c2dd208e127317d1c97322947" }
rfqontrol-tuner = { git = "ssh://git@gitlab.quantum.chalmersnextlabs.se/ch-ahindura/rfqontrol-tuner.git", rev = "e0011ec542619a8e8c6fd648ff61ee2bc9f46941" }
serde_json = { version = "1", features = ["float_roundtrip"] }
```
- Umbrella `rfqontrol` re-exports `Error, ErrorKind, Detail, ValueFault, Position, Result` and modules `qasm`, `schedule`, `qblox`, `spirack` (`crates/rfqontrol/src/lib.rs`). The twin is not in it: add `rfqontrol-twin`. `rfqontrol-emulator` is not needed (`Twin::start_with_options` takes module names as strings).
- rfqontrol-tuner already depends on `rfqontrol` (and dev `rfqontrol-twin`) by git rev `a1d29361` (tuner `Cargo.toml:14-15`). It does **not** re-export it.
- Toolchain: edition 2024.
- **Rev choice**: `a1d29361` matches today's Python (parity). `1db6903` (3 commits newer: `1db6903`, `5af84e8`, `d4cb789`) bounds program nesting (64 levels; ≤256 KiB stack in release) and adds `Detail::TooDeep`. At `a1d29361` a deeply nested uploaded circuit can overflow the stack and abort the whole server process. Moving needs a tuner commit repinning rfqontrol, then both revs move together. Recommended before production.

## Inspect, convert, compile

| Python (backend file:line) | Rust item | Status / what the binding adds |
|---|---|---|
| `rfqontrol.inspect_program(qasm)` circuits.py:299 | `rfqontrol::schedule::inspect_program(program: &str, includes: &BTreeMap<String,String>) -> Result<ProgramSummary>` | direct. Pass an empty map (RB inspect.rs:101). |
| `ProgramSummary.{qubit_registers,bit_registers,highest_hardware_qubit,calibrations,externs,frames}`; `RegisterSummary.{name,size,is_global}`; `CalibrationSummary.{name,qubits,argument_count,has_result}`; `ExternSummary.{name,argument_count}` | `schedule::{ProgramSummary, RegisterSummary, CalibrationSummary, ExternSummary}`, all fields `pub` (`convert/inspect.rs:32-77`) | direct (RB copies field for field) |
| `convert_to_schedule(qasm, time_step=, repetitions=, device=, loop_strategy=, max_operations=)` executor.py:360; `(…time_step, device, loop_strategy, max_operations)` circuits.py:434 | `qasm::parse(&str) -> Result<Program>` then `schedule::convert_to_schedule_with(&Program, &ConversionOptions) -> Result<Schedule>`; `ConversionOptions{inputs, includes, time_step: Option<f64>, loop_strategy: Option<LoopStrategy>, device: Option<QuantumDevice>, max_operations: Option<u64>}` (all pub, `Default`) | glue (RB qasm.rs:81-160): `device` is **cloned** into options; `repetitions` is not an option: set `schedule.repetitions = shots` then `schedule.check()?`. Omitted `repetitions` leaves the default. |
| `LoopStrategy.UNROLLED` | `schedule::LoopStrategy::Unrolled` | direct |
| `compile_to_device(schedule, device)` executor.py:368, circuits.py:179 | `schedule::compile_to_device(&Schedule, &QuantumDevice) -> Result<TimedSchedule>` | direct (RB schedule.rs:24) |
| `qblox.compile(timed, hw)` executor.py:369 | `qblox::compile(&TimedSchedule, &HardwareConfig) -> Result<CompiledInstructions>` | direct (RB qblox.rs:739). `rfqontrol::compile_with` also exists but re-runs differently (loop fallback); keep the three steps. |
| `CompiledInstructions.clusters` executor.py:375 | `qblox::CompiledInstructions{clusters: BTreeMap<String, ClusterInstructions>, generic}` | direct |

## Schedule, timed schedule, operations

| Python | Rust | Status |
|---|---|---|
| `schedule.acquisitions` (ordered dict label→bit or None) circuits.py:174,227,236 | `Schedule.acquisitions: Vec<schedule::Acquisition{label: String, bit: Option<String>}>` | glue: RB makes a dict (documents.rs:345). Iterate the Vec (same order); a `None` bit must count as "keeps no result". |
| `schedule.assigned_bits` circuits.py:176; `initialized_bits` (unused by backend) | `Schedule.assigned_bits / initialized_bits: Vec<String>` | direct |
| `schedule.calibration_blocks[].duration` circuits.py:229 | `Schedule.calibration_blocks: Vec<CalibrationBlock{gate: Option<String>, qubits: Vec<String>, duration: f64}>` | direct |
| `timed.duration` (= `shot_duration`) executor.py:376 | none as a method | **glue** (RB documents.rs ~412): `operations.iter().map(\|t\| t.time + schedule::get_duration(&t.operation)).fold(0.0, f64::max)` |
| `timed.leaf_operations` circuits.py:187 | `TimedSchedule::get_leaf_operations() -> Vec<&TimedOperation>` | direct |
| `TimedOperation.operation` / `.duration` | `TimedOperation{time, operation: PulseOperation}`; `schedule::get_duration(&PulseOperation) -> f64` | direct |
| `isinstance(op, ShiftClockPhase / SetClockFrequency / SquarePulse / NumericalPulse / IQIntegration / ThresholdedIQIntegration / Trace)` circuits.py:189-211, 660, 682 | `match` on `schedule::PulseOperation::{ShiftClockPhase, SetClockFrequency, SquarePulse, NumericalPulse, IqIntegration, ThresholdedIqIntegration, Trace}` | direct. Note the `Iq` spelling. |
| `op.clock`, `op.port`, `op.acq_label`, `op.frequency` | variant fields; also `schedule::{get_port, get_clock, get_acq_label}`; `SetClockFrequency.frequency: Option<f64>` | direct |
| `pulse.amplitude`, `pulse.samples` (executor's `_get_play`) | `SquarePulse.amplitude: Complex64`; `NumericalPulse{samples: Vec<Complex64>, amplitude: Complex64}` (`schedule::Complex64` = num_complex) | direct. `abs()` → `norm()`. |

## Configuration documents

| Python | Rust | Status |
|---|---|---|
| `DeviceConfig.from_dict({...})` configuration.py:71,139 | `schedule::QuantumDevice::from_json(&str)` / `from_yaml` / `from_json_or_yaml` (`device.rs:166-207`) | glue (RB documents.rs:47, 234-300): binding does `json.dumps(dict)` (NaN allowed) → `from_json`, which also validates. Build a `serde_json::Value` with the same keys and `to_string()` it: simplest parity (JSON cannot carry NaN; omit or `null`). **Typed construction is also possible**: `QuantumDevice` and `device::{DeviceElement, BasicTransmonElement, Edge, CompositeSquareEdge, ControlledZ, FluxPulse, ProgramRules, DeviceFrame, …}` are pub, but then `from_json`'s checks are skipped (the check function is private). Use `from_json`. The backend comment "no typed constructor" is a Python-only limit. |
| lru-cached reading config, circuits.py:460-485 | `QuantumDevice: Clone` | backend's own cache |
| `HardwareConfig.from_dict(dict)` executor.py:148 | `qblox::HardwareConfig::from_json(&str)` / `from_yaml` / `from_json_or_yaml`; `check()` | glue: serialise the JSON value and call `from_json` (NaN refused in Python). `_get_hardware_config`'s node-link→pairs rewrite (executor.py:490) stays backend code, before this. |

## Cluster (executor.py:222-238)

| Python | Rust | Status |
|---|---|---|
| `Cluster.connect(address, timeout_s)` | `qblox::Cluster::connect(address: &str, timeout: Duration) -> Result<Cluster>` | glue: `Duration::try_from_secs_f64` (RB qblox.rs:320,796). `host` or `host:port`, default 5025. |
| `.prepare(instr)` / `.start(instr)` / `.wait_done(instr, timeout)` / `.get_results(instr)` | `Cluster::{prepare(&mut, &ClusterInstructions), start(&mut, &…), wait_done(&mut, &…, Duration), get_results(&mut, &…) -> Result<BTreeMap<String, AcquisitionResult>>}` (`run.rs:51-111`, `results.rs:244`) | direct. `arm(&…)` + `start_all_sequencers()` are public too (arm all, then start all, for SYNQ; the backend calls `start` per cluster: keep for parity). |
| `.close()` | `drop` | direct |
| `AcquisitionResult.values` (`np.asarray(…, complex)`) executor.py:516 | `AcquisitionResult{protocol, bin_mode, repetitions, values: AcquisitionValues}`; `Iq(Vec<Complex64>)`, `Thresholded/Counts/Times(Vec<f64>)`, `TimeTraces`, `Distribution{..}` | glue: match; `Iq` as is, real variants → `Complex64::new(x, 0.0)`; NaN means nothing acquired. |

Blocking I/O: run on `spawn_blocking` or a dedicated thread. These calls released the GIL in Python.

## SPI rack (executor.py:447-452)

| Python | Rust | Status |
|---|---|---|
| `SpiRack.connect(address)` (context manager) | `spirack::SpiRack::connect(port: &str, timeout: Duration)`; drop closes | glue: Python default timeout is **1.0 s** (RB spirack.rs `DEFAULT_TIMEOUT`, :70). |
| `.add_spi_module(m, SpiModuleType.S4G)` | `SpiRack::add_spi_module(u8, spirack::ModuleType::S4g)` | direct |
| `.set_current(module, dac, A)` | `SpiRack::set_current(u8, u8, f64)` | direct. Blocks while ramping; Python stops the ramp on Ctrl-C: use `get_ramp_control().stop()` on shutdown. |

## Twin (executor.py:293,420-478; twin.py)

| Python | Rust (`rfqontrol_twin`) | Status |
|---|---|---|
| `Twin.start(chip, wiring, cluster=name, modules={slot: ModuleType})` | `Twin::start_with_options(chip: Chip, wiring: Wiring, &Options{cluster, port, seed, modules: BTreeMap<u32,String>, idn, other_clusters, ..Default::default()}) -> Result<Emulators>` | glue (RB twin.rs:253-300): error kind = `Connection` if `error.is_listening()` else `InvalidInput`. Note Rust returns `Emulators`, not a `Twin` handle. |
| `ModuleType[module.instrument_type]` twin.py:202 | strings `"qcm"`, `"qcm-rf"`, `"qrm"`, `"qrm-rf"`, `"qtm"` (case-insensitive) | glue: map `QCM_RF` → `qcm-rf` (`_`→`-`) and refuse unknown names. |
| `twin.cluster_address` / `.rack_addresses[name]` | `Emulators::get_addresses() -> (String, BTreeMap<String,String>)` (`HOST:PORT`, `socket://HOST:PORT`) | direct |
| `twin.stop()` | drop the `Emulators` | direct |
| `Transmon(...)`, `Resonator(...)`, `Coupler(...)`, `Chip(...)` twin.py:60-108 | `rfqontrol_twin::{Transmon, Resonator, Coupler, Chip}`, all fields pub, serde with defaults (no `Default` impl: write every field, or deserialize) | glue: binding runs `check` on each at construction (RB twin.rs `record!`); call `chip.check()` (pub; start also calls it). Python defaults: residual_population, frequency_drift, asymmetry, direct_coupling, flux_offset, flux_per_current = 0; t1/t2 = None; static_zz = true; noise_seed, flux_phase_bins = None. |
| `PhaseDirection("ahead"/"behind")` | `PhaseDirection::{Ahead, Behind}` (serde lowercase) | direct |
| `Connector`, `Feedline`, `FluxLine`, `BiasLine`, `Wiring` twin.py:112-188 | `rfqontrol_twin::{Connector{component,slot:u32,index:u32,gain}, Feedline{transmons,source,sink,noise,delay:i64}, FluxLine{port,mixer_frequency}, BiasLine{component,module:u8,dac:u8,resistance}, Wiring{drives,feedlines,fluxes,biases,crosstalk,synq}}` | glue: call `wiring.check_values()` (pub), as the binding does at construction. |
| `Wiring.from_dict(w.to_dict())` dev/perf/stub_chip.py:32 | serde / struct update | direct |

Because Python checks at construction, a bad chip raised inside `get_chip`; in Rust call `check` there to keep the order of errors. Message owner names may differ ("the transmon" vs the element's name).

## Errors

| Python | Rust | Status |
|---|---|---|
| `RfqontrolError`, `str(exp)` | `rfqontrol::Error{kind, message, position: Option<Position{line,column}>, detail: Option<Box<Detail>>}`; `Display` = the Python `str` (`"<kind>: line L, column C: msg"`) | direct (RB error.rs:32-48) |
| `.reason`, `.line`, `.column`, `.kind` | `message`, `position.line/column` (1-based), `ErrorKind` (non_exhaustive) | direct |
| `.detail` (classes of `rfqontrol.errors`) circuits.py:169-601 | `rfqontrol::Detail` enum (`#[non_exhaustive]`, needs `_` arm) | direct: the binding only serialises it to JSON and rebuilds dataclasses (errors.py:347). Every variant the backend matches exists with the same field names: UncoupledQubits{gate,qubits:[String;2]}, RepeatedQubit, GateArity, NoCalibration, UnknownGate, ArgumentCount{function,takes:Vec<u64>,given}, Computation{fault,gate}, UnknownValue{name,gate,function,is_duration}, MeasuredValue, IndexOutOfRange{name,is_of_bits,size,index,of_capture}, UndeclaredQubit, UndeclaredBit, UnknownFrame, FrameDeclaration, UnknownWaveform, EmptyWaveform{}, UnknownFunction, UnknownExtern, DiscardedCapture, UnsupportedCapture, NotACapture, NotADuration{}, NegativeFrequency{frame,hertz}, NotANumber, NotAWaveform, NotARegister, CaptureTarget, RegisterSizesDiffer, MissingInput, MissingInclude, UnknownGrammar, MeasurementSize, RegisterSize. |
| `errors.ValueFault.{DIVISION_BY_ZERO,OVERFLOW,NOT_FINITE}` circuits.py:65 | `rfqontrol::ValueFault::{DivisionByZero, Overflow, NotFinite}` (non_exhaustive) | direct |
| Python constructs `errors.UnknownFrame(name)` circuits.py:495 | `Detail::UnknownFrame{name}` | direct |

## rfqontrol-tuner (calibrator.py)

| Python | Rust (`rfqontrol_tuner`) | Status |
|---|---|---|
| `DeviceConfig.from_file` :88 / `NodeConfig.from_file` :89 / `SpiConfig.from_file` :91 / `DeviceState.from_file` :126 | `{DeviceConfig,NodeConfig,SpiConfig,DeviceState}::read(&Path) -> Result<Self, rfqontrol_tuner::Error>` (also `parse(text, Format)`, `from_toml`/`from_json`) | direct (TB documents.rs:78) |
| `device_config.to_dict()["device"]["coupler"]` `_get_coupler_roles` | `DeviceConfig.couplers: BTreeMap<String, Record>` (`Record = serde_json::Map`), `all` already merged in | direct: `record["control_qubit"]`, `["target_qubit"]` |
| `Session.open(qubits, couplers, device_config, node_config, spi_config, spi_port, hardware_config, clusters, start, output, timeout)` :136 | `Session::open(SessionConfig{qubits, couplers, spi: Option<SpiConfig>, spi_port, device, nodes, hardware: qblox::HardwareConfig, clusters: BTreeMap<String,String>, start, output: Option<PathBuf>, timeout: Duration, depends_on})` | glue (TB session.rs:56-90,171-200): `nodes = node_config` (else `default()`); `hardware` = clone of the executor's (binding round-trips JSON); `timeout = None` → `SessionConfig::DEFAULT_TIMEOUT` (60 s), must be finite, >0, ≤1e12; `depends_on` empty. |
| `session.run_nodes(nodes)` :149 | `Session::run_nodes(&mut self, &[&str]) -> Result<Vec<(String, NodeRun)>>` | direct |
| `run.node`, `run.failures[element]` :152 | tuple's name; `NodeRun.fits: BTreeMap<String, Result<Fits, Error>>` | glue: failures are the `Err` entries (session.py `_to_run`); log with `Display`. `NodeRun.dataset` unused. |
| `session.device_state` :150 | `Session::get_state() -> &DeviceState` (clone before drop) | direct |
| `state.to_json()` :154 | `DeviceState::to_json() -> String` glue: the inherent method is pretty-printed with a trailing newline (state.rs:68), Python writes compact `serde_json::to_string` (TB documents.rs:89): use the latter for byte parity; either reads back | direct |
| `state.transmons`, `state.couplers` :206-213 | pub fields `BTreeMap<String, Record>`; `state::get_value(&Record, "a:b")` does the backend's `_get` | direct |
| `with Session.open(...)` | drop closes | direct |
| `TunerError` (docstrings only; never caught) | `rfqontrol_tuner::{Error{kind,message}, ErrorKind}` (non_exhaustive) | direct |
| Ctrl-C handling in binding | `Session::get_stopper() -> Stopper::stop()` | backend should call it on shutdown (TB session.rs `run_interruptibly`) |

## Glue the backend must write (all of it)

1. `timed_duration(&TimedSchedule)` (shot duration).
2. `convert(qasm, options, shots)`: parse → convert_with → set repetitions → check.
3. JSON `Value` → `QuantumDevice::from_json` / `HardwareConfig::from_json`.
4. Seconds → `Duration`; SPI default 1 s; tuner default 60 s.
5. Instrument module name → `qcm-rf` etc.; twin start error → ErrorKind.
6. `chip.check()` / `wiring.check_values()` where Python constructed them.
7. `AcquisitionValues` → complex vector.
8. `NodeRun.fits` → failures.

No Python-side pickling of rfqontrol types matters: `executor.py` pickles only `expt_metadata.to_dict()` (tuid, params, native_config; base/executor.py:247), not schedules or instructions.

## What rfqontrol / rfqontrol-tuner should make public or add

**Required: nothing.** Every item used is public.

Optional:
- rfqontrol: `TimedSchedule::get_duration()` method (today the fold lives only in RB documents.rs).
- rfqontrol-tuner: repin rfqontrol to `1db6903` (or later) if the backend wants the nesting bound; the backend's revs must change in the same step.
- rfqontrol-tuner: `pub use rfqontrol;` (and twin) so the backend cannot pin a mismatching rev.
- rfqontrol: a public `QuantumDevice::check()` only if the backend ever builds devices by type.

Not verified here: nothing was compiled; signatures are from source reading. (`SpiRack::connect` takes `socket://HOST:PORT`, rack.rs:152.)
