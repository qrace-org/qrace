// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

using RfqontrolTwin.Generated;

namespace Rfqontrol;

/// <summary>The transmons, resonators and couplers of a chip, for a <see cref="Twin"/>.</summary>
public sealed class Chip : IDisposable
{
    private Chip(RfqTwinChip handle)
    {
        Handle = handle;
    }

    internal RfqTwinChip Handle { get; }

    /// <summary>A chip of transmons and resonators, each by the name of its qubit, and of couplers.</summary>
    public static Chip Create(
        IReadOnlyDictionary<string, Transmon> transmons,
        IReadOnlyDictionary<string, Resonator> resonators,
        IReadOnlyDictionary<string, Coupler>? couplers = null,
        bool? staticZz = null,
        ulong? noiseSeed = null,
        int? fluxPhaseBins = null)
    {
        ArgumentNullException.ThrowIfNull(transmons);
        ArgumentNullException.ThrowIfNull(resonators);
        var values = new RfqTwinChipValues
        {
            Transmons = [.. transmons.Select(Write)],
            Resonators = [.. resonators.Select(Write)],
            Couplers = [.. (couplers ?? new Dictionary<string, Coupler>()).Select(Write)],
            StaticZz = staticZz,
            NoiseSeed = noiseSeed,
            FluxPhaseBins = fluxPhaseBins is int bins ? Arguments.CheckCount(bins, nameof(fluxPhaseBins)) : null,
        };
        return new Chip(RfqTwinApi.ChipNew(values));
    }

    /// <summary>
    /// Reads a file by the end of its name: <c>.toml</c>, <c>.json</c>, <c>.yaml</c> or <c>.yml</c>.
    /// </summary>
    public static Chip FromFile(string path)
    {
        var (text, format) = Document.ReadFile(path);
        // The two C ABIs number the formats alike.
        return new Chip(RfqTwinApi.ChipRead(text, (RfqFormat)format));
    }

    /// <summary>Reads the text of a TOML file.</summary>
    public static Chip FromToml(string text)
    {
        return new Chip(RfqTwinApi.ChipRead(Arguments.CheckText(text, nameof(text)), RfqFormat.Toml));
    }

    /// <summary>Gives what was read as the text of JSON.</summary>
    public string ToJson()
    {
        return RfqTwinApi.ChipToJson(Handle)!;
    }

    /// <summary>Gives the memory of the chip back now.</summary>
    public void Dispose()
    {
        Handle.Dispose();
    }

    private static RfqTwinTransmon Write(KeyValuePair<string, Transmon> named)
    {
        var (name, transmon) = named;
        return new RfqTwinTransmon
        {
            Name = Arguments.CheckText(name, nameof(named)),
            Frequency = transmon.Frequency,
            Anharmonicity = transmon.Anharmonicity,
            RabiFrequency = transmon.RabiFrequency,
            T1 = transmon.T1,
            T2 = transmon.T2,
            PhaseDirection = (RfqTwinPhaseDirection)transmon.PhaseDirection,
            ResidualPopulation = transmon.ResidualPopulation,
            FrequencyDrift = transmon.FrequencyDrift,
        };
    }

    private static RfqTwinResonator Write(KeyValuePair<string, Resonator> named)
    {
        var (name, resonator) = named;
        return new RfqTwinResonator
        {
            Name = Arguments.CheckText(name, nameof(named)),
            Frequency = resonator.Frequency,
            DispersiveShift = resonator.DispersiveShift,
            BareFrequency = resonator.BareFrequency,
            CriticalAmplitude = resonator.CriticalAmplitude,
            InternalQuality = resonator.InternalQuality,
            CouplingQuality = resonator.CouplingQuality,
        };
    }

    private static RfqTwinCoupler Write(KeyValuePair<string, Coupler> named)
    {
        var (name, coupler) = named;
        return new RfqTwinCoupler
        {
            Name = Arguments.CheckText(name, nameof(named)),
            Transmons = [.. coupler.Transmons.Select(qubit => Arguments.CheckText(qubit, nameof(named)))],
            MaxFrequency = coupler.MaxFrequency,
            Asymmetry = coupler.Asymmetry,
            Anharmonicity = coupler.Anharmonicity,
            Couplings = [.. coupler.Couplings],
            DirectCoupling = coupler.DirectCoupling,
            T1 = coupler.T1,
            T2 = coupler.T2,
            FluxOffset = coupler.FluxOffset,
            FluxPerCurrent = coupler.FluxPerCurrent,
            FluxPerAmplitude = coupler.FluxPerAmplitude,
        };
    }
}
