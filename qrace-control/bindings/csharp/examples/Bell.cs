// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it
// reads are in crates/twin/twin/examples/data, and are looked for where it is run.

using Qrace.Control;

using var device = DeviceConfig.FromFile("device.json");
using var hardware = HardwareConfig.FromFile("hardware.json");
var options = new CompileOptions { Repetitions = 200 };
using var compiled = Compiler.Compile(File.ReadAllText("bell.qasm"), device, hardware, options);

using var chip = Chip.FromFile("chip.toml");
using var wiring = Wiring.FromFile("wiring.toml");
using var twin = Twin.Start(chip, wiring, new TwinOptions { Seed = 7 });
using var cluster = Cluster.Connect(twin.ClusterAddress);
foreach (var instructions in compiled.Clusters.Values)
{
    foreach (var (bit, result) in cluster.Run(instructions))
    {
        if (result is ThresholdedResult bits)
        {
            var ones = bits.Values.Count(value => value == 1);
            Console.WriteLine($"{bit} was 1 in {ones} of {bits.Repetitions} runs");
        }
    }
}
