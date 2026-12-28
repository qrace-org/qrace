# JavaScript and TypeScript

The package is in `bindings/javascript`. It is written by hand over the
[generated low layer](./bindgen.md#javascript-and-typescript) of the [C ABI](./c-abi.md), and has its own types
for TypeScript. It compiles a program, runs it on a cluster and starts a [twin](./twin.md); what it does not
have yet is on the [roadmap](../roadmap.md#wrappers-in-other-languages).

```js
import { readFileSync } from 'node:fs';

import { Cluster, compile, DeviceConfig, HardwareConfig } from '@placeholder/rfqontrol';
import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';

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

`@placeholder/rfqontrol` stands for the name of the package, which is not chosen yet, and nothing is published.
Until it is, build it from a checkout, with a Rust toolchain and Node 22 or later:

```sh
cd bindings/javascript
npm ci
npm run build   # the addons of this system, and the package
npm pack        # a file for `npm install` in another project
```

It runs on Linux with glibc 2.35 or later (x86_64 or arm64) and on macOS (arm64). Bun and Deno run it as Node
does. Deno asks to be allowed to load the library, with `--allow-ffi`, and to read the files and the environment,
with `--allow-read` and `--allow-env`.

## Compile a program

| JavaScript | Gives |
| --- | --- |
| `compile(program, device, hardware, options)` | A promise of the `clusters`, a `Map` from the name of a cluster to its `ClusterInstructions`, and of `generic`: what to set the local oscillators outside the clusters to, a `Map` from `lo0.frequency` to a number. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each has `fromFile(path)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `fromJson(text)`; `fromYaml(text)`; and `toJson()`. |
| `ClusterInstructions` | What one cluster does. `toJson()` and `fromJson(text)` take it to another process. |

The options of `compile` may each be left out:

| Option | What it is |
| --- | --- |
| `repetitions` | How many times the program is run: once if left out. |
| `inputs` | The value of each [`input`](./openqasm.md#inputs), by name: a number, a `bigint`, `true` or `false`, or an array, with an array in it for each dimension after the first. A duration is in seconds. |
| `includes` | The text of each [file it includes](./openqasm.md#included-files), by name. |
| `timeStep` | How long [`1dt`](./openqasm.md#the-unit-dt) is, in seconds. |
| `maxOperations` | The most operations the program may come to, those inside loops counted once. |

```js
import { compile, DeviceConfig, HardwareConfig } from '@placeholder/rfqontrol';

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

## The twin

`@placeholder/rfqontrol/twin` is a module of its own, so that a program for a real cluster does not load it.

| JavaScript | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `fromFile(path)`, for `.toml` too; `fromToml(text)`; and `toJson()`. |
| `Twin.start(chip, wiring, options)` | A promise of a `Twin`. The options are the name of the `cluster` in the wiring, the `port`, the `seed` of the noise and `modules`, a `Map` from a slot to a type such as `'QCM_RF'`. |
| `clusterAddress`, `rackAddresses` | Where the cluster listens, and a `Map` from the name of an SPI rack to where it does. |
| `stop()` | Nothing. Stops it: its instruments take no more connections. |

A twin that no variable holds any more is stopped too, whenever memory is cleaned up: keep it for as long as
clusters connect to it.

## Errors

Whatever is refused, or fails, throws an `RfqontrolError`, or rejects the promise with one; only a file that cannot
be read is an error of Node's. Its `kind` is
`'connection'`, `'timeout'`, `'protocol'`, `'instrument'`, `'unsupported'`, `'invalid input'`, `'stopped'` or
`'internal error'`. A mistake in a program has the `line` and the `column` it is at, from 1, and for many
refusals a [`detail`](./errors.md) that says what it is about.

```js
import { compile, DeviceConfig, HardwareConfig, RfqontrolError } from '@placeholder/rfqontrol';

const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');
try {
  await compile('qubit q;\nflip q;', device, hardware);
} catch (error) {
  if (error instanceof RfqontrolError) {
    console.log(error.kind, error.line, error.message);
  }
}
```
