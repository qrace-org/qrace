# Running on hardware

A circuit is an OpenQASM 3 program, and [rfqontrol](https://github.com/chalmersnextlabs/rfqontrol) runs one on a
Qblox cluster, or on its [twin](https://github.com/chalmersnextlabs/rfqontrol/blob/main/docs/src/reference/twin.md),
which simulates the chip and the instruments on this computer. Four steps take a circuit there and back:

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

The counts have the keys that [a simulation](reference/simulator.md#counts) has, so the two are compared as they are.

`examples/twin/` has a chip of two qubits with its wiring, its device configuration and its hardware configuration,
and `crates/interface/rust/tests/twin.rs` runs circuits on it: a Bell pair of 500 shots gives `00` and `11`, but for
a few shots, in about a second.

- **Qubits are reset first.** A cluster repeats a program without resetting anything. `transpile` starts a circuit
  with a `reset` of the qubits it uses, unless [told not to](reference/transpiler.md#options). Each needs its
  `reset.duration` in the device configuration.
- **Readout needs a threshold.** A measurement is a 0 or a 1 by `measure.acq_rotation` and `measure.acq_threshold`
  of the device configuration.
- **A cluster has limits a simulation has not.** rfqontrol's reference says which programs it
  [does not run](https://github.com/chalmersnextlabs/rfqontrol/blob/main/docs/src/reference/openqasm.md).
