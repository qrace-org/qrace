# Java

The package is in `bindings/java`, for Java 22 or later. It is written by hand over the
[generated low layer](./bindgen.md#java) of the [C ABI](./c-abi.md). It compiles a program, runs it on a cluster and
starts a [twin](./twin.md); what it does not have yet is on the [roadmap](../roadmap.md#wrappers-in-other-languages).
The layer is two classes that are not `public`, `RfqontrolLayer` and `RfqontrolTwinLayer`: a program sees the classes of
`rfqontrol` and none of it, whether it is a module or not.

```java
import java.nio.file.Files;
import java.nio.file.Path;
import rfqontrol.AcquisitionResult;
import rfqontrol.Chip;
import rfqontrol.Cluster;
import rfqontrol.CompileOptions;
import rfqontrol.Compiler;
import rfqontrol.DeviceConfig;
import rfqontrol.HardwareConfig;
import rfqontrol.Twin;
import rfqontrol.Wiring;

public class Bell {
    public static void main(String[] args) throws Exception {
        String program = Files.readString(Path.of("bell.qasm"));
        CompileOptions options = new CompileOptions().withRepetitions(100);

        try (var device = DeviceConfig.fromFile(Path.of("device.json"));
                var hardware = HardwareConfig.fromFile(Path.of("hardware.json"));
                var compiled = Compiler.compile(program, device, hardware, options);
                var chip = Chip.fromFile(Path.of("chip.toml"));
                var wiring = Wiring.fromFile(Path.of("wiring.toml"));
                var twin = Twin.start(chip, wiring);
                var cluster = Cluster.connect(twin.clusterAddress())) {
            var results = cluster.run(compiled.clusters().get("cluster"));
            if (results.get("c[0]") instanceof AcquisitionResult.Thresholded bits) {
                System.out.println(bits.values()); // a 0 or a 1 for each repetition
            }
        }
    }
}
```

The files are in `crates/twin/twin/examples/data`. For a cluster in the laboratory, leave out the twin and
connect to the address of the cluster: `Cluster.connect("192.168.0.2")`.

## Install

`placeholder:rfqontrol` stands for the name of the package, which is not chosen yet, and nothing is published.
Until it is, build it from a checkout, for the system it is built on, with a Rust toolchain and a JDK:

```sh
cd bindings/java
scripts/build-libraries.sh   # the library and its twin
./gradlew publish            # a Maven repository, in packages/
```

A project takes the package from there, with Gradle:

```kotlin
repositories {
    maven { url = uri("<path of the checkout>/bindings/java/packages") }
}

dependencies {
    implementation("placeholder:rfqontrol:2026.12.0")
}
```

It runs on Linux with glibc 2.35 or later (x86_64 or arm64) and on macOS (arm64). Java asks that a program allows its
packages to call a library of C, and warns of it from version 24 on, unless it is run with
`--enable-native-access=ALL-UNNAMED`. A program that is a module writes `requires rfqontrol;` and is run with
`--enable-native-access=rfqontrol`.

The package copies its libraries to a temporary file to open them. Where programs may not run from the folder of those,
give it the files themselves: `-Drfqontrol.library=` and `-Drfqontrol.twin.library=`, each with a path.

What holds memory of the library is `AutoCloseable`: a `try` closes it as above, and Java does if nothing holds it any
more. The other examples of this page are the body of a `main`, and start with these lines:

```text
import rfqontrol.*;
import java.nio.file.*;
import java.time.*;
import java.util.*;
```

## Compile a program

| Java | Gives |
| --- | --- |
| `Compiler.compile(program, device, hardware, options)` | A `CompiledInstructions`: `clusters()`, the `ClusterInstructions` of each cluster by name, and `generic()`, what to set the local oscillators outside the clusters to, by name, as `lo0.frequency`. |
| `DeviceConfig`, `HardwareConfig` | The [device](./device-configuration.md) and the hardware configuration. Each has `fromFile(path)`, read by the end of its name, `.json`, `.yaml` or `.yml`; `fromJson(text)`; `fromYaml(text)`; and `toJson()`. |
| `ClusterInstructions` | What one cluster does. `toJson()` and `fromJson(text)` take it to another process. |

The `CompileOptions` may be left out, and so may each of them:

| Option | What it is |
| --- | --- |
| `withRepetitions(count)` | How many times the program is run: once if left out. |
| `withInput(name, value)` | The value of one [`input`](./openqasm.md#inputs): a `boolean`, an `int`, a `long`, a `double`, or an array of them, as an `int[]` or a `double[][]`. A duration is in seconds. |
| `withInclude(name, text)` | The text of one [file it includes](./openqasm.md#included-files). |
| `withTimeStep(seconds)` | How long [`1dt`](./openqasm.md#the-unit-dt) is. |
| `withMaxOperations(count)` | The most operations the program may come to, those inside loops counted once. |

```java
String program = """
    include "stdgates.inc";
    input angle theta;
    qubit q;
    rx(theta) q;
    bit c = measure q;
    """;
CompileOptions options = new CompileOptions().withInput("theta", Math.PI / 2);
try (var device = DeviceConfig.fromFile(Path.of("device.json"));
        var hardware = HardwareConfig.fromFile(Path.of("hardware.json"));
        var compiled = Compiler.compile(program, device, hardware, options)) {
    System.out.println(compiled.clusters().keySet());
}
```

## Run it on a cluster

Every call waits for the cluster; a program that has other work to do meanwhile makes it on another thread. The calls
on one cluster are done one after the other, from whichever threads they come. A timeout is a `Duration`, and 10
seconds if left out.

| Java | Gives |
| --- | --- |
| `Cluster.connect(address, timeout)` | A `Cluster`. The timeout is for the connection, and for each answer after it. |
| `getIdentity()` | An `Identity`: `manufacturer`, `model`, and `serial` and `firmwareVersion`, null if the cluster does not say them. |
| `getModules()` | Each `ClusterModule` by its slot: `slot`, `model` and `isRf`. |
| `prepare(instructions)`, `start(instructions)` | Nothing. Sets the cluster up, and starts all its sequencers together. |
| `waitDone(instructions, timeout)` | Nothing, once every sequencer has stopped. |
| `getResults(instructions)` | The [results](#results). |
| `run(instructions, timeout)` | The results, after the four steps above with no other call between them. The timeout is that of `waitDone`. |
| `close()` | Nothing. Closes the connection. A run under way on another thread fails at its next step. |

## Results

The results are by the label of an acquisition, `c` for a bit and `c[0]` for one of a register. Which record of
`AcquisitionResult` a result is says what its values are:

| Record | Has |
| --- | --- |
| `Thresholded` | `values()`: a 0 or a 1 for each repetition, or the fraction that were 1 if they were averaged |
| `Iq` | `values()`: points of the IQ plane, each a `Complex` |
| `Counts` | `values()`: counts of triggers |
| `Distribution` | `counts()` of triggers, and how many repetitions had each, `occurrences()` |
| `Times` | `values()`: times, in nanoseconds |
| `TimeTraces` | `values()`: for each window, the times of its triggers, in nanoseconds |

Each has the `protocol()` it was acquired with, the `binMode()` and the `repetitions()` its values hold. A value that
nothing was acquired for is `NaN`. See [Results](./qblox-compiler.md#results).

## The twin

| Java | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `fromFile(path)`, for `.toml` too; `fromToml(text)`; and `toJson()`. |
| `Twin.start(chip, wiring, options)` | A `Twin`. The `TwinOptions` are `withCluster`, the name of the cluster in the wiring; `withPort`; `withSeed`, that of the noise; and `withModules`, a `ModuleType` by slot. |
| `clusterAddress()`, `rackAddresses()` | Where the cluster listens, and where each SPI rack does, by name. |
| `close()` | Nothing. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, whenever memory is cleaned up. Keep it in a `try`, as above, for as
long as clusters connect to it.

## Errors

What the library refuses, and what fails on an instrument, is an `RfqontrolException`. Its `getKind()` is an
`ErrorKind`: `CONNECTION`, `TIMEOUT`, `PROTOCOL`, `INSTRUMENT`, `UNSUPPORTED`, `INVALID_INPUT`, `STOPPED` or
`INTERNAL_ERROR`. A mistake in a program has the `getLine()` and the `getColumn()` it is at, from 1, and for many
refusals a [`getDetail()`](./errors.md), the text of JSON that says what it is about.

```java
try (var device = DeviceConfig.fromFile(Path.of("device.json"));
        var hardware = HardwareConfig.fromFile(Path.of("hardware.json"))) {
    Compiler.compile("qubit q;\nflip q;", device, hardware);
} catch (RfqontrolException error) {
    System.out.println(error.getKind() + " at line " + error.getLine() + ": " + error.getMessage());
}
```

An argument that is no value of its parameter, such as a negative number of repetitions, is an
`IllegalArgumentException`, or a `NullPointerException` if it is null, as elsewhere in Java. A call on what was
closed is an `IllegalStateException`, and a file that cannot be read an `IOException`.
