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

using Qrace.Generated;

namespace Qrace;

/// <summary>
/// Fits circuits to devices. A call may take long and cannot be stopped: a program that has other work to
/// do meanwhile gives it to <see cref="Task.Run(Action)"/>. Other threads can use the circuit and the
/// target meanwhile.
/// </summary>
public static class Transpiler
{
    private const int MaxOptimizationLevel = 3;

    /// <summary>
    /// Fits a circuit to a device: gives one that does the same with the gates of the target only, on
    /// qubits it couples.
    /// </summary>
    public static FittedCircuit Transpile(QuantumCircuit circuit, Target target, TranspileOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        ArgumentNullException.ThrowIfNull(target);
        using var handleOfOptions = WriteOptions(options ?? new TranspileOptions());
        // Each is used by one call at a time: copies leave these to other threads.
        using var copy = circuit.Copy();
        using var device = QraceApi.TargetCopy(target.Handle);
        using var fitted = QraceApi.Transpile(copy.Handle, device, handleOfOptions);
        return new FittedCircuit(
            new QuantumCircuit(QraceApi.FittedCircuitGetCircuit(fitted)),
            Array.ConvertAll(QraceApi.FittedCircuitGetInitialLayout(fitted), qubit => (int)qubit),
            Array.ConvertAll(QraceApi.FittedCircuitGetFinalLayout(fitted), qubit => (int)qubit));
    }

    /// <summary>Copies options into the library, for the caller to dispose of.</summary>
    private static QraceTranspileOptions WriteOptions(TranspileOptions options)
    {
        var handle = QraceApi.TranspileOptionsNew();
        if (options.OptimizationLevel is int level)
        {
            const string Name = nameof(options.OptimizationLevel);
            ArgumentOutOfRangeException.ThrowIfNegative(level, Name);
            ArgumentOutOfRangeException.ThrowIfGreaterThan(level, MaxOptimizationLevel, Name);
            QraceApi.TranspileOptionsSetOptimizationLevel(handle, (byte)level);
        }
        if (options.InitialLayout is IReadOnlyList<int> layout)
        {
            var qubits = Arguments.CheckCounts(layout, nameof(options.InitialLayout), "A qubit of the layout");
            QraceApi.TranspileOptionsSetInitialLayout(handle, qubits);
        }
        if (options.ShouldResetQubits is bool shouldResetQubits)
        {
            QraceApi.TranspileOptionsSetShouldResetQubits(handle, shouldResetQubits);
        }
        return handle;
    }
}
