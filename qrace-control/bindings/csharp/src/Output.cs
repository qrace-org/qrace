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

using System.Diagnostics.CodeAnalysis;
using QraceControl.Generated;

namespace Qrace.Control;

/// <summary>The type an <c>output</c> variable is declared with.</summary>
[SuppressMessage("Naming", "CA1720", Justification = "They are the types of OpenQASM.")]
public enum OutputType
{
    /// <summary>A <c>bool</c>.</summary>
    Bool = 0,

    /// <summary>An <c>int</c>.</summary>
    Int = 1,

    /// <summary>A <c>uint</c>.</summary>
    Uint = 2,

    /// <summary>A <c>float</c>.</summary>
    Float = 3,

    /// <summary>An <c>angle</c>.</summary>
    Angle = 4,

    /// <summary>A <c>bit</c>.</summary>
    Bit = 5,
}

/// <summary>An <c>output</c> variable of a program.</summary>
public sealed record Output
{
    private Output(QraceControlOutput output)
    {
        Type = (OutputType)output.OutputType;
        Width = output.Width == 0 ? null : (int)output.Width;
        Shape = [.. output.Shape.Select(length => (int)length)];
        Values = Type switch
        {
            OutputType.Bool or OutputType.Bit => output.Bools,
            OutputType.Int or OutputType.Uint => output.Integers,
            _ => output.Floats,
        };
    }

    /// <summary>The type it is declared with.</summary>
    public OutputType Type { get; }

    /// <summary>The width in bits it is declared with, if it is.</summary>
    public int? Width { get; }

    /// <summary>The dimensions of an array, empty for one value.</summary>
    public IReadOnlyList<int> Shape { get; }

    /// <summary>
    /// The values repetition by repetition: <c>bool[]</c> for a <c>bool</c> or <c>bit</c>, <c>long[]</c> for an
    /// <c>int</c> or <c>uint</c>, <c>double[]</c> for a <c>float</c> or <c>angle</c>.
    /// </summary>
    public Array Values { get; }

    /// <summary>Copies the outputs out of the library, by name.</summary>
    internal static Dictionary<string, Output> ReadAll(QraceControlOutputs handle)
    {
        var outputs = new Dictionary<string, Output>();
        var count = QraceControlApi.OutputsGetCount(handle);
        for (nuint index = 0; index < count; index++)
        {
            var output = QraceControlApi.OutputsGet(handle, index);
            outputs.Add(output.Name!, new Output(output));
        }
        return outputs;
    }
}
