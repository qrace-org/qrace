# qrace-control for JavaScript and TypeScript

OpenQASM 3 programs and schedules compiled for Qblox clusters and run on them, in Node, with no Python. A twin
of a chip stands in where there is no hardware.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

```js
import { readFileSync } from 'node:fs';

import { Cluster, compile, DeviceConfig, HardwareConfig } from '@qrace/control';
import { Chip, Twin, Wiring } from '@qrace/control/twin';

const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');
const program = readFileSync('bell.qasm', 'utf8');
const compiled = await compile(program, device, hardware, { repetitions: 100 });

const twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'));
const cluster = await Cluster.connect(twin.clusterAddress);
const results = await cluster.run(compiled.clusters.get('cluster'));
console.log(results.get('c[0]').values);
cluster.close();
twin.stop();
```

The files are in [`crates/twin/twin/examples/data`](../../crates/twin/twin/examples/data). It needs Node 22 or
later, or Bun or Deno, on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS (arm64).
[The reference](../../docs/src/reference/javascript.md) has the rest.

| Folder | What it is |
| --- | --- |
| `src/` | The package, written by hand over the low layers |
| `examples/` | Programs that run on a twin, on a cluster or on an SPI rack |
| `generated/` | The low layers of the library and of its twin, from the [wrapper generator](../../docs/src/reference/bindgen.md). Do not edit them: change the generator |
| `native/` | The addons built for each system, by `npm run build` |

Build and test it here:

```sh
npm ci
npm run build
npm test
npm run test:package
```

`npm test` also builds the emulator, which the tests of sequencers and SPI racks run. It runs one file of tests
at a time: each starts instruments on ports the system chooses, and a test that connects to one it stopped must
not find another's there.

The same tests run on Bun and on Deno, which load the addons as Node does, once `npm test` has built the package
and the emulator. The toolchain image has neither: their own images do, with the repository at `/work` and the
emulator where the toolchain image built it:

```sh
repository=$(git rev-parse --show-toplevel)
emulator=/work/target/toolchains/release/qrace-instruments-emulator
docker run --rm -v "$repository:/work:ro" -w /work/qrace-control/bindings/javascript -e QRACE_INSTRUMENTS_EMULATOR=$emulator oven/bun bun run test:bun
docker run --rm -v "$repository:/work:ro" -w /work/qrace-control/bindings/javascript -e QRACE_INSTRUMENTS_EMULATOR=$emulator denoland/deno task test:deno
```
