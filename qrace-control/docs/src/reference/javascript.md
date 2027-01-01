# JavaScript and TypeScript

The package is in `bindings/javascript`. It is written by hand over the
[generated low layer](./bindgen.md#javascript-and-typescript) of the [C ABI](./c-abi.md), and has its own types
for TypeScript. It compiles programs and schedules, runs them on a cluster, sets an SPI rack and starts a
[twin](./twin.md). The examples are in `bindings/javascript/examples`.

```js
import { readFileSync } from 'node:fs';

import { Cluster, compile, DeviceConfig, HardwareConfig } from '@qrace/control';
import { Chip, Twin, Wiring } from '@qrace/control/twin';

const program = readFileSync('bell.qasm', 'utf8');
const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');
const compiled = await compile(program, device, hardware, { repetitions: 100 });

const twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'));
const cluster = await Cluster.connect(twin.clusterAddress);
const results = await cluster.run(compiled.clusters.get('cluster'));
console.log(results.get('c[0]').values); // a 0 or a 1 for each repetition
cluster.close();
twin.stop();
```

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and
connect to the address of the cluster: `Cluster.connect('192.168.0.2')`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build it from a checkout, use a Rust toolchain and Node 22 or later:

```sh
cd bindings/javascript
npm ci
npm run build   # the addons of this system, and the package
npm pack        # a file for `npm install` in another project
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64) and on macOS (arm64). Bun and Deno run it as Node
does. Deno asks to be allowed to load the library, with `--allow-ffi`, and to read the files and the environment,
with `--allow-read` and `--allow-env`.

## Compile a program

| JavaScript | Gives |
| --- | --- |
| `compile(program, device, hardware, options)` | A promise of the `clusters`, a `Map` from the name of a cluster to its `ClusterInstructions`, and of `generic`: what to set the local oscillators outside the clusters to, a `Map` from `lo0.frequency` to a number. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each has `fromFile(path)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `fromJson(text)`; `fromYaml(text)`; and `toJson()`. |
| `ClusterInstructions` | What one cluster does. `toJson()` and `fromJson(text)` take it to another process. |
| `inspectProgram(program, { includes })` | A promise of what a program declares, read without converting it: `qubitRegisters` and `bitRegisters` (each a `name`, a `size` and whether it `isGlobal`), the `highestHardwareQubit` if one is named, `calibrations`, `externs` and `frames`. |

The options of `compile` may each be left out.

| Option | What it is |
| --- | --- |
| `repetitions` | How many times the program is run: once if left out. |
| `inputs` | The value of each [`input`](./openqasm.md#inputs), by name: a number, a `bigint`, `true` or `false`, or an array, with an array in it for each dimension after the first. A duration is in seconds. |
| `includes` | The text of each [file it includes](./openqasm.md#included-files), by name. |
| `timeStep` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `loopStrategy` | `'unrolled'` writes every loop out. Left out, or `'realtime'`, a `for` that the instrument can step is [run as its loop](./openqasm.md#sweeps). |
| `maxOperations` | The most operations the program may come to, those inside loops counted once. |

```js
import { compile, DeviceConfig, HardwareConfig } from '@qrace/control';

const program = `
include "stdgates.inc";
input angle theta;
qubit q;
rx(theta) q;
bit c = measure q;
`;
const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');

const compiled = await compile(program, device, hardware, { inputs: { theta: Math.PI / 2 } });
console.log(compiled.clusters.keys());
```

## Run it on a cluster

Every method of a `Cluster` but `close` gives a promise, and none holds up the event loop. The calls on one cluster
are done one after the other, in the order they are made. Timeouts are in seconds.

| JavaScript | Gives |
| --- | --- |
| `Cluster.connect(address, { timeout: 10 })` | A `Cluster`. The timeout is for the connection, and for each answer after it. |
| `getIdentity()` | `manufacturer` and `model`, and `serial` and `firmwareVersion` if the cluster says them. |
| `getModules()` | A `Map` from a slot to the `slot`, the `model` and whether it `isRf`. |
| `prepare(instructions)`, `start(instructions)` | Nothing. Sets the cluster up, and starts all its sequencers together. |
| `waitDone(instructions, timeout = 10)` | Nothing, once every sequencer has stopped. |
| `stopRun()` | Nothing, at once. Stops the run that is waited for: see [Stopping a run](./qblox-compiler.md#stopping-a-run). |
| `getResults(instructions)` | The [results](#results). |
| `run(instructions, timeout = 10)` | The results, after the four steps above with no other call between them, so that several may be asked for at one time. The timeout is that of `waitDone`. |
| `close()` | Nothing, and no promise. Closing twice does nothing. |

A cluster and a twin close themselves at the end of a block that declares them with `using`, where the language
has it: Node 24 or later, and TypeScript.

A call that waits runs on a thread of the package's own, and takes none of Node's for files and names of hosts.
As many run at one time as the computer has processors, and no fewer than four: a program that waits for more
clusters than that at one time has the rest wait their turn.

## Results

The results are a `Map` from the label of an acquisition, `c` for a bit and `c[0]` for one of a register, to what
it measured. The `kind` of a result says what its values are:

| `kind` | Has |
| --- | --- |
| `'thresholded'` | `values`: a 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `'iq'` | `values`: points of the IQ plane, `{ re, im }` |
| `'counts'` | `values`: counts of triggers |
| `'distribution'` | `counts` of triggers, and how many repetitions had each, `occurrences` |
| `'times'` | `values`: times, in nanoseconds |
| `'time traces'` | `values`: for each window, an array of the times of its triggers, in nanoseconds |

Each also has the `protocol` it was acquired with, the `binMode` (`'append'`, `'average'` or `'distribution'`) and
the `repetitions` its values hold. A value that nothing was acquired for is `NaN`. See
[Results](./qblox-compiler.md#results).

## Outputs

| JavaScript | Gives |
| --- | --- |
| `computeOutputs(program, results, options)` | A promise of the `output` variables of a program from the results of a run of it, a `Map` from the name of each to its `kind`, `width`, `shape` and `values`. The options are those the program was compiled with, its `repetitions` among them, and the `device`. |
| `joinBits(results, register)` | A promise of one `bigint` for each repetition, whose bit `k` is what `register[k]` was measured as. |

## Schedules

A schedule is built of the [operations](./schedule.md) of `@qrace/control/operations`, or read from a
file, placed in time with the device configuration and compiled for the clusters:

```js
import {
  compileTimedSchedule,
  compileToDevice,
  DeviceConfig,
  HardwareConfig,
  ScheduleBuilder,
} from '@qrace/control';
import { measure, reset, x } from '@qrace/control/operations';

const builder = new ScheduleBuilder({ name: 'excite', repetitions: 100 });
builder.add(reset({ qubits: ['q0'] }));
builder.add(x({ qubit: 'q0' }));
builder.add(measure({ qubits: ['q0'] }));

const timed = await compileToDevice(builder.build(), DeviceConfig.fromFile('device.json'));
const compiled = await compileTimedSchedule(timed, HardwareConfig.fromFile('hardware.json'));
console.log(compiled.clusters.keys());
```

| JavaScript | Gives |
| --- | --- |
| `@qrace/control/operations` | A function for each operation, with Python's name in camel case and its fields as one object: `LoopOperation` is `loopOperation({ body, repetitions })`, and so on. Each gives an `Operation`. A `Schedule` is an operation too. |
| `new ScheduleBuilder({ name, repetitions, clocks, duration })` | `add(operation, { label, relTime, refOp, refPt, refPtNew, timingConstraints })` places one, and gives the builder back; `build()` gives the `Schedule`, and `length` how many were added. |
| A timing constraint, `{ relTime, refSchedulable, refPt, refPtNew }` | When an operation starts relative to another; `refPt` and `refPtNew` are `'start'`, `'center'` or `'end'`. |
| `Schedule`, `TimedSchedule` | Read with `fromFile(path)` or `fromJson(text)`, and written with `toJson()`. `schedule.withRepetitions(n)` is a copy run `n` times. |
| `convertToSchedule(program, options)` | A promise of the `Schedule` a program is, run once if `repetitions` is not given. The options are those of `compile`, and the `device`, which a `durationof` or a `stretch` of gates needs. |
| `compileToDevice(schedule, device)` | A promise of the `TimedSchedule` of a schedule. |
| `compileTimedSchedule(timed, hardware)` | A promise of what `compile` gives. |

## Sequencers

A `Cluster` also runs its sequencers one by one, under Python's names: `uploadSequence(slot, sequencer, sequence)`,
`armSequencer`, `startSequencer`, `stopSequencer`, `startAllSequencers`, `stopAllSequencers`, `arm`,
`getSequencerStatus`, `waitForSequencer(slot, sequencer, timeout)`, `getAcquisitions`, `deleteAcquisitionData`,
`storeScopeAcquisition` and `checkErrorQueue`. A `Sequence` has a `program` in Q1ASM and, by name, its `waveforms`,
`weights` and `acquisitions`: `new Sequence({ program })`, or `Sequence.fromFile(path)` for one of
[qblox-instruments' files](./qblox-cluster.md). An attribute a sequence lacks, and a name given twice in a file, are
refused.

The settings are read and set with `setReferenceSource`, `setModuleParameter` and `getModuleParameter`,
`getSequencerConfig` and `updateSequencerConfig(slot, sequencer, { path: value })`, `getScopeConfig` and
`updateScopeConfig`, `getIoChannelConfig`, `updateIoChannelConfig` and `getIoChannelScopeData`, and
`getChannelMap`, `setChannelMap`, `getAcquisitionChannelMap` and `setAcquisitionChannelMap`.

## SPI racks

```js
import { SpiRack } from '@qrace/control';
import { Chip, Twin, Wiring } from '@qrace/control/twin';

const twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'));
// In the laboratory this is a serial port, such as `/dev/ttyACM0`.
const rack = await SpiRack.connect(twin.rackAddresses.get('spi'));
await rack.addSpiModule(4, 'S4g');
await rack.setRamp(4, 1, { rate: 10e-3, maxStep: 0.1e-3 });
await rack.setCurrent(4, 1, 1.5e-3);
console.log(await rack.getCurrent(4, 1));
rack.close();
twin.stop();
```

| JavaScript | Gives |
| --- | --- |
| `SpiRack.connect(port, { timeout: 1 })` | A promise of a rack, closed by `close()` or at the end of a block that declares it with `using`. |
| `getFirmwareVersion()`, `getTemperature()`, `getBatteryVoltages()` | What the controller reports. |
| `addSpiModule(address, type)`, `getModules()` | The modules of the rack, `'S4g'` or `'D5a'`, by address. |
| `setCurrent`, `getCurrent`, `setVoltage`, `getVoltage`, `setDacsZero` | The outputs, in amperes and volts. |
| `addCouplers(spiConfig)`, `setCouplerCurrent`, `getCouplerCurrent` | The current of a [coupler](./spi-rack.md#couplers) by its name. |
| `setSpan`, `getSpan`, `getStepsize` | The span of a DAC, such as `'range_max_bi'`. |
| `setRamp`, `getRamp`, `clearRamp`, `isRamping()`, `stopRamp()` | The ramp of a DAC, `{ rate, maxStep }`. `isRamping` and `stopRamp` give no promise, and do not wait for a ramp on its way. |

The calls of a [rack](./spi-rack.md) take turns, and the event loop goes on while one ramps.

## The twin

`@qrace/control/twin` is a module of its own, so that a program for a real cluster does not load it.

| JavaScript | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `fromFile(path)`, for `.toml` too; `fromToml(text)`; and `toJson()`. |
| `new Chip({ transmons, resonators, ... })`, `new Wiring({ drives, feedlines, ... })` | The same made of values, each a plain object with the names of [the files](./twin.md) in camel case. A chip and a wiring give them back, as `chip.transmons`. |
| `Twin.start(chip, wiring, options)` | A promise of a `Twin`. The options are the name of the `cluster` in the wiring, the `port`, the `seed` of the noise, `idn`, `modules`, a `Map` from a slot to a type such as `'QCM_RF'`, and the `otherClusters` of the wiring, each with a `port` and `modules` by its name. |
| `clusterAddress`, `rackAddresses`, `otherClusterAddresses` | Where the cluster listens, and a `Map` from the name of an SPI rack, and of a further cluster, to where it does. |
| `stop()` | Nothing. Stops it: its instruments take no more connections. |

A twin that no variable holds any more is stopped too, whenever memory is cleaned up: keep it for as long as
clusters connect to it.

## Errors

Whatever is refused, or fails, throws a `ControlError`, or rejects the promise with one; only a file that cannot
be read is an error of Node's. Its `kind` is
`'connection'`, `'timeout'`, `'protocol'`, `'instrument'`, `'unsupported'`, `'invalid input'`, `'stopped'` or
`'internal error'`. A mistake in a program has the `line` and the `column` it is at, from 1, and for many
refusals a [`detail`](./errors.md) that says what it is about.

```js
import { compile, DeviceConfig, HardwareConfig, ControlError } from '@qrace/control';

const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');
try {
  await compile('qubit q;\nflip q;', device, hardware);
} catch (error) {
  if (error instanceof ControlError) {
    console.log(error.kind, error.line, error.message);
  }
}
```
