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

using QraceControl.Generated;

namespace Qrace.Control;

/// <summary>
/// The value of an <c>input</c> of a program: a <c>bool</c>, an <c>int</c>, a <c>long</c>, a <c>double</c>, or
/// an array of them, such as a <c>double[]</c> or an <c>int[,]</c>. Each becomes an input where one is wanted.
/// A duration is in seconds.
/// </summary>
public sealed class Input
{
    private readonly Array values;
    private readonly nuint[] dimensions;

    private Input(Array values, nuint[] dimensions)
    {
        this.values = values;
        this.dimensions = dimensions;
    }

    /// <summary>A truth value.</summary>
    public static implicit operator Input(bool value)
    {
        return new Input(new[] { value }, []);
    }

    /// <summary>A whole number.</summary>
    public static implicit operator Input(long value)
    {
        return new Input(new[] { value }, []);
    }

    /// <summary>Any other number.</summary>
    public static implicit operator Input(double value)
    {
        return new Input(new[] { value }, []);
    }

    /// <summary>An array, with as many dimensions as the input has.</summary>
    public static implicit operator Input(Array values)
    {
        ArgumentNullException.ThrowIfNull(values);
        var dimensions = new nuint[values.Rank];
        for (var dimension = 0; dimension < values.Rank; dimension++)
        {
            dimensions[dimension] = (nuint)values.GetLength(dimension);
        }
        return new Input(values, dimensions);
    }

    /// <summary>Gives the input to the library, under the name the program has for it.</summary>
    internal void AddTo(QraceControlConversionOptions options, string name)
    {
        // An array of several dimensions is read row by row, which is how the library takes it.
        var type = values.GetType().GetElementType();
        if (type == typeof(bool))
        {
            QraceControlApi.ConversionOptionsAddBools(options, name, [.. values.Cast<bool>()], dimensions);
        }
        else if (type == typeof(int))
        {
            var integers = values.Cast<int>().Select(value => (long)value);
            QraceControlApi.ConversionOptionsAddIntegers(options, name, [.. integers], dimensions);
        }
        else if (type == typeof(long))
        {
            QraceControlApi.ConversionOptionsAddIntegers(options, name, [.. values.Cast<long>()], dimensions);
        }
        else if (type == typeof(double))
        {
            QraceControlApi.ConversionOptionsAddFloats(options, name, [.. values.Cast<double>()], dimensions);
        }
        else
        {
            throw new ArgumentException($"The input '{name}' is an array of {type}, not of bool, int, long or double.");
        }
    }
}
