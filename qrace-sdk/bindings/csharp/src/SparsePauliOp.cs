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

/// <summary>A sum of Pauli strings, each times a number: what is asked of a state or of counts.</summary>
public sealed class SparsePauliOp : IDisposable
{
    private readonly QraceSparsePauliOp handle;

    private SparsePauliOp(QraceSparsePauliOp handle)
    {
        this.handle = handle;
    }

    /// <summary>
    /// Makes the sum of Pauli strings, each with the number it is multiplied by:
    /// <c>SparsePauliOp.FromList([("ZZ", 1), ("XX", 0.5)])</c>. A string has a letter a qubit, <c>I</c>,
    /// <c>X</c>, <c>Y</c> or <c>Z</c>, and qubit 0 is the last.
    /// </summary>
    public static SparsePauliOp FromList(IEnumerable<(string Label, double Coefficient)> list)
    {
        ArgumentNullException.ThrowIfNull(list);
        var labels = new List<string>();
        var coefficients = new List<double>();
        foreach (var (label, coefficient) in list)
        {
            labels.Add(Arguments.CheckText(label, nameof(list)));
            coefficients.Add(coefficient);
        }
        return new SparsePauliOp(QraceApi.SparsePauliOpFromList([.. labels], [.. coefficients]));
    }

    /// <summary>How many qubits the observable is on.</summary>
    public int NumQubits => (int)QraceApi.SparsePauliOpNumQubits(Handle);

    internal QraceSparsePauliOp Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>Lists the Pauli strings with their numbers, as <see cref="FromList"/> takes them.</summary>
    public IReadOnlyList<(string Label, double Coefficient)> ToList()
    {
        var list = new List<(string, double)>();
        var termCount = QraceApi.SparsePauliOpGetTermCount(Handle);
        for (nuint index = 0; index < termCount; index++)
        {
            var term = QraceApi.SparsePauliOpGetTerm(Handle, index);
            list.Add((term.Label!, term.Coefficient));
        }
        return list;
    }

    /// <summary>Gives the memory of the observable back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }
}
