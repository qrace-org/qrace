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

// Tunes a qubit of a chip on qrace-control's twin, and prints what each node found. It is run in the folder of a test
// chip, crates/tuner/tests/chips/two_transmons.

using Qrace.Tuner;

using var chip = Qrace.Control.Chip.FromFile("chip.toml");
using var wiring = Qrace.Control.Wiring.FromFile("wiring.toml");
using var twin = Qrace.Control.Twin.Start(chip, wiring, new Qrace.Control.TwinOptions { Cluster = "cluster0" });

using var deviceConfig = DeviceConfig.FromFile("device_config.toml");
using var nodeConfig = NodeConfig.FromFile("node_config.toml");
using var hardwareConfig = HardwareConfig.FromFile("hardware.json");
using var session = Session.Open(new SessionOptions
{
    Qubits = ["q06"],
    DeviceConfig = deviceConfig,
    NodeConfig = nodeConfig,
    HardwareConfig = hardwareConfig,
    Clusters = new Dictionary<string, string> { ["cluster0"] = twin.ClusterAddress },
});

session.Tune("rabi_oscillations", progress =>
{
    if (progress.Run is not null)
    {
        PrintRun(progress.Run);
    }
});
Console.WriteLine(session.GetDeviceFile());

// Prints what a node found of each qubit, or why it is not calibrated.
static void PrintRun(NodeRun run)
{
    foreach (var (name, fit) in run.Fits.Values.SelectMany(fits => fits))
    {
        Console.WriteLine($"{run.Node}: {name} = {fit.Value}");
    }
    foreach (var (qubit, error) in run.Failures)
    {
        Console.WriteLine($"{run.Node} failed for {qubit}: {error.Message}");
    }
}
