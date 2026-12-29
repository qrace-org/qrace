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

/// <summary>What repeating a program did to an acquisition.</summary>
public enum BinMode
{
    /// <summary>The repetitions were averaged into one.</summary>
    Average = 0,

    /// <summary>Each repetition has values of its own.</summary>
    Append = 1,

    /// <summary>The repetitions were counted by what they measured.</summary>
    Distribution = 2,
}
