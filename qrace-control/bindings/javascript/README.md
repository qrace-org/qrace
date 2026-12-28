# rfqontrol for JavaScript and TypeScript

OpenQASM 3 programs compiled for Qblox clusters and run on them, in Node, with no Python. A twin of a chip
stands in where there is no hardware.

> `@placeholder/rfqontrol` stands for the name of the package, which is not chosen yet. Nothing is published.

```js
import { readFileSync } from 'node:fs';

import { Cluster, compile, DeviceConfig, HardwareConfig } from '@placeholder/rfqontrol';
import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';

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
later, or Bun or Deno, on Linux with glibc 2.35 or later (x86_64 or arm64) or on macOS (arm64).
[The reference](../../docs/src/reference/javascript.md) has the rest.

| Folder | What it is |
| --- | --- |
| `src/` | The package, written by hand over the low layers |
| `generated/` | The low layers of the library and of its twin, from the [wrapper generator](../../docs/src/reference/bindgen.md). Do not edit them: change the generator |
| `native/` | The addons built for each system, by `npm run build` |

Build and test it here:

```sh
npm ci
npm run build
npm test
npm run test:package
```

The same tests run on Bun and on Deno, which load the addons as Node does, once the package is built. The
toolchain image has neither: their own images do, with the repository at `/work`:

```sh
docker run --rm -v "$PWD/../..:/work:ro" -w /work/bindings/javascript oven/bun bun run test:bun
docker run --rm -v "$PWD/../..:/work:ro" -w /work/bindings/javascript denoland/deno task test:deno
```
