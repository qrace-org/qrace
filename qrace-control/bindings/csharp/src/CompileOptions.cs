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

/// <summary>How a program is compiled.</summary>
public sealed record CompileOptions
{
    /// <summary>How many times the program is run.</summary>
    public int Repetitions { get; init; } = 1;

    /// <summary>The value of each <c>input</c> of the program, by name.</summary>
    public IReadOnlyDictionary<string, Input>? Inputs { get; init; }

    /// <summary>The text of each file the program includes, by the name it is included as.</summary>
    public IReadOnlyDictionary<string, string>? Includes { get; init; }

    /// <summary>How long <c>1dt</c> is, in seconds.</summary>
    public double? TimeStep { get; init; }

    /// <summary>The most operations the program may come to. There is no limit if left out.</summary>
    public long? MaxOperations { get; init; }

    /// <summary>
    /// How a <c>for</c> that the instrument can loop over is written: as a loop, if left out, or pass after pass.
    /// </summary>
    public LoopStrategy? LoopStrategy { get; init; }
}
