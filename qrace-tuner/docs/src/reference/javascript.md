# JavaScript and TypeScript

The package is in `bindings/javascript`, for Node 22 or later, with its own types for TypeScript. It is written by hand
over a low layer that qrace-control's generator makes from the [C ABI](c-abi.md), and does what [the session](session.md)
does in Rust.

```js
import { Chip, Twin, Wiring } from '@qrace/control/twin';
import { DeviceConfig, HardwareConfig, NodeConfig, Session } from '@qrace/tuner';

const chip = Chip.fromFile('chip.toml');
const wiring = Wiring.fromFile('wiring.toml');
const twin = await Twin.start(chip, wiring, { cluster: 'cluster0' });
const session = await Session.open({
  qubits: ['q06'],
  deviceConfig: DeviceConfig.fromFile('device_config.toml'),
  nodeConfig: NodeConfig.fromFile('node_config.toml'),
  hardwareConfig: HardwareConfig.fromFile('hardware.json'),
  clusters: { cluster0: twin.clusterAddress },
});

for (const { node, fits } of await session.tune('rabi_oscillations')) {
  for (const [name, fit] of fits.get('q06') ?? []) {
    console.log(`${node}: ${name} = ${fit.value}`);
  }
}
console.log(await session.getDeviceFile()); // the calibrated gates, for qrace-control

session.close();
twin.stop();
```

The files are in `crates/tuner/tests/chips/two_transmons`. The twin is that of qrace-control's package. With real
instruments, leave it out and give the session the address of each cluster: `{ cluster0: '192.168.0.2' }`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build it from a checkout, use a Rust toolchain:

```sh
cd bindings/javascript
scripts/build-package.sh   # with the addon for this system; says where the package is, for `npm install`
```

It is built for Linux (x86_64 or arm64) and macOS (arm64).

## Open a session

`Session.open(options)` connects to each cluster, and gives a promise of a `Session`. `close()` closes the connections,
and so does the end of a block that declares the session with `using`, where the language has it.

`DeviceConfig`, `NodeConfig`, `HardwareConfig`, `SpiConfig`, `Limits` and `DeviceState` each have `fromFile(path)`, read
by the end of its name, `fromJson(text)` and `toJson()`. The hardware configuration also reads YAML, with
`fromYaml(text)`, and the others TOML, with `fromToml(text)`.

| Option | What it is |
| --- | --- |
| `qubits` | The qubits to tune, which the device file numbers from 0 in this order. |
| `deviceConfig`, `hardwareConfig` | What is known of the chip, and what its clusters are wired to. |
| `clusters` | The address of each cluster, by its name in the hardware configuration. |

The others may each be left out:

| Option | What it is |
| --- | --- |
| `nodeConfig` | How each node is run, where its defaults do not do. |
| `couplers`, `spiConfig`, `spiPort` | The couplers to tune, the DAC that biases each, and the port of the SPI rack: a serial port, or `socket://HOST:PORT`. |
| `start` | The `DeviceState` of an earlier session, to start from. |
| `output` | The folder to write what is measured and found to. |
| `timeout` | How long a cluster may take to answer, and to run a program beyond how long it plays, in seconds: 60 if left out. |
| `dependsOn` | The nodes that each node named here runs after, in place of its own. |
| `limits` | [How far the session may go](session.md#limits). |

A `timeout` of more than 49 days is refused.

## Tune

Every method but `stop` and `close` gives a promise, and none holds up the event loop. A call waits for the one before
it, but while a tune runs any other than `stop` and `close` is refused at once.

| JavaScript | Does |
| --- | --- |
| `tune(target, onProgress)` | Runs a node and those it depends on, for each element that is not calibrated for them yet. Gives a `NodeRun` for each that ran, in order. |
| `runNodes(nodes, onProgress)` | Runs nodes in the order given, whatever they depend on. |
| `runNode(node)` | Runs one node, calibrated or not, and gives its `NodeRun`. |
| `stop()` | Asks a tune to stop before its next node, and a coupler's node, of a tune or of `runNode`, before its next current. The call that runs it is then rejected with an error of the kind `'stopped'`. |
| `getDeviceState()` | Gives what was found so far, to save with `toJson()` or start a later session from. `toCalibrationSeed()` writes it as the seed file that qrace-runner starts from. |
| `getDeviceFile()` | Gives the calibrated gates as OpenPulse, for a program of qrace-control to include as `device.inc`. |
| `close()` | Closes the connections, once the calls made before it are done. A tune is stopped, as by `stop()`, and they close as it ends. A call made after it is refused. |

`onProgress`, which may be left out, is told as each node starts and as it ends, and the tune waits for the promise it
may give. It is given the `node`, its `elements` and, once it has run, its `run`. What it throws stops the tune, whose
promise is rejected with it once the node in hand has run. A node whose start was told is in hand, and runs even so.

A `NodeRun` has the `node`, its `dataset`, the `fits` of each element it calibrated, and in `failures` an error for each
it did not. These are each a `Map`. A `Fit` is a `value` and its standard `error`, left out if the fit gives none. A
`Dataset` has its `axes` and `variables`, each a `Map` by name. The `values` of a variable are numbers or, for I and Q,
points `{ re, im }`, which `isComplex` says, the last axis varying fastest; `shape` is the length of each axis.
`attributes` are objects, read from JSON.

As many calls that wait run at once as the computer has processors, or 4 if it has fewer, and the rest wait their turn.
They have threads of their own, so reading a file does not wait for them.

## Without an instrument

`readDataset(folder)` reads a dataset that a session with an `output` recorded, and `analyse(node, folder, element)`
finds in it what the node would. Both give a promise. This reads one of the repository, run from
`qrace-tuner/crates/tuner/tests/chips/two_transmons`:

```js
import { analyse } from '@qrace/tuner';

const folder = '../../data/resonator_spectroscopy/20240904-151511-375';
const fits = await analyse('resonator_spectroscopy', folder, 'q06');
console.log(fits.get('frequency').value);
```

## Errors

What the library refuses, and what fails on an instrument, is a `TunerError`; only a configuration's file that
cannot be read is an error of Node's. Its `message` says why, and its `kind` what went wrong: `'connection'`,
`'timeout'`, `'protocol'`, `'instrument'`, `'unsupported'`, `'invalid input'`, `'stopped'`, `'io'`, `'analysis failed'`
or `'internal error'`. An argument that cannot be used is of the kind `'invalid input'`, and so is a call on a session
that is closed.
