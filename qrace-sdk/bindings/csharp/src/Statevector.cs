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

using System.Collections.Immutable;
using System.Numerics;
using Qrace.Generated;

namespace Qrace;

/// <summary>
/// The state of some qubits, which <see cref="Simulator.GetStatevector"/> gives. Its memory is given back
/// when it is disposed of, or some time after nothing uses it any more.
/// </summary>
public sealed class Statevector : IDisposable
{
    /// <summary>The most qubits a state may have to be given as an object for each value: about a million.</summary>
    private const int MaxListedQubits = 20;

    private const long BytesOfAmplitude = 16;

    private readonly QraceStatevector handle;

    /// <summary>What the garbage collector was told that the state takes, and 0 once it is given back.</summary>
    private long memoryPressure;

    internal Statevector(QraceStatevector handle)
    {
        this.handle = handle;
        NumQubits = (int)QraceApi.StatevectorNumQubits(handle);
        // The garbage collector does not see the memory of the library, and would be in no hurry.
        memoryPressure = BytesOfAmplitude << NumQubits;
        GC.AddMemoryPressure(memoryPressure);
    }

    /// <summary>Tells the garbage collector that the memory of a state nobody disposed of is given back.</summary>
    ~Statevector()
    {
        RemoveMemoryPressure();
    }

    /// <summary>How many qubits the state is of.</summary>
    public int NumQubits { get; }

    internal QraceStatevector Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>
    /// Gives the amplitude of each value of the qubits, at the index the value is as a number: bit q of the
    /// index is qubit q. For a state of 20 qubits at most.
    /// </summary>
    public Complex[] Amplitudes()
    {
        CheckIsListed(nameof(Amplitudes));
        return Array.ConvertAll(QraceApi.StatevectorGetAmplitudes(Handle), ToComplex);
    }

    /// <summary>
    /// Gives one amplitude: the one at <paramref name="index"/> of <see cref="Amplitudes"/>, for a state of
    /// any size.
    /// </summary>
    public Complex Amplitude(int index)
    {
        return ToComplex(QraceApi.StatevectorGetAmplitude(Handle, Arguments.CheckCount(index, nameof(index))));
    }

    /// <summary>
    /// Gives how likely each value of the qubits is to be measured, at the index its amplitude has.
    /// </summary>
    public double[] Probabilities()
    {
        return QraceApi.StatevectorGetProbabilities(Handle);
    }

    /// <summary>
    /// Gives how likely each value of the qubits is to be measured, by the value as a key of counts writes
    /// it: qubit 0 last. A value that is never measured is left out. For a state of 20 qubits at most.
    /// </summary>
    public IReadOnlyDictionary<string, double> ProbabilitiesDict()
    {
        CheckIsListed(nameof(ProbabilitiesDict));
        var likely = ImmutableSortedDictionary.CreateBuilder<string, double>(StringComparer.Ordinal);
        var probabilities = Probabilities();
        for (var index = 0; index < probabilities.Length; index++)
        {
            if (probabilities[index] > 0)
            {
                var key = Convert.ToString(index, toBase: 2).PadLeft(NumQubits, '0');
                likely.Add(key, probabilities[index]);
            }
        }
        return likely.ToImmutable();
    }

    /// <summary>
    /// Gives what the state is expected to measure of an observable: its mean over many shots.
    /// </summary>
    public double ExpectationValue(SparsePauliOp observable)
    {
        ArgumentNullException.ThrowIfNull(observable);
        return QraceApi.StatevectorExpectationValue(Handle, observable.Handle);
    }

    /// <summary>
    /// Makes a state with a letter a qubit, qubit 0 last: <c>0</c>, <c>1</c>, <c>+</c> for <c>H</c> of a 0,
    /// <c>-</c> for <c>H</c> of a 1, and <c>r</c> and <c>l</c> for those with an <c>S</c> after the <c>H</c>.
    /// </summary>
    public static Statevector FromLabel(string label)
    {
        return new Statevector(QraceApi.StatevectorFromLabel(Arguments.CheckText(label, nameof(label))));
    }

    /// <summary>
    /// Gives the state that a circuit leaves of this one, which stays as it is. The circuit is on as many qubits,
    /// and neither measures nor resets one.
    /// </summary>
    public Statevector Evolve(QuantumCircuit circuit)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        using var copy = circuit.Copy();
        return new Statevector(QraceApi.StatevectorEvolve(Handle, copy.Handle));
    }

    /// <summary>
    /// Measures every qubit of <paramref name="shots"/> copies of the state, and counts what they were. The same
    /// <paramref name="seed"/> gives the same counts.
    /// </summary>
    public IReadOnlyDictionary<string, long> SampleCounts(long shots, ulong? seed = null)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(shots);
        using var counts = QraceApi.StatevectorSampleCounts(Handle, (ulong)shots, seed);
        return Counts.Read(counts);
    }

    /// <summary>
    /// Measures some qubits, or every one if none is named. Gives what they were and the state after that, and
    /// leaves this one as it is.
    /// </summary>
    /// <remarks>
    /// The value is written as a key of counts is: the first of <paramref name="qubits"/> last.
    /// </remarks>
    public (string Value, Statevector State) Measure(IEnumerable<int>? qubits = null, ulong? seed = null)
    {
        var places = Arguments.CheckCounts(qubits ?? [], nameof(qubits), "A qubit to measure");
        using var measured = QraceApi.StatevectorMeasure(Handle, places, seed);
        var value = QraceApi.MeasuredStateGetValue(measured)!;
        return (value, new Statevector(QraceApi.MeasuredStateGetStatevector(measured)));
    }

    /// <summary>Gives the memory of the state back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
        RemoveMemoryPressure();
        GC.SuppressFinalize(this);
    }

    private static Complex ToComplex(QraceComplex amplitude)
    {
        return new Complex(amplitude.Re, amplitude.Im);
    }

    /// <summary>Does nothing after the first time, whichever threads call it.</summary>
    private void RemoveMemoryPressure()
    {
        var byteCount = Interlocked.Exchange(ref memoryPressure, 0);
        if (byteCount > 0)
        {
            GC.RemoveMemoryPressure(byteCount);
        }
    }

    /// <summary>Refuses a state whose values, each as an object, would fill the memory.</summary>
    private void CheckIsListed(string method)
    {
        if (NumQubits > MaxListedQubits)
        {
            var message = $"unsupported: {method}() is for {MaxListedQubits} qubits at most, and the state has "
                + $"{NumQubits}: use Probabilities(), or Amplitude(index) for one";
            throw new QraceException(message, ErrorKind.Unsupported);
        }
    }
}
