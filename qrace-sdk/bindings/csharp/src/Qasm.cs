// This code is part of alqontrol.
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

using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>What is done with the text of an OpenQASM program.</summary>
public static class Qasm
{
    /// <summary>
    /// Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks indented by
    /// four spaces. Comments are not kept.
    /// </summary>
    public static string Format(string qasm)
    {
        return AlqApi.FormatQasm(Arguments.CheckText(qasm, nameof(qasm)))!;
    }

    /// <summary>Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on.</summary>
    public static string ConvertQasm2(string qasm)
    {
        return AlqApi.ConvertQasm2(Arguments.CheckText(qasm, nameof(qasm)))!;
    }
}
