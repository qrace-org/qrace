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
using Alqontrol.Tests.Utils;

namespace Alqontrol.Tests;

public class SimulationTests
{
    private static readonly SimulationOptions LongRun = new()
    {
        Shots = 5_000_000,
        Seed = 1,
        Noise = new NoiseModel { BitFlip = 0.01 },
    };

    [Fact]
    public void A_bell_pair_is_measured_alike_and_a_seed_gives_the_same_counts_again()
    {
        using var circuit = Circuits.NewBellPair();

        var result = Simulator.Simulate(circuit, new SimulationOptions { Shots = 1000 });
        var again = Simulator.Simulate(circuit, new SimulationOptions { Shots = 1000, Seed = result.Seed });

        var counts = result.GetCounts();
        Assert.Equal(["00", "11"], counts.Keys);
        Assert.Equal(1000, counts["00"] + counts["11"]);
        Assert.Equal(1000, result.Shots);
        Assert.Equal(counts, again.GetCounts());
    }

    [Fact]
    public void A_simulation_without_options_has_1024_shots()
    {
        using var circuit = Circuits.NewBellPair();

        Assert.Equal(1024, Simulator.Simulate(circuit).Shots);
    }

    [Fact]
    public void Any_seed_there_is_can_be_given()
    {
        using var circuit = Circuits.NewBellPair();
        var options = new SimulationOptions { Shots = 10, Seed = ulong.MaxValue };

        Assert.Equal(ulong.MaxValue, Simulator.Simulate(circuit, options).Seed);
    }

    [Fact]
    public void Noise_is_in_what_is_counted()
    {
        using var circuit = new QuantumCircuit(1, 1);
        circuit.Measure(0, 0);
        var options = new SimulationOptions { Shots = 100, Noise = new NoiseModel { Readout0As1 = 1 } };

        var counts = Simulator.Simulate(circuit, options).GetCounts();

        Assert.Equal(new Dictionary<string, long> { ["1"] = 100 }, counts);
    }

    [Fact]
    public void What_a_simulation_refuses_is_an_exception_that_says_why()
    {
        AssertRefused(new SimulationOptions { Shots = 0 }, ErrorKind.InvalidInput, "needs 1 shot or more");
        AssertRefused(
            new SimulationOptions { Noise = new NoiseModel { BitFlip = 2 } },
            ErrorKind.InvalidInput,
            "from 0 to 1, and not 2");
        AssertRefused(new SimulationOptions { MaxQubits = 1 }, ErrorKind.Unsupported, "qubits");
    }

    [Fact]
    public async Task Another_thread_can_use_a_circuit_while_it_is_simulated()
    {
        using var circuit = Circuits.NewBellPair();

        await Threads.AssertUsableDuring(
            () => Simulator.Simulate(circuit, LongRun), () => Assert.Equal(4, circuit.Size()));
    }

    [Fact]
    public void A_state_gives_its_amplitudes_and_probabilities()
    {
        using var circuit = new QuantumCircuit(2);
        circuit.X(0);

        using var state = Simulator.GetStatevector(circuit);

        Assert.Equal(2, state.NumQubits);
        Assert.Equal([Complex.Zero, Complex.One, Complex.Zero, Complex.Zero], state.Amplitudes());
        Assert.Equal(Complex.One, state.Amplitude(1));
        Assert.Equal([0, 1, 0, 0], state.Probabilities());
        Assert.Equal(new Dictionary<string, double> { ["01"] = 1 }, state.ProbabilitiesDict());
        var refusal = Assert.Throws<AlqontrolException>(() => state.Amplitude(4));
        Assert.Contains("there is no amplitude 4: the state has 4", refusal.Message);
    }

    [Fact]
    public void A_state_goes_on_from_a_label_and_is_measured()
    {
        using var circuit = new QuantumCircuit(2);
        circuit.Cx(1, 0);
        using var label = Statevector.FromLabel("+0");
        using var bell = label.Evolve(circuit);

        var counts = bell.SampleCounts(1000, seed: 7);
        var (value, after) = bell.Measure([1], seed: 3);

        Assert.Equal(["00", "11"], counts.Keys);
        Assert.Equal(1000, counts["00"] + counts["11"]);
        Assert.Equal(counts, bell.SampleCounts(1000, seed: 7));
        using (after)
        {
            Assert.Equal([value + value], after.ProbabilitiesDict().Keys);
            var (both, again) = after.Measure();
            again.Dispose();
            Assert.Equal(value + value, both);
        }
        Assert.Equal(2, bell.ProbabilitiesDict().Count);
        var refusal = Assert.Throws<AlqontrolException>(() => Statevector.FromLabel("0x"));
        Assert.Contains("'0x' has 'x'", refusal.Message);
    }

    [Fact]
    public void A_state_of_many_qubits_gives_what_fits_in_memory_and_refuses_the_rest()
    {
        using var circuit = new QuantumCircuit(21);
        circuit.X(20);

        using var state = Simulator.GetStatevector(circuit);

        var probabilities = state.Probabilities();
        Assert.Equal(1 << 21, probabilities.Length);
        Assert.Equal(1 << 20, Array.IndexOf(probabilities, 1));
        Assert.Equal(Complex.One, state.Amplitude(1 << 20));
        foreach (var refused in new Func<object>[] { state.Amplitudes, state.ProbabilitiesDict })
        {
            var refusal = Assert.Throws<AlqontrolException>(refused);
            Assert.Equal(ErrorKind.Unsupported, refusal.Kind);
            Assert.Contains("for 20 qubits at most, and the state has 21: use Probabilities()", refusal.Message);
        }
    }

    [Fact]
    public void The_memory_of_states_nobody_disposed_of_is_given_back()
    {
        using var circuit = new QuantumCircuit(20);
        circuit.H(0);
        var memoryBefore = Environment.WorkingSet;

        // Each state takes 16 MiB, so all of them 3200 MiB.
        for (var round = 0; round < 200; round++)
        {
            Simulator.GetStatevector(circuit);
            // Frees what a collection has found, on a busy machine too. It starts no collection.
            GC.WaitForPendingFinalizers();
        }

        var growth = Environment.WorkingSet - memoryBefore;
        Assert.True(growth < 1600L << 20, $"the process grew by {growth >> 20} MiB");
    }

    [Fact]
    public void A_state_that_is_disposed_of_is_refused()
    {
        using var circuit = new QuantumCircuit(1);
        var state = Simulator.GetStatevector(circuit);
        state.Dispose();
        state.Dispose();

        Assert.Throws<ObjectDisposedException>(() => state.Probabilities());
    }

    [Fact]
    public void An_observable_is_asked_of_a_state_and_of_counts()
    {
        using var circuit = new QuantumCircuit(2);
        circuit.H(0);
        circuit.Cx(0, 1);
        using var state = Simulator.GetStatevector(circuit);
        using var observable = SparsePauliOp.FromList([("ZZ", 1), ("XX", 0.5)]);
        using var parity = SparsePauliOp.FromList([("ZZ", 1)]);
        var measured = new Dictionary<string, long> { ["00"] = 60, ["01"] = 10, ["11"] = 30 };

        Assert.Equal(2, observable.NumQubits);
        Assert.Equal([("ZZ", 1), ("XX", 0.5)], observable.ToList());
        Assert.Equal(1.5, state.ExpectationValue(observable), tolerance: 1e-12);
        Assert.Equal(0.8, Counts.GetExpectationValue(measured, parity), tolerance: 1e-12);
    }

    [Fact]
    public void A_circuit_of_500_qubits_has_an_expectation_value_though_no_state()
    {
        using var circuit = new QuantumCircuit(500);
        circuit.H(0);
        for (var qubit = 0; qubit < 499; qubit++)
        {
            circuit.Cx(qubit, qubit + 1);
        }
        using var parity = SparsePauliOp.FromList([(new string('X', 500), 2)]);

        Assert.Equal(2, Simulator.GetExpectationValue(circuit, parity));

        // A state of 500 qubits fits in no memory, and a T needs one.
        circuit.T(0);
        var refusal = Assert.Throws<AlqontrolException>(() => Simulator.GetExpectationValue(circuit, parity));
        Assert.Equal(ErrorKind.Unsupported, refusal.Kind);
    }

    [Fact]
    public void Some_gates_and_qubits_have_noise_of_their_own()
    {
        using var circuit = new QuantumCircuit(2);
        circuit.X(0);
        circuit.X(1);
        circuit.Cx(0, 1);
        circuit.MeasureAll();
        var flip = new LocalNoise { Gate = "x", Qubits = [0], Noise = new NoiseModel { BitFlip = 1 } };
        var pair = new LocalNoise { Qubits = [1, 0], Noise = new NoiseModel { DepolarizingPair = 1 } };
        var options = new SimulationOptions { Shots = 100, Noise = new NoiseModel { Local = [flip] } };
        var optionsWithPair = options with { Noise = new NoiseModel { Local = [flip, pair] } };

        var flipped = Simulator.Simulate(circuit, options).GetCounts();
        var mixed = Simulator.Simulate(circuit, optionsWithPair).GetCounts();

        Assert.Equal(100, flipped["10"]);
        Assert.Equal(4, mixed.Count);
    }

    [Fact]
    public void An_observable_is_estimated_on_noisy_qubits()
    {
        using var circuit = new QuantumCircuit(1);
        circuit.H(0);
        using var observable = SparsePauliOp.FromList([("X", 1)]);
        var options = new SimulationOptions { Shots = 10, Noise = new NoiseModel { PhaseFlip = 1 } };

        var value = Simulator.EstimateExpectationValue(circuit, observable, options);

        Assert.Equal(-1, value, tolerance: 1e-12);
    }

    [Fact]
    public async Task Another_thread_can_use_what_an_expectation_value_is_worked_out_of()
    {
        using var circuit = Circuits.NewLayers(20, 20);
        using var observable = SparsePauliOp.FromList([(new string('Z', 20), 1)]);

        await Threads.AssertUsableDuring(() => Simulator.GetExpectationValue(circuit, observable), () =>
        {
            Assert.Equal(20, circuit.NumQubits);
            Assert.Equal(20, observable.NumQubits);
        });
    }

    private static void AssertRefused(SimulationOptions options, ErrorKind kind, string message)
    {
        using var circuit = Circuits.NewBellPair();
        // A circuit of Clifford gates alone may have any number of qubits.
        circuit.T(0);
        var refusal = Assert.Throws<AlqontrolException>(() => Simulator.Simulate(circuit, options));
        Assert.Equal(kind, refusal.Kind);
        Assert.Contains(message, refusal.Message);
    }
}
