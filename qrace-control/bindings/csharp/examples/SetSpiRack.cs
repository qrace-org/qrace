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

// Sets one DAC of a module of an SPI rack, and says what it was and is.
//
//   SetSpiRack PORT ADDRESS S4g|D5a DAC VALUE
//
// The value is a current in amperes for an S4g, and a voltage in volts for a D5a.

using System.Globalization;
using Qrace.Control;

if (args.Length != 5 || args[2] is not ("S4g" or "D5a"))
{
    Console.Error.WriteLine("usage: SetSpiRack PORT ADDRESS S4g|D5a DAC VALUE");
    return 1;
}
var address = int.Parse(args[1]);
var isCurrent = args[2] == "S4g";
var dac = int.Parse(args[3]);
var value = double.Parse(args[4], CultureInfo.InvariantCulture);
var unit = isCurrent ? "A" : "V";

using var rack = SpiRack.Connect(args[0]);
Console.WriteLine($"firmware {rack.GetFirmwareVersion()}, {rack.GetTemperature()} C");
rack.AddSpiModule(address, isCurrent ? SpiModuleType.S4g : SpiModuleType.D5a);
Console.WriteLine($"in steps of {rack.GetStepsize(address, dac)} {unit}");
var before = Read();
if (isCurrent)
{
    rack.SetCurrent(address, dac, value);
}
else
{
    rack.SetVoltage(address, dac, value);
}
Console.WriteLine($"dac {dac} of module {address}: {before} {unit} -> {Read()} {unit}");
return 0;

double Read()
{
    return isCurrent ? rack.GetCurrent(address, dac) : rack.GetVoltage(address, dac);
}
