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

namespace Qrace.Control;

/// <summary>A register that a program declares.</summary>
/// <param name="Name">Its name.</param>
/// <param name="Size">How many qubits or bits it has.</param>
/// <param name="IsGlobal">Whether it is declared outside every block.</param>
public sealed record RegisterSummary(string Name, long Size, bool IsGlobal);

/// <summary>A <c>defcal</c> of a program.</summary>
/// <param name="Name">The gate or measurement it calibrates.</param>
/// <param name="Qubits">The qubits it is for.</param>
/// <param name="ArgumentCount">How many arguments it takes.</param>
/// <param name="HasResult">Whether it gives a result.</param>
public sealed record CalibrationSummary(string Name, IReadOnlyList<string> Qubits, int ArgumentCount, bool HasResult);

/// <summary>An <c>extern</c> of a program.</summary>
/// <param name="Name">Its name.</param>
/// <param name="ArgumentCount">How many arguments it takes.</param>
public sealed record ExternSummary(string Name, int ArgumentCount);

/// <summary>What a program declares.</summary>
/// <param name="QubitRegisters">Its registers of qubits.</param>
/// <param name="BitRegisters">Its registers of bits.</param>
/// <param name="HighestHardwareQubit">The highest hardware qubit it names, if it names one.</param>
/// <param name="Calibrations">Its <c>defcal</c>s.</param>
/// <param name="Externs">Its <c>extern</c>s.</param>
/// <param name="Frames">The names of its frames.</param>
public sealed record ProgramSummary(
    IReadOnlyList<RegisterSummary> QubitRegisters,
    IReadOnlyList<RegisterSummary> BitRegisters,
    long? HighestHardwareQubit,
    IReadOnlyList<CalibrationSummary> Calibrations,
    IReadOnlyList<ExternSummary> Externs,
    IReadOnlyList<string> Frames)
{
    private static readonly JsonSerializerOptions Names = new()
    {
        PropertyNamingPolicy = JsonNamingPolicy.SnakeCaseLower,
    };

    internal static ProgramSummary FromJson(string json)
    {
        return JsonSerializer.Deserialize<ProgramSummary>(json, Names)!;
    }
}
