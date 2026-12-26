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

namespace Alqontrol.Tests;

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
        var version = typeof(QuantumCircuit).Assembly.GetName().Version!;

        Assert.Equal(AlqApi.Version, version.ToString(fieldCount: 3));
    }
}
