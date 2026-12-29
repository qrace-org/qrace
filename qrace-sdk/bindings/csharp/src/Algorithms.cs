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

using System.Numerics;
using Qrace.Generated;

namespace Qrace;

/// <summary>Ready-made circuits: the parts that quantum algorithms are put together from.</summary>
public static class Algorithms
{
    /// <summary>How many layers an ansatz for VQE has unless told otherwise, as in Qiskit.</summary>
    private const int DefaultReps = 3;

    /// <summary>Makes the quantum Fourier transform. Its <c>Inverse()</c> undoes it.</summary>
    public static QuantumCircuit Qft(int numQubits)
    {
        return new QuantumCircuit(QraceApi.Qft(Arguments.CheckCount(numQubits, nameof(numQubits))));
    }

    /// <summary>
    /// Makes the circuit that finds how far <paramref name="unitary"/> turns the phase of a state. The first
    /// <paramref name="numEvaluationQubits"/> qubits are measured afterwards: the number they make, of 2 to the
    /// power of how many they are, is the part of a whole turn. The qubits of the unitary follow them.
    /// </summary>
    public static QuantumCircuit PhaseEstimation(int numEvaluationQubits, QuantumCircuit unitary)
    {
        var count = Arguments.CheckCount(numEvaluationQubits, nameof(numEvaluationQubits));
        ArgumentNullException.ThrowIfNull(unitary);
        return new QuantumCircuit(QraceApi.PhaseEstimation(count, unitary.Handle));
    }

    /// <summary>
    /// Makes what marks the values a search looks for, each written as a key of counts is, qubit 0 last:
    /// <c>GroverOracle(["011"])</c>.
    /// </summary>
    public static QuantumCircuit GroverOracle(IEnumerable<string> markedStates)
    {
        ArgumentNullException.ThrowIfNull(markedStates);
        var states = new List<string>();
        foreach (var state in markedStates)
        {
            states.Add(Arguments.CheckText(state, nameof(markedStates)));
        }
        return new QuantumCircuit(QraceApi.GroverOracle([.. states]));
    }

    /// <summary>
    /// Makes one step of Grover's search. The search starts from what <paramref name="statePreparation"/>
    /// makes of qubits at 0, or from every value alike if there is none.
    /// </summary>
    public static QuantumCircuit GroverOperator(QuantumCircuit oracle, QuantumCircuit? statePreparation = null)
    {
        ArgumentNullException.ThrowIfNull(oracle);
        return new QuantumCircuit(QraceApi.GroverOperator(oracle.Handle, statePreparation?.Handle));
    }

    /// <summary>
    /// Works out how many steps of a search make a marked value most likely, where
    /// <paramref name="numSolutions"/> of the values of <paramref name="numQubits"/> qubits are marked and the
    /// search starts from every value alike.
    /// </summary>
    public static int OptimalNumIterations(long numSolutions, int numQubits)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(numSolutions);
        var count = Arguments.CheckCount(numQubits, nameof(numQubits));
        return (int)QraceApi.OptimalNumIterations((ulong)numSolutions, count);
    }

    /// <summary>
    /// Makes an ansatz for VQE, of real amplitudes: <c>Ry</c> on each qubit, <paramref name="reps"/> times
    /// followed by a layer of <c>Cx</c> and <c>Ry</c> again. Its parameters are <c>theta_0</c> and on.
    /// </summary>
    public static QuantumCircuit RealAmplitudes(
        int numQubits,
        Entanglement entanglement = Entanglement.ReverseLinear,
        int reps = DefaultReps)
    {
        var count = Arguments.CheckCount(numQubits, nameof(numQubits));
        var layers = Arguments.CheckCount(reps, nameof(reps));
        return new QuantumCircuit(QraceApi.RealAmplitudes(count, entanglement.ToNative(), layers));
    }

    /// <summary>
    /// Makes an ansatz as <see cref="RealAmplitudes"/> does, with an <c>Rz</c> on each qubit after each layer
    /// of <c>Ry</c>.
    /// </summary>
    public static QuantumCircuit EfficientSu2(
        int numQubits,
        Entanglement entanglement = Entanglement.ReverseLinear,
        int reps = DefaultReps)
    {
        var count = Arguments.CheckCount(numQubits, nameof(numQubits));
        var layers = Arguments.CheckCount(reps, nameof(reps));
        return new QuantumCircuit(QraceApi.EfficientSu2(count, entanglement.ToNative(), layers));
    }

    /// <summary>
    /// Makes the ansatz of QAOA for a cost to make the least. Its parameters are <c>beta_0</c> and on, and then
    /// <c>gamma_0</c> and on, <paramref name="reps"/> of each.
    /// </summary>
    public static QuantumCircuit QaoaAnsatz(SparsePauliOp costOperator, int reps = 1)
    {
        ArgumentNullException.ThrowIfNull(costOperator);
        var layers = Arguments.CheckCount(reps, nameof(reps));
        return new QuantumCircuit(QraceApi.QaoaAnsatz(costOperator.Handle, layers));
    }

    /// <summary>
    /// Makes the sum of two numbers: <c>b</c> becomes <c>a + b</c>. The registers are <c>a</c> and <c>b</c>, of
    /// <paramref name="numStateQubits"/> each, <c>carry</c> and <c>helper</c>, of one each.
    /// </summary>
    public static QuantumCircuit Adder(int numStateQubits)
    {
        return new QuantumCircuit(QraceApi.Adder(Arguments.CheckCount(numStateQubits, nameof(numStateQubits))));
    }

    /// <summary>
    /// Makes the product of two numbers: <c>product</c> becomes <c>a * b</c>. The registers are <c>a</c> and
    /// <c>b</c>, of <paramref name="numStateQubits"/> each, <c>product</c>, twice as long, and <c>helper</c>, of
    /// one.
    /// </summary>
    public static QuantumCircuit Multiplier(int numStateQubits)
    {
        return new QuantumCircuit(QraceApi.Multiplier(Arguments.CheckCount(numStateQubits, nameof(numStateQubits))));
    }

    /// <summary>
    /// Makes a given state of qubits at 0: <c>PrepareState([0.6, new Complex(0, 0.8)])</c>. It has an amplitude
    /// for each value of the qubits, as <see cref="Statevector.Amplitudes"/> gives them.
    /// </summary>
    public static QuantumCircuit PrepareState(IEnumerable<Complex> amplitudes)
    {
        ArgumentNullException.ThrowIfNull(amplitudes);
        var state = new List<QraceComplex>();
        foreach (var amplitude in amplitudes)
        {
            state.Add(new QraceComplex { Re = amplitude.Real, Im = amplitude.Imaginary });
        }
        return new QuantumCircuit(QraceApi.PrepareState([.. state]));
    }
}
