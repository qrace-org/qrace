// This code is part of rfqontrol-tuner.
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

using System.Numerics;
using System.Text.Json;
using RfqontrolTuner.Generated;

namespace RfqontrolTuner;

/// <summary>
/// What was measured over some axes: a <see cref="ComplexVariable"/> for I and Q, or else a
/// <see cref="RealVariable"/>. The last axis varies fastest in its values.
/// </summary>
public abstract record Variable
{
    private protected Variable(
        IReadOnlyList<string> axes, IReadOnlyList<int> shape, IReadOnlyDictionary<string, JsonElement> attributes)
    {
        Axes = axes;
        Shape = shape;
        Attributes = attributes;
    }

    /// <summary>The names of its axes.</summary>
    public IReadOnlyList<string> Axes { get; }

    /// <summary>The length of each axis.</summary>
    public IReadOnlyList<int> Shape { get; }

    /// <summary>What more is known of it, such as its unit, by name.</summary>
    public IReadOnlyDictionary<string, JsonElement> Attributes { get; }

    /// <summary>Copies what the library gives, which has imaginary parts only if it is complex.</summary>
    internal static Variable Copy(
        RfqTunerVariable variable, int[] shape, IReadOnlyDictionary<string, JsonElement> attributes)
    {
        string[] axes = [.. variable.Axes.Select(axis => axis!)];
        if (variable.Imaginary.Length == 0)
        {
            return new RealVariable(axes, shape, attributes, variable.Real);
        }
        var points = variable.Real.Zip(variable.Imaginary, (real, imaginary) => new Complex(real, imaginary));
        return new ComplexVariable(axes, shape, attributes, [.. points]);
    }
}

/// <summary>Numbers measured over some axes.</summary>
public sealed record RealVariable : Variable
{
    internal RealVariable(
        IReadOnlyList<string> axes,
        IReadOnlyList<int> shape,
        IReadOnlyDictionary<string, JsonElement> attributes,
        IReadOnlyList<double> values)
        : base(axes, shape, attributes)
    {
        Values = values;
    }

    /// <summary>The numbers, the last axis varying fastest.</summary>
    public IReadOnlyList<double> Values { get; }
}

/// <summary>Points of the IQ plane measured over some axes.</summary>
public sealed record ComplexVariable : Variable
{
    internal ComplexVariable(
        IReadOnlyList<string> axes,
        IReadOnlyList<int> shape,
        IReadOnlyDictionary<string, JsonElement> attributes,
        IReadOnlyList<Complex> values)
        : base(axes, shape, attributes)
    {
        Values = values;
    }

    /// <summary>The points, the last axis varying fastest.</summary>
    public IReadOnlyList<Complex> Values { get; }
}
