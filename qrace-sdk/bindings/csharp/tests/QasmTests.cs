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

using System.Reflection;
using Qrace.Generated;

namespace Qrace.Tests;

public class QasmTests
{
    [Fact]
    public void A_program_is_formatted()
    {
        Assert.Equal("qubit q;\nh q;\n", Qasm.Format("qubit   q;h    q;"));
    }

    [Fact]
    public void An_openqasm_2_program_is_written_as_openqasm_3()
    {
        var converted = Qasm.ConvertQasm2("OPENQASM 2.0;\ninclude \"qelib1.inc\";");

        Assert.Equal("OPENQASM 3.0;\ninclude \"stdgates.inc\";", converted);
    }

    [Fact]
    public void The_package_has_the_version_of_the_library()
    {
        // The version of an assembly is only numbers, and leaves out that a package is a candidate.
        var package = typeof(QuantumCircuit).Assembly.GetCustomAttribute<AssemblyInformationalVersionAttribute>()!;

        Assert.Equal(QraceApi.Version, package.InformationalVersion.Split('+')[0]);
    }
}
