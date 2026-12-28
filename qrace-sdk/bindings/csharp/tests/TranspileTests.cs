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

using Alqontrol.Tests.Utils;

namespace Alqontrol.Tests;

public class TranspileTests
{
    private static readonly string[] BasisGates = ["rx", "ry", "rz", "cz"];

    [Fact]
    public void A_fitted_circuit_has_the_gates_of_the_target_only_on_qubits_it_couples()
    {
        using var circuit = new QuantumCircuit(3);
        circuit.H(0);
        circuit.Cx(0, 1);
        circuit.Cx(0, 2);
        using var target = NewRow(3);

        var fitted = Transpiler.Transpile(circuit, target, new TranspileOptions { ShouldResetQubits = false });

        Assert.Subset(BasisGates.ToHashSet(), fitted.Circuit.CountOps().Keys.ToHashSet());
        Assert.DoesNotContain("cz $0, $2", fitted.Circuit.ToQasm());
        Assert.DoesNotContain("cz $2, $0", fitted.Circuit.ToQasm());
        using var state = Simulator.GetStatevector(fitted.Circuit);
        Assert.Equal(0.5, state.Probabilities()[0], tolerance: 1e-9);
        Assert.Equal(0.5, state.Probabilities()[7], tolerance: 1e-9);
    }

    [Fact]
    public void A_target_gives_its_qubits_and_couplings()
    {
        using var target = NewRow(3);

        Assert.Equal([0, 1, 2], target.Qubits);
        Assert.Equal([(0, 1), (1, 2)], target.CouplingMap);
    }

    [Fact]
    public void A_target_that_is_disposed_of_is_refused()
    {
        using var circuit = Circuits.NewBellPair();
        var target = NewRow(2);
        target.Dispose();

        Assert.Throws<ObjectDisposedException>(() => target.Qubits);
        Assert.Throws<ObjectDisposedException>(() => Transpiler.Transpile(circuit, target));
    }

    [Fact]
    public void What_the_library_refuses_of_a_device_is_an_exception()
    {
        using var circuit = Circuits.NewBellPair();
        using var target = NewRow(2);
        var options = new TranspileOptions { InitialLayout = [0, 0] };

        Assert.Throws<AlqontrolException>(() => Target.FromDeviceConfig("{"));
        Assert.Throws<AlqontrolException>(() => Transpiler.Transpile(circuit, target, options));
    }

    /// <summary>A device of qubits in a row, each coupled to the next.</summary>
    private static Target NewRow(int numQubits)
    {
        var couplingMap = Enumerable.Range(1, numQubits - 1).Select(qubit => (qubit - 1, qubit));
        return new Target(numQubits, couplingMap, BasisGates);
    }
}
