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

// Runs a sequence file on one sequencer of a cluster and prints what it acquired.
//
//   RunSequence ADDRESS SLOT SEQUENCER SEQUENCE
//
// The sequence is such a file as crates/interface/rust/examples/data/sequence.json.

using Qrace.Control;

if (args.Length != 4)
{
    Console.Error.WriteLine("usage: RunSequence ADDRESS SLOT SEQUENCER SEQUENCE");
    return 1;
}
var slot = int.Parse(args[1]);
var sequencer = int.Parse(args[2]);
using var sequence = Sequence.FromFile(args[3]);

using var cluster = Cluster.Connect(args[0]);
var identity = cluster.GetIdentity();
Console.WriteLine($"Connected to {identity.Manufacturer} {identity.Model}");
var modules = cluster.GetModules();
foreach (var module in modules.Values)
{
    Console.WriteLine($"  slot {module.Slot}: {module.Model}");
}

cluster.UploadSequence(slot, sequencer, sequence);
cluster.ArmSequencer(slot, sequencer);
cluster.StartSequencer(slot, sequencer);
var status = cluster.WaitForSequencer(slot, sequencer);
Console.WriteLine($"Sequencer {sequencer} in slot {slot}: {status.State}");

if (modules[slot].Model == "cluster_qrm")
{
    foreach (var (name, acquisition) in cluster.GetAcquisitions(slot, sequencer))
    {
        var path0 = string.Join(" ", acquisition.Bins.Path0);
        var path1 = string.Join(" ", acquisition.Bins.Path1);
        Console.WriteLine($"{name}: path 0 {path0}, path 1 {path1}");
    }
}
return 0;
