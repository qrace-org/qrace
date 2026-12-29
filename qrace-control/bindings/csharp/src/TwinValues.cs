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

namespace Qrace.Control;

/// <summary>Which way a transmon's phase turns when the frame of its drive is shifted.</summary>
public enum PhaseDirection
{
    /// <summary>Behind, as the <c>Rz</c> of qblox-scheduler needs.</summary>
    Behind = 0,

    /// <summary>Ahead, as Qblox documents.</summary>
    Ahead = 1,
}

/// <summary>A transmon of a chip. Frequencies are in hertz and times in seconds.</summary>
public sealed record Transmon(double Frequency, double Anharmonicity, double RabiFrequency, double T1, double T2)
{
    /// <summary>Which way its phase turns.</summary>
    public PhaseDirection PhaseDirection { get; init; }

    /// <summary>The population of the excited state it is left with after it relaxes.</summary>
    public double ResidualPopulation { get; init; }

    /// <summary>How far its frequency drifts, in hertz.</summary>
    public double FrequencyDrift { get; init; }
}

/// <summary>A resonator that reads a transmon. Frequencies are in hertz.</summary>
public sealed record Resonator(
    double Frequency,
    double DispersiveShift,
    double BareFrequency,
    double CriticalAmplitude,
    double InternalQuality,
    double CouplingQuality);

/// <summary>A coupler between two transmons, whose frequency its flux sets.</summary>
public sealed record Coupler(
    IReadOnlyList<string> Transmons,
    double MaxFrequency,
    double Anharmonicity,
    IReadOnlyList<double> Couplings,
    double FluxPerAmplitude)
{
    /// <summary>How unequal its junctions are.</summary>
    public double Asymmetry { get; init; }

    /// <summary>The coupling of the two transmons without the coupler, in hertz.</summary>
    public double DirectCoupling { get; init; }

    /// <summary>Its relaxation time, in seconds.</summary>
    public double? T1 { get; init; }

    /// <summary>Its coherence time, in seconds.</summary>
    public double? T2 { get; init; }

    /// <summary>The flux it is at with no bias, in flux quanta.</summary>
    public double FluxOffset { get; init; }

    /// <summary>The flux an ampere of bias gives, in flux quanta.</summary>
    public double FluxPerCurrent { get; init; }
}

/// <summary>An output or an input of a module of an instrument.</summary>
/// <param name="Component">The name of the instrument.</param>
/// <param name="Slot">The slot of the module.</param>
/// <param name="Index">The number of the output or input.</param>
/// <param name="Gain">The gain of the line, in decibels.</param>
public sealed record Connector(string Component, int Slot, int Index, double Gain = 0);

/// <summary>The line that reads the resonators of transmons.</summary>
public sealed record Feedline(IReadOnlyList<string> Transmons, Connector Source, Connector Sink)
{
    /// <summary>The noise of the line.</summary>
    public double Noise { get; init; }

    /// <summary>How long the signal takes through it, in nanoseconds.</summary>
    public long Delay { get; init; }
}

/// <summary>The line that pulses the flux of a coupler.</summary>
public sealed record FluxLine(Connector Port)
{
    /// <summary>The frequency of the mixer of the line, if it has one.</summary>
    public double? MixerFrequency { get; init; }
}

/// <summary>The DAC of an SPI rack that biases the flux of a coupler.</summary>
/// <param name="Component">The name of the rack.</param>
/// <param name="Module">The address of the module.</param>
/// <param name="Dac">The number of the DAC.</param>
public sealed record BiasLine(string Component, int Module, int Dac)
{
    /// <summary>The resistance of the line, in ohms, if the DAC is a voltage.</summary>
    public double? Resistance { get; init; }
}

/// <summary>How much of the drive of one line reaches another transmon.</summary>
public sealed record Crosstalk(string Line, string Transmon, double Gain, double Phase = 0);

/// <summary>The lines of a wiring: the drives by transmon, the flux and bias lines by coupler.</summary>
public sealed record WiringLines
{
    /// <summary>What drives each transmon.</summary>
    public IReadOnlyDictionary<string, Connector> Drives { get; init; } = new Dictionary<string, Connector>();

    /// <summary>What reads them.</summary>
    public IReadOnlyList<Feedline> Feedlines { get; init; } = [];

    /// <summary>What pulses each coupler.</summary>
    public IReadOnlyDictionary<string, FluxLine> Fluxes { get; init; } = new Dictionary<string, FluxLine>();

    /// <summary>What biases each coupler.</summary>
    public IReadOnlyDictionary<string, BiasLine> Biases { get; init; } = new Dictionary<string, BiasLine>();

    /// <summary>The crosstalk between drives.</summary>
    public IReadOnlyList<Crosstalk> Crosstalk { get; init; } = [];

    /// <summary>The clusters that start together.</summary>
    public IReadOnlyList<string> Synq { get; init; } = [];
}
