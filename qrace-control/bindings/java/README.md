# qrace-control for Java

OpenQASM 3 programs compiled for Qblox clusters and run on them, on the JVM, with no Python. A digital twin of the
instruments and the chip stands in where there is no hardware.

> Every release has this package: [Installing](https://qrace-org.github.io/qrace/latest/installing.html) says how to get it.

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

The files are in [`crates/twin/twin/examples/data`](../../crates/twin/twin/examples/data). It needs Java 22 or later,
on Linux with glibc 2.34 or later (x86_64 or arm64) or on macOS (arm64). Run a program with
`--enable-native-access=ALL-UNNAMED`, as Java warns of a package that calls a library of C.
[The reference](../../docs/src/reference/java.md) has the rest.

| Folder | What it is |
| --- | --- |
| `src/` | The package, written by hand over the low layers, and its tests |
| `generated/` | The low layers of the library and of its twin, from the [wrapper generator](../../docs/src/reference/bindgen.md). Do not edit them: change the generator |
| `native/` | The libraries built for each system, by `scripts/build-libraries.sh` |
| `examples/` | Programs that run on a twin, a cluster or an SPI rack: the tests run them on emulators |

Build and test it here, with a JDK of version 22 or later:

```sh
scripts/build-libraries.sh
./gradlew test
scripts/test-package.sh
```
