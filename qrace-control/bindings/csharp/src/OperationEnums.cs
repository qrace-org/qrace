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

namespace Qrace.Control;

/// <summary>A point of an operation that another is placed against.</summary>
public enum ReferencePoint
{
    /// <summary>Where it starts.</summary>
    Start = 1,

    /// <summary>Its middle.</summary>
    Center = 2,

    /// <summary>Where it ends.</summary>
    End = 3,
}

/// <summary>How the samples of a numerical pulse become those of the time grid of the instrument.</summary>
public enum Interpolation
{
    /// <summary>Straight lines between them.</summary>
    Linear = 1,

    /// <summary>The one nearest.</summary>
    Nearest = 2,

    /// <summary>The one before.</summary>
    Zero = 3,

    /// <summary>A linear spline.</summary>
    Slinear = 4,

    /// <summary>A quadratic spline.</summary>
    Quadratic = 5,

    /// <summary>A cubic spline.</summary>
    Cubic = 6,
}

/// <summary>How a loop is run.</summary>
public enum LoopStrategy
{
    /// <summary>The instrument runs the loop.</summary>
    Realtime = 1,

    /// <summary>The body is written out, pass after pass.</summary>
    Unrolled = 2,
}

/// <summary>The counts of triggers a thresholded count is 1 for.</summary>
public enum TriggerCondition
{
    /// <summary>Those below the threshold.</summary>
    LessThan = 1,

    /// <summary>The threshold and those above it.</summary>
    GreaterThanEqualTo = 2,
}

/// <summary>Which of the measurements a conditional operation is on came to 1 for it to be done.</summary>
public enum TriggerOperator
{
    /// <summary>Any of them.</summary>
    Or = 1,

    /// <summary>None of them.</summary>
    Nor = 2,

    /// <summary>All of them.</summary>
    And = 3,

    /// <summary>Not all of them.</summary>
    Nand = 4,

    /// <summary>An odd number of them.</summary>
    Xor = 5,

    /// <summary>An even number of them.</summary>
    Xnor = 6,
}

/// <summary>The trigger of a window whose time a time tag is.</summary>
public enum TimeSource
{
    /// <summary>The first.</summary>
    First = 1,

    /// <summary>The second.</summary>
    Second = 2,

    /// <summary>The last.</summary>
    Last = 3,
}

/// <summary>What the time of a time tag is counted from.</summary>
public enum TimeRef
{
    /// <summary>The start of the window.</summary>
    Start = 1,

    /// <summary>The end of the window.</summary>
    End = 2,

    /// <summary>The first trigger.</summary>
    First = 3,

    /// <summary>The last timestamp.</summary>
    Timestamp = 4,

    /// <summary>The first trigger on another port.</summary>
    Port = 5,
}
