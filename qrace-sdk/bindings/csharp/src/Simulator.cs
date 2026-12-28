// This code is part of alqontrol.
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

using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>
/// Simulates circuits. A call may take long and cannot be stopped: a program that has other work to do
/// meanwhile gives it to <see cref="Task.Run(Action)"/>. Other threads can use the circuit while it is
/// simulated as it was.
/// </summary>
public static class Simulator
{
    /// <summary>Runs a circuit some times and counts what its bits were at the end of each.</summary>
    public static SimulationResult Simulate(QuantumCircuit circuit, SimulationOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        using var handleOfOptions = WriteOptions(options ?? new SimulationOptions());
        // A circuit is used by one call at a time: a copy leaves this one to other threads.
        using var copy = circuit.Copy();
        using var result = AlqApi.Simulate(copy.Handle, handleOfOptions);
        return new SimulationResult(result);
    }

    /// <summary>
    /// Gives the state a circuit that neither measures nor resets leaves, with exact gates: 28 qubits at
    /// most.
    /// </summary>
    public static Statevector GetStatevector(QuantumCircuit circuit)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        using var copy = circuit.Copy();
        return new Statevector(AlqApi.GetStatevector(copy.Handle));
    }

    /// <summary>
    /// Works out what an observable is expected to measure of the state a circuit leaves: its mean over many
    /// shots, exactly.
    /// </summary>
    /// <remarks>
    /// The circuit neither measures nor resets, and uses 28 qubits at most, or 10,000 if its gates are Clifford
    /// gates alone, as <c>H</c>, <c>S</c> and <c>Cx</c> are.
    /// </remarks>
    public static double GetExpectationValue(QuantumCircuit circuit, SparsePauliOp observable)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        ArgumentNullException.ThrowIfNull(observable);
        using var copy = circuit.Copy();
        using var copyOfObservable = AlqApi.SparsePauliOpCopy(observable.Handle);
        return AlqApi.GetExpectationValue(copy.Handle, copyOfObservable);
    }

    /// <summary>
    /// Works out what an observable is expected to measure on noisy qubits: the mean of what the state of each
    /// shot of the options is expected to, which is as close as the shots are many.
    /// </summary>
    /// <remarks>
    /// The circuit may measure and reset as it goes, and what it leaves is then the state after that.
    /// </remarks>
    public static double EstimateExpectationValue(
        QuantumCircuit circuit,
        SparsePauliOp observable,
        SimulationOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        ArgumentNullException.ThrowIfNull(observable);
        using var handleOfOptions = WriteOptions(options ?? new SimulationOptions());
        using var copy = circuit.Copy();
        using var copyOfObservable = AlqApi.SparsePauliOpCopy(observable.Handle);
        return AlqApi.EstimateExpectationValue(copy.Handle, copyOfObservable, handleOfOptions);
    }

    /// <summary>
    /// Works out how fast the value of an observable that a circuit is expected to measure grows with each of
    /// its parameters, where they have these values: a number a parameter, in the order of
    /// <see cref="QuantumCircuit.Parameters"/>.
    /// </summary>
    /// <remarks>
    /// The circuit neither measures nor resets, and is run once forward and once back however many parameters
    /// it has.
    /// </remarks>
    public static double[] GetGradient(
        QuantumCircuit circuit,
        IReadOnlyDictionary<string, double> values,
        SparsePauliOp observable)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        var (names, numbers) = Arguments.CheckNamedNumbers(values, nameof(values));
        ArgumentNullException.ThrowIfNull(observable);
        using var copy = circuit.Copy();
        using var copyOfObservable = AlqApi.SparsePauliOpCopy(observable.Handle);
        using var gradient = AlqApi.GetGradient(copy.Handle, names, numbers, copyOfObservable);
        return AlqApi.GradientGetValues(gradient);
    }

    /// <summary>Copies options into the library, for the caller to dispose of.</summary>
    private static AlqSimulationOptions WriteOptions(SimulationOptions options)
    {
        var handle = AlqApi.SimulationOptionsNew();
        if (options.Shots is long shots)
        {
            ArgumentOutOfRangeException.ThrowIfNegative(shots, nameof(options.Shots));
            AlqApi.SimulationOptionsSetShots(handle, (ulong)shots);
        }
        if (options.Seed is ulong seed)
        {
            AlqApi.SimulationOptionsSetSeed(handle, seed);
        }
        if (options.MaxQubits is int maxQubits)
        {
            AlqApi.SimulationOptionsSetMaxQubits(handle, Arguments.CheckCount(maxQubits, nameof(options.MaxQubits)));
        }
        if (options.Noise is NoiseModel noise)
        {
            using var handleOfNoise = WriteNoise(noise);
            AlqApi.SimulationOptionsSetNoise(handle, handleOfNoise);
        }
        return handle;
    }

    /// <summary>Copies a noise model into the library, for the caller to dispose of.</summary>
    private static AlqNoiseModel WriteNoise(NoiseModel noise)
    {
        var handle = AlqApi.NoiseModelNew();
        AlqApi.NoiseModelSetBitFlip(handle, noise.BitFlip);
        AlqApi.NoiseModelSetPhaseFlip(handle, noise.PhaseFlip);
        AlqApi.NoiseModelSetDepolarizing(handle, noise.Depolarizing);
        AlqApi.NoiseModelSetDepolarizingTwoQubit(handle, noise.DepolarizingTwoQubit);
        AlqApi.NoiseModelSetDepolarizingPair(handle, noise.DepolarizingPair);
        AlqApi.NoiseModelSetReadout0As1(handle, noise.Readout0As1);
        AlqApi.NoiseModelSetReadout1As0(handle, noise.Readout1As0);
        if (noise.Relaxation is Relaxation relaxation)
        {
            AlqApi.NoiseModelSetRelaxation(handle, relaxation.T1, relaxation.T2, relaxation.GateSeconds);
        }
        foreach (var local in noise.Local)
        {
            var qubits = Arguments.CheckCounts(local.Qubits, nameof(local.Qubits), "A qubit with noise");
            using var handleOfLocal = WriteNoise(local.Noise);
            AlqApi.NoiseModelAddLocal(handle, local.Gate, qubits, handleOfLocal);
        }
        return handle;
    }
}
