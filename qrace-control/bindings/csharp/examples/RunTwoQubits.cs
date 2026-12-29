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

// Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster and counts what
// each bit measured.
//
//   RunTwoQubits ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...
//
// The arguments are the address of the cluster, the serial port of the rack, the address of its S4g module, the
// three files, such as the two_qubits ones of crates/interface/rust/examples/data, and a current in amperes for
// each DAC of the module from 0 up: the bias of the flux line of each qubit.

using System.Globalization;
using Qrace.Control;

const int Shots = 1024;
// A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
var ramp = new Ramp(10e-3, 0.1e-3);

if (args.Length is < 7 or > 10)
{
    Console.Error.WriteLine("usage: RunTwoQubits ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...");
    return 1;
}
var currents = args[6..].Select(text => double.Parse(text, CultureInfo.InvariantCulture)).ToArray();

// Compile first: a program that cannot run changes no bias.
using var device = DeviceConfig.FromFile(args[4]);
using var hardware = HardwareConfig.FromFile(args[5]);
var options = new CompileOptions { Repetitions = Shots };
using var compiled = Compiler.Compile(File.ReadAllText(args[3]), device, hardware, options);
if (compiled.Clusters.Count != 1)
{
    Console.Error.WriteLine("this example runs a program that uses exactly one cluster");
    return 1;
}
var (name, instructions) = compiled.Clusters.Single();

// Reach the cluster next: one that is not there changes no bias either.
using var cluster = Cluster.Connect(args[0]);
SetBiases(args[1], int.Parse(args[2]), currents);
Console.WriteLine($"{Shots} shots on {name}");
foreach (var (label, result) in cluster.Run(instructions))
{
    PrintBitCounts(label, result);
}
return 0;

// Ramps each DAC of an S4g to its current. If one cannot be set, those before it are ramped back to what they were.
void SetBiases(string port, int module, double[] values)
{
    using var rack = SpiRack.Connect(port);
    rack.AddSpiModule(module, SpiModuleType.S4g);
    var previous = new List<double>();
    try
    {
        for (var dac = 0; dac < values.Length; dac++)
        {
            rack.SetRamp(module, dac, ramp);
            previous.Add(rack.GetCurrent(module, dac));
            rack.SetCurrent(module, dac, values[dac]);
        }
    }
    catch (ControlException)
    {
        for (var dac = 0; dac < previous.Count; dac++)
        {
            rack.SetCurrent(module, dac, previous[dac]);
        }
        throw;
    }
    for (var dac = 0; dac < values.Length; dac++)
    {
        Console.WriteLine($"flux bias {dac}: {rack.GetCurrent(module, dac)} A");
    }
}

static void PrintBitCounts(string label, AcquisitionResult result)
{
    if (result is not ThresholdedResult bits)
    {
        Console.WriteLine($"{label}: not a bit");
        return;
    }
    var zeros = bits.Values.Count(value => value == 0);
    var ones = bits.Values.Count(value => value == 1);
    var missing = bits.Values.Count - zeros - ones;
    Console.WriteLine($"{label}: {zeros} zeros, {ones} ones, {missing} not measured");
}
