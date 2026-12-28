# rfqontrol-tuner for Java

Superconducting qubits tuned up through rfqontrol, in Java 22 or later, with no Python: on real instruments, or on the
twin of rfqontrol's own package.

> `placeholder:rfqontrol-tuner` stands for the name of the package, which is not chosen yet. Nothing is published:
> build the package here.

```java
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import rfqontrol.Chip;
import rfqontrol.Twin;
import rfqontrol.TwinOptions;
import rfqontrol.Wiring;
import rfqontrol.tuner.DeviceConfig;
import rfqontrol.tuner.HardwareConfig;
import rfqontrol.tuner.NodeConfig;
import rfqontrol.tuner.Session;
import rfqontrol.tuner.SessionOptions;

public class TuneQubit {
    public static void main(String[] args) throws Exception {
        try (var chip = Chip.fromFile(Path.of("chip.toml"));
                var wiring = Wiring.fromFile(Path.of("wiring.toml"));
                var twin = Twin.start(chip, wiring, new TwinOptions().withCluster("cluster0"));
                var deviceConfig = DeviceConfig.fromFile(Path.of("device_config.toml"));
                var nodeConfig = NodeConfig.fromFile(Path.of("node_config.toml"));
                var hardwareConfig = HardwareConfig.fromFile(Path.of("hardware.json"))) {
            var clusters = Map.of("cluster0", twin.clusterAddress());
            var options = new SessionOptions(List.of("q06"), deviceConfig, hardwareConfig, clusters)
                .withNodeConfig(nodeConfig);
            try (var session = Session.open(options)) {
                for (var run : session.tune("rabi_oscillations")) {
                    run.fits().get("q06").forEach(
                        (name, fit) -> System.out.println(run.node() + ": " + name + " = " + fit.value()));
                }
                System.out.println(session.getDeviceFile()); // the calibrated gates, for rfqontrol
            }
        }
    }
}
```

The files are in `crates/tuner/tests/chips/two_transmons` of rfqontrol-tuner's repository. Run a program with
`--enable-native-access=ALL-UNNAMED`, as Java warns of a package that calls a library of C. The reference,
`docs/src/reference/java.md`, has the rest.

| Folder | What it is |
| --- | --- |
| `src/`, `examples/` | The package, written by hand over the low layer |
| `generated/` | The low layer, from rfqontrol's wrapper generator. Do not edit it: `CONTRIBUTING.md` says how it is made |
| `native/` | The library built for each system, by `scripts/build-library.sh` |
| `tests/` | A project of its own, which takes the package as a user does |

Build and test it with a Rust toolchain and a JDK. The tests build rfqontrol's package too, for its twin:

```sh
scripts/test.sh
```
