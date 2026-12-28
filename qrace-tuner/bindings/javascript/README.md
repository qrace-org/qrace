# rfqontrol-tuner for JavaScript and TypeScript

Superconducting qubits tuned up through rfqontrol, in Node 22 or later, with no Python: on real instruments, or on the
twin of rfqontrol's own package.

> `@placeholder/rfqontrol-tuner` stands for the name of the package, which is not chosen yet. Nothing is published:
> build the package here.

```js
import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';
import { DeviceConfig, HardwareConfig, NodeConfig, Session } from '@placeholder/rfqontrol-tuner';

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
console.log(await session.getDeviceFile()); // the calibrated gates, for rfqontrol

session.close();
twin.stop();
```

The files are in `crates/tuner/tests/chips/two_transmons` of rfqontrol-tuner's repository. The reference,
`docs/src/reference/javascript.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `src/`, `examples/` | The package, written by hand over the low layer |
| `generated/` | The low layer, from rfqontrol's wrapper generator. Do not edit it: `CONTRIBUTING.md` says how it is made |
| `native/` | The addon built for each system, by `scripts/build-addon.sh` |

Build and test it with a Rust toolchain and Node. The tests build rfqontrol's package too, for its twin:

```sh
scripts/test.sh
```
