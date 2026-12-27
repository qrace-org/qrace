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

public class CircuitTests
{
    private const string ParametricProgram =
        "input float theta; input float phi; qubit q; rx(theta) q; rz(phi) q;";

    [Fact]
    public void A_circuit_is_made_with_as_many_qubits_and_bits_as_it_is_given()
    {
        using var circuit = new QuantumCircuit(3, 2);

        Assert.Equal(3, circuit.NumQubits);
        Assert.Equal(2, circuit.NumClbits);
        Assert.Equal([new Register("q", 3)], circuit.Qregs);
        Assert.Equal([new Register("c", 2)], circuit.Cregs);
    }

    [Fact]
    public void Registers_are_added_to_a_circuit_of_none()
    {
        using var circuit = new QuantumCircuit();
        circuit.AddQuantumRegister(2, "data");
        circuit.AddQuantumRegister(1, "ancilla");
        circuit.AddClassicalRegister(1, "flag");

        Assert.Equal([new Register("data", 2), new Register("ancilla", 1)], circuit.Qregs);
        Assert.Equal([new Register("flag", 1)], circuit.Cregs);
    }

    [Fact]
    public void A_circuit_is_read_from_a_file()
    {
        using var circuit = QuantumCircuit.FromQasmFile(Repository.GetPath("examples/bell.qasm"));
        using var expected = Circuits.NewBellPair();

        Assert.Equal(expected.CountOps(), circuit.CountOps());
    }

    [Fact]
    public void A_mistake_in_a_program_is_thrown_with_its_line_and_column()
    {
        var refusal = Assert.Throws<AlqontrolException>(() => QuantumCircuit.FromQasm("qubit q;\n\n  ¤"));

        Assert.Equal(ErrorKind.InvalidInput, refusal.Kind);
        Assert.Equal((3, 3), (refusal.Line, refusal.Column));
        Assert.Contains("unexpected character '¤'", refusal.Message);
    }

    [Fact]
    public void A_gate_on_a_qubit_the_circuit_lacks_is_refused_and_leaves_it_as_it_was()
    {
        using var circuit = new QuantumCircuit(2);

        var refusal = Assert.Throws<AlqontrolException>(() => circuit.H(2));

        Assert.Contains("there is no qubit 2: the circuit has 2", refusal.Message);
        Assert.Equal(0, circuit.Size());
    }

    [Fact]
    public void A_list_of_qubits_is_measured_into_a_list_of_as_many_bits()
    {
        using var circuit = new QuantumCircuit(2, 2);
        circuit.Measure([0, 1], [1, 0]);

        Assert.Contains("c[1] = measure q[0];\nc[0] = measure q[1];", circuit.ToQasm());
        var refusal = Assert.Throws<AlqontrolException>(() => circuit.Measure([0, 1], [0]));
        Assert.Contains("2 qubits cannot be measured into 1 bits", refusal.Message);
    }

    [Fact]
    public void Any_sequence_of_numbers_is_a_list_of_qubits()
    {
        using var circuit = new QuantumCircuit(3, 3);
        circuit.Delay(1, Enumerable.Range(0, 3), "ns");
        circuit.Measure(new HashSet<int> { 0, 1 }, new List<int> { 0, 1 });

        Assert.Equal(3, circuit.Size());
    }

    [Fact]
    public void A_circuit_lists_what_it_does()
    {
        using var circuit = QuantumCircuit.FromQasm(
            "include \"stdgates.inc\"; qubit[2] q; bit[2] c; bit d; negctrl @ rx(0.5) q[1], q[0];"
            + " c = measure q; d = measure q[0];"
            + " if (c == 2) { x q[1]; if (d) { delay[2s] q[0]; } } else { h q[0]; }");

        var instructions = circuit.Instructions();

        Assert.Equal(5, instructions.Count);
        Assert.Equal(new Instruction("crx_o0", [0.5], [1, 0], [], null, [], []), instructions[0]);
        Assert.Equal(new Instruction("measure", [], [1], [1], null, [], []), instructions[2]);
        var branch = instructions[4];
        Assert.Equal(new Condition([0, 1], [2]), branch.Condition);
        Assert.Equal("x", branch.IfBlock[0].Name);
        Assert.Equal("h", Assert.Single(branch.ElseBlock).Name);
        var inner = branch.IfBlock[1];
        Assert.Equal(new Condition([2], [1]), inner.Condition);
        Assert.Equal([2.0], Assert.Single(inner.IfBlock).Params);
        Assert.Equal(branch.GetHashCode(), circuit.Instructions()[4].GetHashCode());
        Assert.NotEqual(branch, inner);
    }

    [Fact]
    public void A_name_in_an_angle_is_a_new_parameter_of_the_circuit()
    {
        using var circuit = new QuantumCircuit(1);

        circuit.Rx("2 * theta", 0);
        circuit.AppendExpressions("U", ["theta", "0.5", "phi"], [0]);

        Assert.Equal(["theta", "phi"], circuit.Parameters);
        Assert.Contains("rx(2 * theta) q[0];\nU(theta, 0.5, phi) q[0];", circuit.ToQasm());
    }

    [Fact]
    public void A_parameter_is_given_a_value_in_a_new_circuit()
    {
        using var circuit = QuantumCircuit.FromQasm(ParametricProgram);
        using var assigned = circuit.AssignParameters(new Dictionary<string, double> { ["phi"] = 0.5 });

        Assert.Equal(["theta"], assigned.Parameters);
        Assert.Equal(["theta", "phi"], circuit.Parameters);
        var refusal = Assert.Throws<AlqontrolException>(
            () => circuit.AssignParameters(new Dictionary<string, double> { ["lam"] = 1 }));
        Assert.Contains("no input named 'lam'", refusal.Message);
    }

    [Fact]
    public void A_copy_is_apart_from_its_circuit()
    {
        using var circuit = Circuits.NewBellPair();
        using var copy = circuit.Copy();
        var program = circuit.ToQasm();

        circuit.X(0);

        Assert.Equal(program, copy.ToQasm());
    }

    [Fact]
    public void A_circuit_made_of_others_leaves_them_as_they_are()
    {
        using var circuit = new QuantumCircuit(3);
        circuit.H(0);
        using var flip = new QuantumCircuit(1);
        flip.X(0);

        using var composed = circuit.Compose(flip.Control(), [2, 0]).Compose(flip, [1]);

        Assert.Contains("h q[0];\ncx q[2], q[0];\nx q[1];", composed.ToQasm());
        Assert.Equal(2, circuit.Compose(circuit).Size());
        Assert.Equal(1, circuit.Size());
        Assert.Equal(1, flip.NumQubits);
    }

    [Fact]
    public void A_power_takes_the_least_number_there_is()
    {
        using var empty = new QuantumCircuit(1);

        Assert.Equal(0, empty.Power(int.MinValue).Size());
    }

    [Fact]
    public void A_circuit_that_is_disposed_of_is_refused()
    {
        var circuit = new QuantumCircuit(1);
        circuit.Dispose();
        circuit.Dispose();

        Assert.Throws<ObjectDisposedException>(() => circuit.H(0));
        Assert.Throws<ObjectDisposedException>(() => circuit.Measure([], []));
        Assert.Throws<ObjectDisposedException>(() => Simulator.Simulate(circuit));
    }
}
