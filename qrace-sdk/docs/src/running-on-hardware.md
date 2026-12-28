# Running on hardware

This page is for a program on the computer that has the instruments. A quantum computer behind a server is sent
[a job](running-on-a-backend.md).

A circuit is an OpenQASM 3 program, and [rfqontrol](https://github.com/chalmersnextlabs/rfqontrol) runs one on a
Qblox cluster, or on its [twin](https://github.com/chalmersnextlabs/rfqontrol/blob/main/docs/src/reference/twin.md),
which simulates the chip and the instruments on this computer. Four steps take a circuit there and back, in Rust:

```rust
use std::collections::BTreeMap;

use alqontrol::{Target, TranspileOptions, get_counts_of_shots, transpile};
use rfqontrol::qblox::{AcquisitionValues, Cluster, HardwareConfig};
use rfqontrol::schedule::QuantumDevice;

// 1. Fit the circuit to the device.
let target = Target::from_device_config(&device_config)?;
let fitted = transpile(&circuit, &target, &TranspileOptions::default())?;

// 2. Compile its program for the cluster.
let device = QuantumDevice::from_json_or_yaml(&device_config)?;
let hardware = HardwareConfig::from_json_or_yaml(&hardware_config)?;
let compiled = rfqontrol::compile(&fitted.circuit.to_qasm(), shots, &device, &hardware)?;
let instructions = &compiled.clusters["cluster"];

// 3. Run it.
let mut cluster = Cluster::connect(address, timeout)?;
cluster.prepare(instructions)?;
cluster.start(instructions)?;
cluster.wait_done(instructions, timeout)?;

// 4. Count what each bit was measured as, shot by shot.
let mut measured = BTreeMap::new();
for (bit, result) in cluster.get_results(instructions)? {
    if let AcquisitionValues::Thresholded(values) = result.values {
        measured.insert(bit, values);
    }
}
let counts = get_counts_of_shots(&fitted.circuit, &measured)?;
```

In JavaScript, with the package of rfqontrol beside that of alqontrol, and the twin for a cluster:

```js
import { readFileSync } from 'node:fs';

import { getCountsOfShots, QuantumCircuit, Target, transpile } from '@placeholder/alqontrol';
import { Cluster, compile, DeviceConfig, HardwareConfig } from '@placeholder/rfqontrol';
import { Chip, Twin, Wiring } from '@placeholder/rfqontrol/twin';

const circuit = new QuantumCircuit(2, 2);
circuit.h(0);
circuit.cx(0, 1);
circuit.measure([0, 1], [0, 1]);

// 1. Fit the circuit to the device.
const target = Target.fromDeviceConfig(readFileSync('device.json', 'utf8'));
const { circuit: fitted } = await transpile(circuit, target);

// 2. Compile its program for the cluster.
const device = DeviceConfig.fromFile('device.json');
const hardware = HardwareConfig.fromFile('hardware.json');
const compiled = await compile(fitted.toQasm(), device, hardware, { repetitions: 500 });

// 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
const twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'));
const cluster = await Cluster.connect(twin.clusterAddress);
const results = await cluster.run(compiled.clusters.get('cluster'));
cluster.close();
twin.stop();

// 4. Count what each bit was measured as, shot by shot.
const measured = {};
for (const [bit, result] of results) {
  measured[bit] = result.values;
}
console.log(getCountsOfShots(fitted, measured));
```

In C#, likewise with the package of rfqontrol:

```csharp
using Alqontrol;
using Rfqontrol;

using var circuit = new QuantumCircuit(2, 2);
circuit.H(0);
circuit.Cx(0, 1);
circuit.Measure([0, 1], [0, 1]);

// 1. Fit the circuit to the device.
using var target = Target.FromDeviceConfig(File.ReadAllText("device.json"));
using var fitted = Transpiler.Transpile(circuit, target).Circuit;

// 2. Compile its program for the cluster.
using var device = DeviceConfig.FromFile("device.json");
using var hardware = HardwareConfig.FromFile("hardware.json");
var options = new CompileOptions { Repetitions = 500 };
using var compiled = Compiler.Compile(fitted.ToQasm(), device, hardware, options);

// 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
using var chip = Chip.FromFile("chip.toml");
using var wiring = Wiring.FromFile("wiring.toml");
using var twin = Twin.Start(chip, wiring);
using var cluster = Cluster.Connect(twin.ClusterAddress);
var results = cluster.Run(compiled.Clusters["cluster"]);

// 4. Count what each bit was measured as, shot by shot.
var measured = new Dictionary<string, double[]>();
foreach (var (bit, result) in results)
{
    measured[bit] = [.. ((ThresholdedResult)result).Values];
}
foreach (var (value, count) in Counts.FromShots(fitted, measured))
{
    Console.WriteLine($"{value}: {count}");
}
```

In Java, with the package of rfqontrol beside that of alqontrol:

```java
import alqontrol.*;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.List;
import rfqontrol.*;

public class Bell {
    public static void main(String[] args) throws Exception {
        try (var circuit = new QuantumCircuit(2, 2)) {
            circuit.h(0);
            circuit.cx(0, 1);
            circuit.measure(List.of(0, 1), List.of(0, 1));
            run(circuit);
        }
    }

    private static void run(QuantumCircuit circuit) throws Exception {
        var options = new CompileOptions().withRepetitions(500);

        // 1. Fit the circuit to the device.
        try (var target = Target.fromDeviceConfig(Files.readString(Path.of("device.json")));
                var fitted = Transpiler.transpile(circuit, target).circuit();
                // 2. Compile its program for the cluster.
                var device = DeviceConfig.fromFile(Path.of("device.json"));
                var hardware = HardwareConfig.fromFile(Path.of("hardware.json"));
                var compiled = Compiler.compile(fitted.toQasm(), device, hardware, options);
                // 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
                var chip = Chip.fromFile(Path.of("chip.toml"));
                var wiring = Wiring.fromFile(Path.of("wiring.toml"));
                var twin = Twin.start(chip, wiring);
                var cluster = Cluster.connect(twin.clusterAddress())) {
            var results = cluster.run(compiled.clusters().get("cluster"));

            // 4. Count what each bit was measured as, shot by shot.
            var measured = new HashMap<String, double[]>();
            results.forEach((bit, result) -> {
                var values = ((AcquisitionResult.Thresholded) result).values();
                measured.put(bit, values.stream().mapToDouble(value -> value).toArray());
            });
            Counts.fromShots(fitted, measured).forEach((value, count) -> System.out.println(value + ": " + count));
        }
    }
}
```

And in C++:

```cpp
#include <fstream>
#include <iostream>
#include <iterator>
#include <map>
#include <string>
#include <variant>
#include <vector>

#include <alqontrol.hpp>
#include <rfqontrol.hpp>
#include <rfqontrol/twin.hpp>

int main() {
    alqontrol::QuantumCircuit circuit(2, 2);
    circuit.h(0);
    circuit.cx(0, 1);
    circuit.measure({0, 1}, {0, 1});

    // 1. Fit the circuit to the device.
    std::ifstream file("device.json");
    const std::string device_config(std::istreambuf_iterator<char>(file), {});
    const auto target = alqontrol::Target::from_device_config(device_config);
    const auto fitted = alqontrol::transpile(circuit, target).circuit;

    // 2. Compile its program for the cluster.
    const auto device = rfqontrol::DeviceConfig::from_file("device.json");
    const auto hardware = rfqontrol::HardwareConfig::from_file("hardware.json");
    rfqontrol::CompileOptions options;
    options.repetitions = 500;
    const auto compiled = rfqontrol::compile(fitted.to_qasm(), device, hardware, options);

    // 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
    const auto chip = rfqontrol::Chip::from_file("chip.toml");
    const auto wiring = rfqontrol::Wiring::from_file("wiring.toml");
    const rfqontrol::Twin twin(chip, wiring);
    rfqontrol::Cluster cluster(twin.cluster_address());
    const auto results = cluster.run(compiled.clusters.at("cluster"));

    // 4. Count what each bit was measured as, shot by shot.
    std::map<std::string, std::vector<double>> measured;
    for (const auto& [bit, result] : results) {
        measured[bit] = std::get<rfqontrol::ThresholdedResult>(result).values;
    }
    for (const auto& [value, count] : alqontrol::get_counts_of_shots(fitted, measured)) {
        std::cout << value << ": " << count << "\n";
    }
}
```

And in Swift:

```swift
import Alqontrol
import Rfqontrol

var circuit = try QuantumCircuit(2, 2)
try circuit.h(0)
try circuit.cx(0, 1)
try circuit.measure([0, 1], [0, 1])

// 1. Fit the circuit to the device.
let target = try Target(deviceConfig: try String(contentsOfFile: "device.json", encoding: .utf8))
let fitted = try await transpile(circuit, target: target).circuit

// 2. Compile its program for the cluster.
let device = try DeviceConfig(contentsOfFile: "device.json")
let hardware = try HardwareConfig(contentsOfFile: "hardware.json")
let options = CompileOptions(repetitions: 500)
let compiled = try compile(fitted.toQASM(), device: device, hardware: hardware, options: options)

// 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
let chip = try Chip(contentsOfFile: "chip.toml")
let wiring = try Wiring(contentsOfFile: "wiring.toml")
let twin = try Twin(chip: chip, wiring: wiring)
defer { twin.stop() }
let cluster = try await Cluster.connect(to: twin.clusterAddress)
let results = try await cluster.run(compiled.clusters["cluster"]!)

// 4. Count what each bit was measured as, shot by shot.
var measured: [String: [Double]] = [:]
for (bit, result) in results {
    if case .thresholded(let values) = result.values {
        measured[bit] = values
    }
}
for (value, count) in try getCountsOfShots(fitted, measured).sorted(by: <) {
    print("\(value): \(count)")
}
```

And in Python:

```python
from pathlib import Path

import rfqontrol
from alqontrol import QuantumCircuit, Target, get_counts_of_shots, transpile
from rfqontrol.qblox import Cluster, HardwareConfig
from rfqontrol.twin import Chip, Twin, Wiring

circuit = QuantumCircuit(2, 2).h(0).cx(0, 1).measure([0, 1], [0, 1])

# 1. Fit the circuit to the device.
target = Target.from_device_config(Path("device.json").read_text())
fitted = transpile(circuit, target).circuit

# 2. Compile its program for the cluster.
device = rfqontrol.DeviceConfig.from_file("device.json")
hardware = HardwareConfig.from_file("hardware.json")
compiled = rfqontrol.compile(fitted.to_qasm(), device, hardware, repetitions=500)
instructions = compiled.clusters["cluster"]

# 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
chip = Chip.from_file("chip.toml")
wiring = Wiring.from_file("wiring.toml")
with Twin.start(chip, wiring) as twin, Cluster.connect(twin.cluster_address) as cluster:
    cluster.prepare(instructions)
    cluster.start(instructions)
    cluster.wait_done(instructions)
    results = cluster.get_results(instructions)

# 4. Count what each bit was measured as, shot by shot.
measured = {bit: result.values for bit, result in results.items()}
for bits, count in get_counts_of_shots(fitted, measured).items():
    print(f"{bits}: {count}")
```

And in Ruby:

```ruby
require 'alqontrol'
require 'rfqontrol'

circuit = Alqontrol::QuantumCircuit.new(2, 2).h(0).cx(0, 1).measure([0, 1], [0, 1])

# 1. Fit the circuit to the device.
target = Alqontrol::Target.from_device_config(File.read('device.json'))
fitted = Alqontrol.transpile(circuit, target).circuit

# 2. Compile its program for the cluster.
device = Rfqontrol::DeviceConfig.from_file('device.json')
hardware = Rfqontrol::HardwareConfig.from_file('hardware.json')
compiled = Rfqontrol.compile(fitted.to_qasm, device: device, hardware: hardware, repetitions: 500)

# 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
chip = Rfqontrol::Chip.from_file('chip.toml')
wiring = Rfqontrol::Wiring.from_file('wiring.toml')
results = Rfqontrol::Twin.start(chip, wiring) do |twin|
  Rfqontrol::Cluster.connect(twin.cluster_address) { |cluster| cluster.run(compiled.clusters['cluster']) }
end

# 4. Count what each bit was measured as, shot by shot.
measured = results.transform_values { |result| result.values.bits }
Alqontrol.get_counts_of_shots(fitted, measured).each { |bits, count| puts "#{bits}: #{count}" }
```

And in Dart:

```dart
import 'dart:io';

import 'package:alqontrol/alqontrol.dart';
import 'package:rfqontrol/rfqontrol.dart';

Future<void> main() async {
  final circuit = QuantumCircuit(2, 2)
    ..h(0)
    ..cx(0, 1)
    ..measure([0, 1], [0, 1]);

  // 1. Fit the circuit to the device.
  final target = Target.fromDeviceConfig(File('device.json').readAsStringSync());
  final fitted = (await transpile(circuit, target)).circuit;

  // 2. Compile its program for the cluster.
  final device = DeviceConfig.fromFile('device.json');
  final hardware = HardwareConfig.fromFile('hardware.json');
  final compiled = await compile(fitted.toQasm(), device: device, hardware: hardware, repetitions: 500);

  // 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
  final twin = await Twin.start(Chip.fromFile('chip.toml'), Wiring.fromFile('wiring.toml'));
  final cluster = await Cluster.connect(twin.clusterAddress);
  final results = await cluster.run(compiled.clusters['cluster']!);
  await cluster.close();
  await twin.stop();

  // 4. Count what each bit was measured as, shot by shot.
  final measured = {
    for (final MapEntry(key: bit, value: result) in results.entries)
      if (result.values case Thresholded(:final bits)) bit: bits,
  };
  getCountsOfShots(fitted, measured).forEach((bits, count) => print('$bits: $count'));
}
```

And in R:

```r
library(alqontrol)
library(rfqontrol)

circuit <- quantum_circuit(2, 2)$h(0)$cx(0, 1)$measure(c(0, 1), c(0, 1))

# 1. Fit the circuit to the device.
device_config <- paste(readLines("device.json"), collapse = "\n")
fitted <- transpile(circuit, target_from_device_config(device_config))$circuit

# 2. Compile its program for the cluster.
device <- read_device_config("device.json")
hardware <- read_hardware_config("hardware.json")
compiled <- compile_program(fitted$to_qasm(), device, hardware, repetitions = 500)

# 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
twin <- twin_start(read_chip("chip.toml"), read_wiring("wiring.toml"))
cluster <- cluster_connect(twin$cluster_address)
results <- cluster_run(cluster, compiled$clusters$cluster)
close(cluster)
close(twin)

# 4. Count what each bit was measured as, shot by shot.
measured <- lapply(results, function(result) result$values)
counts <- get_counts_of_shots(fitted, measured)
cat(paste0(names(counts), ": ", counts, "\n"), sep = "")
```

And in Go, whose package of rfqontrol is in its repository only, as [its reference][rfqontrol-go] says:

```go
package main

import (
	"context"
	"errors"
	"fmt"
	"log"
	"maps"
	"os"
	"slices"
	"time"

	alqontrol "github.com/chalmersnextlabs/alqontrol/bindings/go"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/qblox"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/schedule"
	"github.com/chalmersnextlabs/rfqontrol/bindings/go/twin"
)

const (
	shots   = 500
	timeout = 10 * time.Second
)

func main() {
	circuit, err := alqontrol.NewQuantumCircuit(2, 2)
	if err != nil {
		log.Fatal(err)
	}
	circuit.H(0)
	circuit.CX(0, 1)
	circuit.Measure([]int{0, 1}, []int{0, 1})

	// 1. Fit the circuit to the device.
	fitted, err := fit(circuit)
	if err != nil {
		log.Fatal(err)
	}

	// 2. Compile its program for the cluster.
	instructions, err := compile(fitted)
	if err != nil {
		log.Fatal(err)
	}

	// 3. Run it. With a cluster, leave out the twin and connect to the address of the cluster.
	running, err := startTwin()
	if err != nil {
		log.Fatal(err)
	}
	defer running.Stop()
	addresses, err := running.Addresses()
	if err != nil {
		log.Fatal(err)
	}
	results, err := run(addresses.Cluster, instructions)
	if err != nil {
		log.Fatal(err)
	}

	// 4. Count what each bit was measured as, shot by shot.
	measured := map[string][]float64{}
	for bit, result := range results {
		if result.Protocol == qblox.ThresholdedIQIntegration {
			measured[bit] = result.Thresholded
		}
	}
	counts, err := alqontrol.GetCountsOfShots(fitted, measured)
	if err != nil {
		log.Fatal(err)
	}
	for _, value := range slices.Sorted(maps.Keys(counts)) {
		fmt.Printf("%s: %d\n", value, counts[value])
	}
}

func fit(circuit *alqontrol.QuantumCircuit) (*alqontrol.QuantumCircuit, error) {
	device, err := os.ReadFile("device.json")
	if err != nil {
		return nil, err
	}
	target, err := alqontrol.TargetFromDeviceConfig(string(device))
	if err != nil {
		return nil, err
	}
	fitted, err := alqontrol.Transpile(context.Background(), circuit, target, nil)
	if err != nil {
		return nil, err
	}
	return fitted.Circuit, nil
}

func compile(circuit *alqontrol.QuantumCircuit) (instructions qblox.ClusterInstructions, err error) {
	program, err := circuit.ToQASM()
	if err != nil {
		return instructions, err
	}
	device, err := schedule.ReadDeviceConfig("device.json")
	if err != nil {
		return instructions, err
	}
	hardware, err := qblox.ReadHardwareConfig("hardware.json")
	if err != nil {
		return instructions, err
	}
	compiled, err := qblox.CompileProgram(program, device, hardware, shots)
	return compiled.Clusters["cluster"], err
}

func startTwin() (*twin.Twin, error) {
	chip, chipErr := twin.ReadChip("chip.toml")
	wiring, wiringErr := twin.ReadWiring("wiring.toml")
	if err := errors.Join(chipErr, wiringErr); err != nil {
		return nil, err
	}
	return twin.Start(chip, wiring, twin.Options{})
}

func run(address string, instructions qblox.ClusterInstructions) (map[string]qblox.AcquisitionResult, error) {
	cluster, err := qblox.Connect(address, timeout)
	if err != nil {
		return nil, err
	}
	defer cluster.Close()
	if err := cluster.Prepare(instructions); err != nil {
		return nil, err
	}
	if err := cluster.Start(instructions); err != nil {
		return nil, err
	}
	if err := cluster.WaitDone(instructions, timeout); err != nil {
		return nil, err
	}
	return cluster.GetResults(instructions)
}
```

[rfqontrol-go]: https://github.com/chalmersnextlabs/rfqontrol/blob/main/docs/src/reference/go.md

The counts have the keys that [a simulation](reference/simulator.md#counts) has, so the two are compared as they are.

`examples/twin/` has a chip of two qubits with its wiring, its device configuration and its hardware configuration,
and `crates/interface/rust/tests/twin.rs` runs circuits on it, as `scripts/test-on-twin.sh` of `bindings/javascript`,
`bindings/csharp`, `bindings/java`, `bindings/cpp`, `bindings/swift`, `bindings/python`, `bindings/ruby`,
`bindings/dart`, `bindings/r` and `bindings/go` does from its language: a Bell pair of 500 shots gives `00` and `11`,
but for a few shots, in about a second.

- **Qubits are reset first.** A cluster repeats a program without resetting anything. `transpile` starts a circuit
  with a `reset` of the qubits it uses, unless [told not to](reference/transpiler.md#options). Each needs its
  `reset.duration` in the device configuration.
- **Readout needs a threshold.** A measurement is a 0 or a 1 by `measure.acq_rotation` and `measure.acq_threshold`
  of the device configuration.
- **A cluster has limits a simulation has not.** rfqontrol's reference says which programs it
  [does not run](https://github.com/chalmersnextlabs/rfqontrol/blob/main/docs/src/reference/openqasm.md).
