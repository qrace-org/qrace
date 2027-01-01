# Java

The package is in `bindings/java`, for Java 22 or later. It is written by hand over the
[generated low layer](./bindgen.md#java) of the [C ABI](./c-abi.md). It compiles a program, runs it on a cluster and
starts a [twin](./twin.md); what it does not have yet is on the [roadmap](../../../../ROADMAP.md#2-the-languages-and-their-packages).
The layer is two classes that are not `public`, `QraceControlLayer` and `QraceTwinLayer`: a program sees the classes of
`qrace-control` and none of it, whether it is a module or not.

```java
import java.nio.file.Files;
import java.nio.file.Path;
import qrace.control.AcquisitionResult;
import qrace.control.Chip;
import qrace.control.Cluster;
import qrace.control.CompileOptions;
import qrace.control.Compiler;
import qrace.control.DeviceConfig;
import qrace.control.HardwareConfig;
import qrace.control.Twin;
import qrace.control.Wiring;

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

Every release has the package: [Installing](../../../../docs/src/installing.md) says how to get it.
To build it from a checkout, for the system it is built on, use a Rust toolchain and a JDK:

```sh
cd bindings/java
scripts/build-libraries.sh   # the library and its twin
./gradlew publish            # a Maven repository, in packages/
```

A project takes the package from there, with Gradle:

```kotlin
repositories {
    maven { url = uri("<path of the checkout>/qrace-control/bindings/java/packages") }
}

dependencies {
    implementation("io.github.qrace-org:qrace-control:2027.1.2")
}
```

It runs on Linux with glibc 2.34 or later (x86_64 or arm64) and on macOS (arm64). Java asks that a program allows its
packages to call a library of C, and warns of it from version 24 on, unless it is run with
`--enable-native-access=ALL-UNNAMED`. A program that is a module writes `requires qrace.control;` and is run with
`--enable-native-access=qrace.control`.

The package copies its libraries to a temporary file to open them. Where programs may not run from the folder of those,
give it the files themselves: `-Dqrace.control.library=` and `-Dqrace.twin.library=`, each with a path.

What holds memory of the library is `AutoCloseable`: a `try` closes it as above, and Java does if nothing holds it any
more. The other examples of this page are the body of a `main`, and start with these lines:

```text
import qrace.control.*;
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
| `withLoopStrategy(strategy)` | `Operations.LoopStrategy.UNROLLED` writes every loop out. Left out, or `REALTIME`, a `for` that the instrument can step is [run as its loop](./openqasm.md#sweeps). |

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
| `stopRun()` | Nothing. Stops the run from another thread: see [Stopping a run](./qblox-compiler.md#stopping-a-run). |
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

## Outputs

| Java | Gives |
| --- | --- |
| `Outputs.computeOutputs(program, results, options, device)` | The `output` variables of a program from the results of a run of it: an `OutputResult` by name, sorted by it, with its `kind()`, `width()`, `shape()` and `values()`. The options are those the program was compiled with, its repetitions among them; they and the device may be left out. |
| `Outputs.joinBits(results, register)` | One `long` for each repetition, whose bit `k` is what `register[k]` was measured as. Bit 63 is the sign of the `long`. |

## Schedules

A schedule is built of the [operations](./schedule.md) of `Operations`, or read from a file, placed in time with the
device configuration and compiled for the clusters:

```java
ScheduleBuilder builder = new ScheduleBuilder("excite", 100)
    .add(Operations.reset(List.of("q0")))
    .add(Operations.x("q0"))
    .add(Operations.measure(List.of("q0")));
try (var schedule = builder.build();
        var device = DeviceConfig.fromFile(Path.of("device.json"));
        var hardware = HardwareConfig.fromFile(Path.of("hardware.json"));
        var timed = Compiler.compileToDevice(schedule, device);
        var compiled = Compiler.compileTimedSchedule(timed, hardware)) {
    System.out.println(compiled.clusters().keySet());
}
```

| Java | Gives |
| --- | --- |
| `Operations` | A method for each operation, with Python's name in camel case: `LoopOperation` is `Operations.loopOperation(body, repetitions)`, and so on. Each takes what the operation requires, in Python's order, and has a second form that takes after it what may be left out, each null for its default. Each gives an `Operation`. |
| `new ScheduleBuilder(name, repetitions, clocks, duration)` | `add(operation, placement)` places an operation, or a `Schedule` as one, and gives the builder back; `build()` gives the `Schedule`, and `size()` how many were added. |
| `Placement`, `TimingConstraint` | When an operation starts relative to another: `new Placement().withLabel("first")`, and `withRelTime`, `withRefOp`, `withRefPt`, `withRefPtNew` and `withTimingConstraints`. A `ReferencePoint` is `START`, `CENTER` or `END`. |
| `Schedule`, `TimedSchedule` | Read with `fromFile(path)` or `fromJson(text)`, and written with `toJson()`. `schedule.withRepetitions(n)` is a copy run `n` times. |
| `Compiler.convertToSchedule(program, options, device)` | The `Schedule` a program is, run as many times as the options say. The options are those of `compile`; they and the device, which a `durationof` or a `stretch` of gates needs, may be left out. |
| `Compiler.compileToDevice(schedule, device)` | The `TimedSchedule` of a schedule. |
| `Compiler.compileTimedSchedule(timed, hardware)` | What `compile` gives. |
| `Compiler.inspectProgram(program, includes)` | The text of JSON of [what a program declares](./python.md#run-a-program), without converting it. |

## Sequencers

A `Cluster` also runs its sequencers one by one, under Python's names: `uploadSequence(slot, sequencer, sequence)`,
`armSequencer`, `startSequencer`, `stopSequencer`, `startAllSequencers`, `stopAllSequencers`, `arm`,
`getSequencerStatus`, `waitForSequencer(slot, sequencer, timeout)`, `getAcquisitions`, `deleteAcquisitionData`,
`storeScopeAcquisition` and `checkErrorQueue`. A `Sequence` has a program in Q1ASM and, by name, its waveforms,
weights and acquisitions: `new Sequence(program)`, `new Sequence(program, waveforms, weights, acquisitions)` with a
`Waveform` and an `AcquisitionSpec` for each, or `Sequence.fromFile(path)` for one of
[qblox-instruments' files](./qblox-cluster.md). An attribute a sequence lacks, and a name given twice in a file, are
refused.

The settings are read and set with `setReferenceSource`, `setModuleParameter` and `getModuleParameter`, which take a
`ModuleParameter`, and `getChannelMap`, `setChannelMap`, `getAcquisitionChannelMap` and `setAcquisitionChannelMap`,
each with a `ChannelMap` of the two paths. A configuration is the text of JSON, as the cluster keeps it:
`getSequencerConfig` and `updateSequencerConfig(slot, sequencer, "{\"/awg/0/nco/freq_hz\": 1e8}")`, `getScopeConfig`
and `updateScopeConfig`, and `getIoChannelConfig`, `updateIoChannelConfig` and `getIoChannelScopeData`.

## SPI racks

```java
try (var chip = Chip.fromFile(Path.of("chip.toml"));
        var wiring = Wiring.fromFile(Path.of("wiring.toml"));
        var twin = Twin.start(chip, wiring);
        // In the laboratory this is a serial port, such as /dev/ttyACM0.
        var rack = SpiRack.connect(twin.rackAddresses().get("spi"))) {
    rack.addSpiModule(4, SpiModuleType.S4G);
    rack.setRamp(4, 1, new SpiRack.Ramp(10e-3, 0.1e-3));
    rack.setCurrent(4, 1, 1.5e-3);
    System.out.println(rack.getCurrent(4, 1));
}
```

| Java | Gives |
| --- | --- |
| `SpiRack.connect(port, timeout)` | A rack, which has a second to answer anything if the timeout is left out. |
| `getFirmwareVersion()`, `getTemperature()`, `getBatteryVoltages()` | What the controller reports. |
| `addSpiModule(address, type)`, `getModules()` | The modules of the rack, `SpiModuleType.S4G` or `D5A`, by address. |
| `setCurrent`, `getCurrent`, `setVoltage`, `getVoltage`, `setDacsZero` | The outputs, in amperes and volts. |
| `addCouplers(spiConfig)`, `setCouplerCurrent`, `getCouplerCurrent` | The current of a [coupler](./spi-rack.md#couplers) by its name. |
| `setSpan`, `getSpan`, `getStepsize` | The `Span` of a DAC, such as `RANGE_MAX_BI`. |
| `setRamp`, `getRamp`, `clearRamp`, `isRamping()`, `stopRamp()` | The ramp of a DAC, a `SpiRack.Ramp` of its `rate` and `maxStep`, or null. `isRamping` and `stopRamp` do not wait for a ramp on its way. |

The calls of a [rack](./spi-rack.md) take turns, and each waits for its ramp: a program stops one from another
thread.

`bindings/java/examples` has programs for instruments: `RunSchedule`, `RunSequence`, `SetSpiRack`, and `RunTwoQubits`,
which sets the flux biases on a rack and then runs a program on a cluster.

## The twin

| Java | Gives |
| --- | --- |
| `Chip`, `Wiring` | What the [twin](./twin.md) plays. Each has `fromFile(path)`, for `.toml` too; `fromToml(text)`; and `toJson()`. |
| `new Chip(values)`, `new Wiring(values)` | The same of values: `ChipValues`, with a `Transmon` and a `Resonator` for each transmon and a `Coupler` for each coupler, and `WiringValues`, with a `Connector` for each drive, the `Feedline`s, and a `FluxLine` and a `BiasLine` for each coupler. `getValues()` gives them back, with what was left out. |
| `Twin.start(chip, wiring, options)` | A `Twin`. The `TwinOptions` are `withCluster`, the name of the cluster in the wiring; `withPort`; `withSeed`, that of the noise; `withModules`, a `ModuleType` by slot; `withIdn`, what the cluster answers to `*IDN?`; and `withOtherClusters`, an `OtherCluster` for each further cluster the wiring names. |
| `clusterAddress()`, `otherClusterAddresses()`, `rackAddresses()` | Where the cluster listens, and where each further cluster and each SPI rack does, by name. |
| `close()` | Nothing. Stops it: its instruments take no more connections. |

A twin that nothing holds any more is stopped too, whenever memory is cleaned up. Keep it in a `try`, as above, for as
long as clusters connect to it.

## Errors

What the library refuses, and what fails on an instrument, is a `ControlException`. Its `getKind()` is an
`ErrorKind`: `CONNECTION`, `TIMEOUT`, `PROTOCOL`, `INSTRUMENT`, `UNSUPPORTED`, `INVALID_INPUT`, `STOPPED` or
`INTERNAL_ERROR`. A mistake in a program has the `getLine()` and the `getColumn()` it is at, from 1, and for many
refusals a [`getDetail()`](./errors.md), the text of JSON that says what it is about.

```java
try (var device = DeviceConfig.fromFile(Path.of("device.json"));
        var hardware = HardwareConfig.fromFile(Path.of("hardware.json"))) {
    Compiler.compile("qubit q;\nflip q;", device, hardware);
} catch (ControlException error) {
    System.out.println(error.getKind() + " at line " + error.getLine() + ": " + error.getMessage());
}
```

An argument that is no value of its parameter, such as a negative number of repetitions, is an
`IllegalArgumentException`, or a `NullPointerException` if it is null, as elsewhere in Java. A call on what was
closed is an `IllegalStateException`, and a file that cannot be read an `IOException`.
