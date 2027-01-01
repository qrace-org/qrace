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

using System.Text.Json;
using System.Text.Json.Serialization;

namespace Qrace.Tests.Utils;

/// <summary>Reads the files of <c>bindings/cases</c>.</summary>
internal static class CasesFiles
{
    /// <summary>A name the tests do not know is an error, so that nothing of a case is left out.</summary>
    private static readonly JsonSerializerOptions Options = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
        UnmappedMemberHandling = JsonUnmappedMemberHandling.Disallow,
    };

    internal static T Read<T>(string name)
    {
        return JsonSerializer.Deserialize<T>(File.ReadAllText(GetPath(name)), Options)!;
    }

    internal static string GetPath(string name)
    {
        return Repository.GetPath($"bindings/cases/{name}");
    }
}

/// <summary>
/// A circuit, or counts, and what is asked of them: see <c>crates/interface/c/tests/cases/case.rs</c>. A
/// pair, as a key and its count, is an array of the two.
/// </summary>
internal sealed record Case
{
    public required string Name { get; init; }

    public Size Circuit { get; init; } = new();

    public string? Qasm { get; init; }

    public string? QasmFile { get; init; }

    public Algorithm? Algorithm { get; init; }

    public Search? Search { get; init; }

    public bool IsFormatted { get; init; }

    public bool IsConverted { get; init; }

    public Call[] Calls { get; init; } = [];

    public Call[] CallsOnCopy { get; init; } = [];

    public Combination[] Combinations { get; init; } = [];

    public Dictionary<string, double> Values { get; init; } = [];

    public Drawing[] Drawings { get; init; } = [];

    public Run? Run { get; init; }

    public Fit? Fit { get; init; }

    public Dictionary<string, double[]>? Measured { get; init; }

    public JsonElement[][]? Counts { get; init; }

    public Drawing Histogram { get; init; } = new();

    public bool HasState { get; init; }

    public bool HasExpectationValue { get; init; }

    public bool HasGradient { get; init; }

    public JsonElement[][]? Observable { get; init; }
}

internal sealed record Size
{
    public int Qubits { get; init; }

    public int Clbits { get; init; }
}

/// <summary>A ready-made circuit, and its arguments. A circuit among them is a program.</summary>
internal sealed record Algorithm
{
    public required string Name { get; init; }

    public int NumQubits { get; init; }

    public string Unitary { get; init; } = "";

    public string[] MarkedStates { get; init; } = [];

    public string Oracle { get; init; } = "";

    public string? StatePreparation { get; init; }

    public string? Entanglement { get; init; }

    public int? Reps { get; init; }

    public JsonElement[][] CostOperator { get; init; } = [];

    public double[][] Amplitudes { get; init; } = [];
}

internal sealed record Search
{
    public long NumSolutions { get; init; }

    public int NumQubits { get; init; }
}

/// <summary>A method of the circuit, by Qiskit's name, and its arguments.</summary>
internal sealed record Call
{
    public required string Method { get; init; }

    public double[] Params { get; init; } = [];

    public int[] Qubits { get; init; } = [];

    public int[] Clbits { get; init; } = [];

    public string Unit { get; init; } = "";

    public int Size { get; init; }

    public string Name { get; init; } = "";
}

/// <summary>
/// A circuit made of the circuit by a method. What <c>compose</c> adds is the program <c>qasm</c>.
/// </summary>
internal sealed record Combination
{
    public required string Method { get; init; }

    public string Qasm { get; init; } = "";

    public int[] Qubits { get; init; } = [];

    public int[] Clbits { get; init; } = [];

    public int NumCtrlQubits { get; init; }

    public int Exponent { get; init; }
}

/// <summary>A drawing, with options of its own.</summary>
internal sealed record Drawing
{
    public string Output { get; init; } = "";

    public int? Fold { get; init; }

    public double? Width { get; init; }

    public double? Scale { get; init; }

    public string? Theme { get; init; }

    public bool? ShouldShowProbabilities { get; init; }
}

internal sealed record Run
{
    public long Shots { get; init; }

    public ulong Seed { get; init; }

    public int? MaxQubits { get; init; }

    public Noise Noise { get; init; } = new();
}

internal sealed record Noise
{
    public double BitFlip { get; init; }

    public double PhaseFlip { get; init; }

    public double Depolarizing { get; init; }

    public double DepolarizingTwoQubit { get; init; }

    [JsonPropertyName("readout_0_as_1")]
    public double Readout0As1 { get; init; }

    [JsonPropertyName("readout_1_as_0")]
    public double Readout1As0 { get; init; }

    public Times? Relaxation { get; init; }
}

internal sealed record Times
{
    public double T1 { get; init; }

    public double T2 { get; init; }

    public double GateSeconds { get; init; }
}

/// <summary>
/// A device, of its parts or from the file <c>device_config</c>, and how the circuit is fitted to it.
/// </summary>
internal sealed record Fit
{
    public int NumQubits { get; init; }

    public int[][] CouplingMap { get; init; } = [];

    public string[] BasisGates { get; init; } = [];

    public string? DeviceConfig { get; init; }

    public int? OptimizationLevel { get; init; }

    public int[]? InitialLayout { get; init; }

    public bool? ShouldResetQubits { get; init; }
}
