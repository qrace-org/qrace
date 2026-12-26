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

/// <summary>An argument that cannot be right is refused by its name, before the library is called.</summary>
public class ArgumentTests
{
    [Fact]
    public void A_number_below_0_is_refused_by_name()
    {
        using var circuit = new QuantumCircuit(2, 2);
        using var state = Simulator.GetStatevector(new QuantumCircuit(1));

        AssertOutOfRange("numQubits", () => new QuantumCircuit(-1));
        AssertOutOfRange("numClbits", () => new QuantumCircuit(1, -1));
        AssertOutOfRange("size", () => circuit.AddQuantumRegister(-1, "a"));
        AssertOutOfRange("size", () => circuit.AddClassicalRegister(-1, "a"));
        AssertOutOfRange("qubit", () => circuit.Measure(-1, 0));
        AssertOutOfRange("clbit", () => circuit.Measure(0, -1));
        AssertOutOfRange("qubit", () => circuit.Reset(-1));
        AssertOutOfRange("qubits", () => circuit.Barrier(0, -1));
        AssertOutOfRange("qubits", () => circuit.Delay(1, -1, "ns"));
        AssertOutOfRange("qubits", () => circuit.Compose(circuit, [-1]));
        AssertOutOfRange("clbits", () => circuit.Compose(circuit, [0, 1], [-1]));
        AssertOutOfRange("numCtrlQubits", () => circuit.Control(-1));
        AssertOutOfRange("index", () => state.Amplitude(-1));
        AssertOutOfRange("couplingMap", () => new Target(2, [(0, -1)], []));
        AssertOutOfRange("numQubits", () => new Target(-1, [], []));
        AssertOutOfRange("numQubits", () => Algorithms.Qft(-1));
        AssertOutOfRange("numEvaluationQubits", () => Algorithms.PhaseEstimation(-1, circuit));
        AssertOutOfRange("numSolutions", () => Algorithms.OptimalNumIterations(-1, 2));
        AssertOutOfRange("reps", () => Algorithms.RealAmplitudes(2, reps: -1));
        AssertOutOfRange("entanglement", () => Algorithms.EfficientSu2(2, (Entanglement)4));
        AssertOutOfRange("numStateQubits", () => Algorithms.Adder(-1));
        AssertOutOfRange("numStateQubits", () => Algorithms.Multiplier(-1));
        AssertOutOfRange("counts", () => Counts.DrawHistogramSvg(new Dictionary<string, long> { ["0"] = -1 }));
        Assert.Equal(0, circuit.Size());
    }

    [Fact]
    public void A_qubit_below_0_is_refused_by_the_gate_it_is_for()
    {
        using var circuit = new QuantumCircuit(1);

        var refusal = Assert.Throws<ArgumentOutOfRangeException>(() => circuit.H(-1));

        Assert.StartsWith("A qubit of 'h' is a number from 0.", refusal.Message);
    }

    [Fact]
    public void An_option_out_of_range_is_refused_by_name()
    {
        using var circuit = Circuits.NewBellPair();
        using var target = new Target(2, [(0, 1)], ["cz"]);

        AssertOutOfRange("Shots", () => Simulator.Simulate(circuit, new SimulationOptions { Shots = -1 }));
        AssertOutOfRange("MaxQubits", () => Simulator.Simulate(circuit, new SimulationOptions { MaxQubits = -1 }));
        foreach (var level in new[] { -1, 4, 256 })
        {
            var options = new TranspileOptions { OptimizationLevel = level };
            AssertOutOfRange("OptimizationLevel", () => Transpiler.Transpile(circuit, target, options));
        }
        var layout = new TranspileOptions { InitialLayout = [0, -1] };
        AssertOutOfRange("InitialLayout", () => Transpiler.Transpile(circuit, target, layout));
        AssertOutOfRange("theme", () => circuit.DrawSvg(new SvgOptions { Theme = (Theme)5 }));
        Assert.Throws<AlqontrolException>(() => circuit.Draw(new DrawOptions { Fold = -2 }));
        Assert.Throws<AlqontrolException>(() => circuit.DrawLatex(new LatexOptions { Fold = -2 }));
    }

    [Fact]
    public void Null_is_refused_by_name()
    {
        using var circuit = new QuantumCircuit(1);
        using var target = new Target(1, [], []);
        using var observable = SparsePauliOp.FromList([("Z", 1)]);
        using var state = Simulator.GetStatevector(circuit);
        var counts = new Dictionary<string, long>();
        var values = new Dictionary<string, double>();

        AssertNull("qasm", () => QuantumCircuit.FromQasm(null!));
        AssertNull("path", () => QuantumCircuit.FromQasmFile(null!));
        AssertNull("qasm", () => Qasm.Format(null!));
        AssertNull("qasm", () => Qasm.ConvertQasm2(null!));
        AssertNull("name", () => circuit.AddQuantumRegister(1, null!));
        AssertNull("name", () => circuit.Append(null!, [], [0]));
        AssertNull("angles", () => circuit.Append("h", null!, [0]));
        AssertNull("qubits", () => circuit.Append("h", [], null!));
        AssertNull("clbits", () => circuit.Measure([0], null!));
        AssertNull("qubits", () => circuit.Barrier(null!));
        AssertNull("unit", () => circuit.Delay(1, 0, null!));
        AssertNull("values", () => circuit.AssignParameters(null!));
        AssertNull("other", () => circuit.Compose(null!));
        AssertNull("unitary", () => Algorithms.PhaseEstimation(1, null!));
        AssertNull("markedStates", () => Algorithms.GroverOracle(null!));
        AssertNull("markedStates", () => Algorithms.GroverOracle([null!]));
        AssertNull("oracle", () => Algorithms.GroverOperator(null!));
        AssertNull("costOperator", () => Algorithms.QaoaAnsatz(null!));
        AssertNull("amplitudes", () => Algorithms.PrepareState(null!));
        AssertNull("circuit", () => Simulator.Simulate(null!));
        AssertNull("circuit", () => Simulator.GetStatevector(null!));
        AssertNull("circuit", () => Simulator.GetExpectationValue(null!, observable));
        AssertNull("observable", () => Simulator.GetExpectationValue(circuit, null!));
        AssertNull("circuit", () => Simulator.GetGradient(null!, values, observable));
        AssertNull("values", () => Simulator.GetGradient(circuit, null!, observable));
        AssertNull("observable", () => Simulator.GetGradient(circuit, values, null!));
        AssertNull("observable", () => state.ExpectationValue(null!));
        AssertNull("observable", () => Counts.GetExpectationValue(counts, null!));
        AssertNull("counts", () => Counts.GetExpectationValue(null!, observable));
        AssertNull("counts", () => Counts.DrawHistogramSvg(null!));
        AssertNull("list", () => SparsePauliOp.FromList(null!));
        AssertNull("circuit", () => Transpiler.Transpile(null!, target));
        AssertNull("target", () => Transpiler.Transpile(circuit, null!));
        AssertNull("couplingMap", () => new Target(1, null!, []));
        AssertNull("basisGates", () => new Target(1, [], null!));
        AssertNull("basisGates", () => new Target(1, [], [null!]));
        AssertNull("text", () => Target.FromDeviceConfig(null!));
        AssertNull("circuit", () => Counts.FromShots(null!, new Dictionary<string, double[]>()));
        AssertNull("measured", () => Counts.FromShots(circuit, null!));
    }

    [Fact]
    public void A_text_with_a_zero_character_is_refused_by_name()
    {
        var refusal = Assert.Throws<ArgumentException>(() => Qasm.Format("qubit q;\0 h q;"));

        Assert.Equal("qasm", refusal.ParamName);
    }

    private static void AssertOutOfRange(string name, Func<object?> action)
    {
        Assert.Equal(name, Assert.Throws<ArgumentOutOfRangeException>(action).ParamName);
    }

    private static void AssertOutOfRange(string name, Action action)
    {
        Assert.Equal(name, Assert.Throws<ArgumentOutOfRangeException>(action).ParamName);
    }

    private static void AssertNull(string name, Func<object?> action)
    {
        Assert.Equal(name, Assert.Throws<ArgumentNullException>(action).ParamName);
    }

    private static void AssertNull(string name, Action action)
    {
        Assert.Equal(name, Assert.Throws<ArgumentNullException>(action).ParamName);
    }
}
