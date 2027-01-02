# Java

The package is in `bindings/java`, for Java 22 or later. It is written by hand over a low layer that qrace-control's
generator makes from the [C ABI](c-abi.md), and does what [the session](session.md) does in Rust.

```java
import java.nio.file.Path;
import java.util.List;
import java.util.Map;
import qrace.control.Chip;
import qrace.control.Twin;
import qrace.control.TwinOptions;
import qrace.control.Wiring;
import qrace.tuner.DeviceConfig;
import qrace.tuner.HardwareConfig;
import qrace.tuner.NodeConfig;
import qrace.tuner.Session;
import qrace.tuner.SessionOptions;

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
                System.out.println(session.getDeviceFile()); // the calibrated gates, for qrace-control
            }
        }
    }
}
```

The files are in `crates/tuner/tests/chips/two_transmons`. The twin is that of qrace-control's package. With real
instruments, leave it out and give the session the address of each cluster: `Map.of("cluster0", "192.168.0.2")`.

## Install

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build it from a checkout, use a Rust toolchain and a JDK:

```sh
cd bindings/java
scripts/build-library.sh   # for the system this runs on
./gradlew publish          # a Maven repository, in packages/
```

It is built for Linux (x86_64 or arm64) and macOS (arm64). A project takes it from there, with Gradle:

```kotlin
repositories {
    maven { url = uri("<path of the checkout>/qrace-tuner/bindings/java/packages") }
}

dependencies {
    implementation("io.github.qrace-org:qrace-tuner:2027.1.8")
}
```

Run a program with `--enable-native-access=ALL-UNNAMED`, or with `qrace.tuner` in its place where the package is a
module: Java warns of one that calls a library of C.

## Open a session

`Session.open(options)` connects to each cluster, and `close()` closes the connections.

`DeviceConfig`, `NodeConfig`, `HardwareConfig`, `SpiConfig`, `Limits` and `DeviceState` each have `fromFile(path)`, read
by the end of its name, `fromJson(text)` and `toJson()`. The hardware configuration also reads YAML, with
`fromYaml(text)`, and the others TOML, with `fromToml(text)`.

`new SessionOptions(qubits, deviceConfig, hardwareConfig, clusters)` has the qubits to tune, which the device file
numbers from 0 in this order, what is known of the chip, what its clusters are wired to, and the address of each cluster
by its name there. Each other option is given to a copy of the options:

| Option | What it is |
| --- | --- |
| `withNodeConfig(nodeConfig)` | How each node is run, where its defaults do not do. |
| `withCouplers(couplers, spiConfig, spiPort)` | The couplers to tune, the DAC that biases each, and the port of the SPI rack: a serial port, or `socket://HOST:PORT`. |
| `withStart(state)` | The `DeviceState` of an earlier session, to start from. |
| `withOutput(folder)` | The folder to write what is measured and found to. |
| `withTimeout(duration)` | How long a cluster may take to answer, and to run a program beyond how long it plays: a minute if left out. |
| `withDependsOn(nodes)` | The nodes that each node named here runs after, in place of its own. |
| `withLimits(limits)` | [How far the session may go](session.md#limits). |

A timeout of more than 49 days is refused.

## Tune

Each method returns once it is done, which may take hours: a program that has more to do calls it on another thread.
Threads may share a session. A call waits for the one before it, but while a tune runs any other than `stop` and
`close` is refused at once.

| Java | Does |
| --- | --- |
| `tune(target, onProgress)` | Runs a node and those it depends on, for each element that is not calibrated for them yet. Gives a `NodeRun` for each that ran, in order. |
| `runNodes(nodes, onProgress)` | Runs nodes in the order given, whatever they depend on. |
| `runNode(node)` | Runs one node, calibrated or not, and gives its `NodeRun`. |
| `stop()` | Asks a tune to stop before its next node, and a coupler's node, of a tune or of `runNode`, before its next current. The call that runs it then throws an exception of the kind `STOPPED`. |
| `getDeviceState()` | Gives what was found so far, to save with `toJson()` or start a later session from. `toCalibrationSeed()` writes it as the seed file that qrace-runner starts from. |
| `getDeviceFile()` | Gives the calibrated gates as OpenPulse, for a program of qrace-control to include as `device.inc`. |
| `close()` | Closes the connections. A tune is stopped, as by `stop()`, and they close as it ends. |

`onProgress`, which may be left out, is told as each node starts and as it ends. Its `Progress` has the `node`, its
`elements` and its `run`, which is null as it starts. What it throws stops the tune, and is thrown on once the node in
hand has run. A node whose start was told is in hand, and runs even so.

A `NodeRun` has the `node`, its `dataset`, the `fits` of each element it calibrated, and in `failures` an exception for
each it did not. A `Fit` is a `value` and its standard `error`, null if the fit gives none. A `Dataset` has its `axes`
and `variables` by name. A variable is a `ComplexVariable` for I and Q, whose `values` are each a `Complex`, or else a
`RealVariable`. The last axis varies fastest; `shape` is the length of each axis. `attributes` are the text of JSON, as
Java has no parser of its own.

## Without an instrument

`Recordings.readDataset(folder)` reads a dataset that a session with an output recorded, and
`Recordings.analyse(node, folder, element)` finds in it what the node would. This reads one of the repository, run from
`qrace-tuner/crates/tuner/tests/chips/two_transmons`:

```java
import java.nio.file.Path;
import qrace.tuner.Recordings;

public class Analyse {
    public static void main(String[] args) {
        var folder = Path.of("../../data/resonator_spectroscopy/20240904-151511-375");
        var fits = Recordings.analyse("resonator_spectroscopy", folder, "q06");
        System.out.println(fits.get("frequency").value());
    }
}
```

## Errors

What the library refuses, and what fails on an instrument, is a `TunerException`. Its `getMessage()` says why,
and its `getKind()` what went wrong: `CONNECTION`, `TIMEOUT`, `PROTOCOL`, `INSTRUMENT`, `UNSUPPORTED`, `INVALID_INPUT`,
`STOPPED`, `IO`, `ANALYSIS_FAILED` or `INTERNAL_ERROR`. An argument that cannot be used is an
`IllegalArgumentException`, or a `NullPointerException` if it is null, with its name. A call on a session that is closed
is an `IllegalStateException`, and a configuration's file that cannot be read an `IOException`.
