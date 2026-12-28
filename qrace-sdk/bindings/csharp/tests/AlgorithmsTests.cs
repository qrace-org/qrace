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

using System.Numerics;
using System.Text.RegularExpressions;

namespace Alqontrol.Tests;

public class AlgorithmsTests
{
    [Fact]
    public void The_fourier_transform_of_0_has_every_value_alike()
    {
        using var transform = Algorithms.Qft(2);

        Assert.Equal(["00: 0.25", "01: 0.25", "10: 0.25", "11: 0.25"], GetProbabilities(transform));
    }

    [Fact]
    public void A_phase_is_estimated()
    {
        using var turn = new QuantumCircuit(1);
        turn.P(3.0 / 8 * 2 * Math.PI, 0);
        using var start = new QuantumCircuit(4);
        start.X(3);

        using var estimation = Algorithms.PhaseEstimation(3, turn);

        Assert.Equal(["1011: 1"], GetProbabilities(start.Compose(estimation)));
    }

    [Fact]
    public void A_search_finds_the_value_that_is_marked_from_either_start()
    {
        using var start = new QuantumCircuit(2);
        start.H(0);
        start.H(1);
        using var oracle = Algorithms.GroverOracle(["10"]);

        using var step = Algorithms.GroverOperator(oracle);
        using var sameStep = Algorithms.GroverOperator(oracle, start);

        Assert.Equal(1, Algorithms.OptimalNumIterations(1, 2));
        Assert.Equal(["10: 1"], GetProbabilities(start.Compose(step)));
        Assert.Equal(["10: 1"], GetProbabilities(start.Compose(sameStep)));
    }

    [Fact]
    public void An_ansatz_has_3_layers_and_reverse_linear_ties_unless_told_otherwise()
    {
        using var real = Algorithms.RealAmplitudes(3);
        using var sameReal = Algorithms.RealAmplitudes(3, Entanglement.ReverseLinear, 3);
        using var complex = Algorithms.EfficientSu2(3);
        using var sameComplex = Algorithms.EfficientSu2(3, Entanglement.ReverseLinear, 3);

        Assert.Equal(sameReal.ToQasm(), real.ToQasm());
        Assert.Equal(12, real.Parameters.Count);
        Assert.Equal(sameComplex.ToQasm(), complex.ToQasm());
        Assert.Equal(24, complex.Parameters.Count);
    }

    [Theory]
    [InlineData(Entanglement.ReverseLinear, "cx q[2], q[3];", 3)]
    [InlineData(Entanglement.Linear, "cx q[0], q[1];", 3)]
    [InlineData(Entanglement.Circular, "cx q[3], q[0];", 4)]
    [InlineData(Entanglement.Full, "cx q[0], q[1];", 6)]
    public void An_entanglement_says_which_qubits_a_layer_ties(Entanglement entanglement, string firstTie, int tieCount)
    {
        using var ansatz = Algorithms.RealAmplitudes(4, entanglement, 1);

        var ties = Regex.Matches(ansatz.ToQasm(), "cx .*;");

        Assert.Equal(firstTie, ties[0].Value);
        Assert.Equal(tieCount, ties.Count);
    }

    [Fact]
    public void A_cost_becomes_an_ansatz_of_one_layer_unless_told_otherwise()
    {
        using var cost = SparsePauliOp.FromList([("IZZ", 1), ("ZZI", 1)]);

        using var ansatz = Algorithms.QaoaAnsatz(cost);
        using var longer = Algorithms.QaoaAnsatz(cost, 2);

        Assert.Equal(["beta_0", "gamma_0"], ansatz.Parameters);
        Assert.Equal(["beta_0", "beta_1", "gamma_0", "gamma_1"], longer.Parameters);
    }

    [Fact]
    public void Numbers_are_added_and_multiplied()
    {
        // a is 3, on qubits 0 and 1, and b is 2, on qubits 2 and 3.
        using var numbers = new QuantumCircuit(4);
        numbers.X(0);
        numbers.X(1);
        numbers.X(3);

        using var sum = new QuantumCircuit(6).Compose(numbers).Compose(Algorithms.Adder(2));
        using var product = new QuantumCircuit(9).Compose(numbers).Compose(Algorithms.Multiplier(2));

        Assert.Equal(["010111: 1"], GetProbabilities(sum));
        Assert.Equal(["001101011: 1"], GetProbabilities(product));
    }

    [Fact]
    public void A_state_is_prepared_and_one_that_a_circuit_left_is_prepared_again()
    {
        using var preparation = Algorithms.PrepareState([0.6, new Complex(0, 0.8)]);
        using var state = Simulator.GetStatevector(preparation);
        using var samePreparation = Algorithms.PrepareState(state.Amplitudes());
        using var sameState = Simulator.GetStatevector(samePreparation);

        var amplitudes = sameState.Amplitudes();

        Assert.Equal(2, amplitudes.Length);
        Assert.Equal(0, (amplitudes[0] - 0.6).Magnitude, tolerance: 1e-9);
        Assert.Equal(0, (amplitudes[1] - new Complex(0, 0.8)).Magnitude, tolerance: 1e-9);
    }

    [Fact]
    public void What_cannot_be_part_of_a_ready_made_circuit_is_refused()
    {
        using var measured = new QuantumCircuit(1);
        measured.MeasureAll();

        AssertRefused(ErrorKind.InvalidInput, () => Algorithms.PhaseEstimation(1, measured));
        AssertRefused(ErrorKind.InvalidInput, () => Algorithms.GroverOracle(["0", "00"]));
        AssertRefused(ErrorKind.InvalidInput, () => Algorithms.PrepareState([1, 1]));
        AssertRefused(ErrorKind.Unsupported, () => Algorithms.Adder(10_001));
    }

    private static void AssertRefused(ErrorKind kind, Func<object> action)
    {
        Assert.Equal(kind, Assert.Throws<AlqontrolException>(action).Kind);
    }

    /// <summary>The values the qubits of a circuit may have, each as a key of counts, and how likely it is.</summary>
    private static List<string> GetProbabilities(QuantumCircuit circuit)
    {
        using var state = Simulator.GetStatevector(circuit);
        var probabilities = new List<string>();
        foreach (var (bits, probability) in state.ProbabilitiesDict())
        {
            if (probability > 1e-9)
            {
                probabilities.Add(FormattableString.Invariant($"{bits}: {Math.Round(probability, 9)}"));
            }
        }
        return probabilities;
    }
}
