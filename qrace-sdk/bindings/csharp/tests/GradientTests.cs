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

public class GradientTests
{
    /// <summary>Its state is expected to measure <c>cos(a) * cos(b)</c> of ZZ.</summary>
    private const string TwoAngles = "input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];";

    private static readonly Dictionary<string, double> SomeAngles = new() { ["b"] = 0.3, ["a"] = 0.7 };

    [Fact]
    public void A_gradient_has_a_number_a_parameter_in_the_order_of_the_circuit()
    {
        using var circuit = QuantumCircuit.FromQasm(TwoAngles);
        using var energy = SparsePauliOp.FromList([("ZZ", 2)]);

        var gradient = Simulator.GetGradient(circuit, SomeAngles, energy);

        Assert.Equal(2, gradient.Length);
        Assert.Equal(-2 * Math.Sin(0.7) * Math.Cos(0.3), gradient[0], tolerance: 1e-8);
        Assert.Equal(-2 * Math.Cos(0.7) * Math.Sin(0.3), gradient[1], tolerance: 1e-8);
    }

    [Fact]
    public async Task Another_thread_can_use_what_a_gradient_is_worked_out_of()
    {
        using var ansatz = Algorithms.RealAmplitudes(20, reps: 10);
        using var observable = SparsePauliOp.FromList([(new string('Z', 20), 1)]);
        var values = ansatz.Parameters.ToDictionary(name => name, _ => 0.1);

        await Threads.AssertUsableDuring(() => Simulator.GetGradient(ansatz, values, observable), () =>
        {
            Assert.Equal(20, ansatz.NumQubits);
            Assert.Equal(20, observable.NumQubits);
        });
    }

    [Fact]
    public void What_has_no_gradient_is_refused()
    {
        using var circuit = QuantumCircuit.FromQasm(TwoAngles);
        using var measured = QuantumCircuit.FromQasm("input float a; qubit q; rx(a) q; measure q; h q;");
        using var energy = SparsePauliOp.FromList([("ZZ", 2)]);
        using var small = SparsePauliOp.FromList([("Z", 1)]);
        var oneAngle = new Dictionary<string, double> { ["a"] = 0.7 };

        AssertRefused(() => Simulator.GetGradient(circuit, oneAngle, energy));
        AssertRefused(() => Simulator.GetGradient(circuit, SomeAngles, small));
        AssertRefused(() => Simulator.GetGradient(measured, oneAngle, small));
    }

    private static void AssertRefused(Func<object> action)
    {
        Assert.Equal(ErrorKind.InvalidInput, Assert.Throws<AlqontrolException>(action).Kind);
    }
}
