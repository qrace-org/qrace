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

namespace Qrace.Control;

/// <summary>Where an operation is placed: after the one before it if this says nothing else.</summary>
public sealed record Placement
{
    /// <summary>The name others are placed against it by.</summary>
    public string? Label { get; init; }

    /// <summary>The time from the point it is placed against, in seconds.</summary>
    public double RelTime { get; init; }

    /// <summary>The label of the operation it is placed against: the one before it if left out.</summary>
    public string? RefOp { get; init; }

    /// <summary>The point of that operation.</summary>
    public ReferencePoint? RefPt { get; init; }

    /// <summary>The point of this operation that goes there.</summary>
    [SuppressMessage("Naming", "CA1711", Justification = "The name qblox-scheduler has.")]
    public ReferencePoint? RefPtNew { get; init; }

    /// <summary>Further constraints on when it starts.</summary>
    public IReadOnlyList<TimingConstraint> TimingConstraints { get; init; } = [];
}

/// <summary>That an operation starts no earlier than a time after a point of another.</summary>
public sealed record TimingConstraint
{
    /// <summary>The time after the point, in seconds.</summary>
    public double RelTime { get; init; }

    /// <summary>The label of the other operation: the one before if left out.</summary>
    public string? RefSchedulable { get; init; }

    /// <summary>The point of the other operation.</summary>
    public ReferencePoint? RefPt { get; init; }

    /// <summary>The point of this operation.</summary>
    [SuppressMessage("Naming", "CA1711", Justification = "The name qblox-scheduler has.")]
    public ReferencePoint? RefPtNew { get; init; }
}
