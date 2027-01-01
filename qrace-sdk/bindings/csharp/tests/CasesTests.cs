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

using System.Numerics;
using System.Reflection;
using System.Text.Json;
using Qrace.Tests.Utils;

namespace Qrace.Tests;

using Outcome = Dictionary<string, object>;

/// <summary>The cases every wrapper passes: what each gives is what Rust gives.</summary>
public class CasesTests
{
    /// <summary>
    /// How far apart two numbers may be that are the same, as their last digits differ between processors.
    /// </summary>
    private const double Tolerance = 1e-9;

    private static readonly Case[] Cases = CasesFiles.Read<Case[]>("cases.json");

    private static readonly Dictionary<string, JsonElement> Expected =
        CasesFiles.Read<Dictionary<string, JsonElement>>("expected.json");

    public static TheoryData<string> Names => new(Cases.Select(testCase => testCase.Name));

    [Theory]
    [MemberData(nameof(Names))]
    public void A_case_gives_what_it_does_in_rust(string name)
    {
        var testCase = Cases.Single(testCase => testCase.Name == name);

        var outcome = JsonSerializer.SerializeToElement(GetOutcomeOrError(testCase));

        AssertSame(Expected[name], outcome, name);
    }

    /// <summary>Checks that two values are the same, but for the last digits of their numbers.</summary>
    private static void AssertSame(JsonElement expected, JsonElement actual, string place)
    {
        Assert.True(expected.ValueKind == actual.ValueKind, $"{place} is {actual}, and not {expected}");
        switch (expected.ValueKind)
        {
            case JsonValueKind.Object:
                Assert.Equal(GetNames(expected), GetNames(actual));
                foreach (var property in expected.EnumerateObject())
                {
                    AssertSame(property.Value, actual.GetProperty(property.Name), $"{place}, {property.Name}");
                }
                break;
            case JsonValueKind.Array:
                Assert.True(
                    expected.GetArrayLength() == actual.GetArrayLength(),
                    $"{place} is {actual}, and not {expected}");
                for (var index = 0; index < expected.GetArrayLength(); index++)
                {
                    AssertSame(expected[index], actual[index], $"{place}, {index}");
                }
                break;
            case JsonValueKind.Number:
                var difference = Math.Abs(expected.GetDouble() - actual.GetDouble());
                Assert.True(difference <= Tolerance, $"{place} is {actual}, and not {expected}");
                break;
            default:
                Assert.Equal(expected.ToString(), actual.ToString());
                break;
        }
    }

    private static IEnumerable<string> GetNames(JsonElement value)
    {
        return value.EnumerateObject().Select(property => property.Name).Order(StringComparer.Ordinal);
    }

    private static Outcome GetOutcomeOrError(Case testCase)
    {
        try
        {
            return GetOutcome(testCase);
        }
        catch (QraceException error)
        {
            return new Outcome { ["error"] = DescribeError(error) };
        }
    }

    /// <summary>All that is known of a case, by name.</summary>
    private static Outcome GetOutcome(Case testCase)
    {
        var outcome = new Outcome();
        if (testCase.Counts is not null)
        {
            var counts = testCase.Counts.ToDictionary(pair => pair[0].GetString()!, pair => pair[1].GetInt64());
            AddCounts(outcome, counts, testCase);
            return outcome;
        }
        AddPrograms(outcome, testCase);
        if (testCase.Search is Search search)
        {
            outcome["optimal_num_iterations"] =
                Algorithms.OptimalNumIterations(search.NumSolutions, search.NumQubits);
        }
        using var unassigned = GetCircuit(testCase);
        if (testCase.CallsOnCopy.Length > 0)
        {
            outcome["qasm_of_copy"] = ChangeCopy(unassigned, testCase.CallsOnCopy);
        }
        if (testCase.Combinations.Length > 0)
        {
            outcome["combinations"] = testCase.Combinations
                .Select(combination => Combine(unassigned, combination).ToQasm())
                .ToList();
        }
        AddCircuit(outcome, unassigned);
        if (testCase.HasGradient)
        {
            using var observable = GetObservable(testCase.Observable!);
            outcome["gradient"] = Simulator.GetGradient(unassigned, testCase.Values, observable);
        }
        using var circuit = unassigned.AssignParameters(testCase.Values);
        outcome["text"] = circuit.Draw();
        outcome["svg"] = circuit.DrawSvg();
        outcome["latex"] = circuit.DrawLatex();
        outcome["drawings"] = testCase.Drawings.Select(drawing => Draw(circuit, drawing)).ToList();
        AddSize(outcome, circuit);
        if (testCase.Run is not null)
        {
            AddRun(outcome, circuit, testCase.Run, testCase);
        }
        if (testCase.HasState)
        {
            AddState(outcome, circuit, testCase);
        }
        if (testCase.HasExpectationValue)
        {
            using var observable = GetObservable(testCase.Observable!);
            outcome["expectation_value"] = Simulator.GetExpectationValue(circuit, observable);
        }
        if (testCase.Measured is not null)
        {
            outcome["counts_of_shots"] = ToPairs(Counts.FromShots(circuit, testCase.Measured));
        }
        if (testCase.Fit is not null)
        {
            outcome["fitted"] = FitCircuit(circuit, testCase.Fit, testCase);
        }
        return outcome;
    }

    /// <summary>The program of the case, formatted and as OpenQASM 3, if it is asked for so.</summary>
    private static void AddPrograms(Outcome outcome, Case testCase)
    {
        if (testCase.IsFormatted)
        {
            outcome["formatted"] = Qasm.Format(testCase.Qasm!);
        }
        if (testCase.IsConverted)
        {
            outcome["converted"] = Qasm.ConvertQasm2(testCase.Qasm!);
        }
    }

    private static QuantumCircuit GetCircuit(Case testCase)
    {
        var circuit = StartCircuit(testCase);
        foreach (var call in testCase.Calls)
        {
            MakeCall(circuit, call);
        }
        return circuit;
    }

    private static QuantumCircuit StartCircuit(Case testCase)
    {
        if (testCase.Qasm is not null)
        {
            return QuantumCircuit.FromQasm(testCase.Qasm);
        }
        if (testCase.QasmFile is not null)
        {
            return QuantumCircuit.FromQasmFile(CasesFiles.GetPath(testCase.QasmFile));
        }
        if (testCase.Algorithm is not null)
        {
            return MakeAlgorithm(testCase.Algorithm);
        }
        return new QuantumCircuit(testCase.Circuit.Qubits, testCase.Circuit.Clbits);
    }

    private static QuantumCircuit MakeAlgorithm(Algorithm algorithm)
    {
        return algorithm.Name switch
        {
            "qft" => Algorithms.Qft(algorithm.NumQubits),
            "phase_estimation" => Algorithms.PhaseEstimation(
                algorithm.NumQubits,
                QuantumCircuit.FromQasm(algorithm.Unitary)),
            "grover_oracle" => Algorithms.GroverOracle(algorithm.MarkedStates),
            "grover_operator" => Algorithms.GroverOperator(
                QuantumCircuit.FromQasm(algorithm.Oracle),
                algorithm.StatePreparation is null ? null : QuantumCircuit.FromQasm(algorithm.StatePreparation)),
            "real_amplitudes" => algorithm.Reps is int reps
                ? Algorithms.RealAmplitudes(algorithm.NumQubits, GetEntanglement(algorithm), reps)
                : Algorithms.RealAmplitudes(algorithm.NumQubits),
            "efficient_su2" => algorithm.Reps is int reps
                ? Algorithms.EfficientSu2(algorithm.NumQubits, GetEntanglement(algorithm), reps)
                : Algorithms.EfficientSu2(algorithm.NumQubits),
            "qaoa_ansatz" => algorithm.Reps is int reps
                ? Algorithms.QaoaAnsatz(GetObservable(algorithm.CostOperator), reps)
                : Algorithms.QaoaAnsatz(GetObservable(algorithm.CostOperator)),
            "adder" => Algorithms.Adder(algorithm.NumQubits),
            "multiplier" => Algorithms.Multiplier(algorithm.NumQubits),
            "prepare_state" => Algorithms.PrepareState(
                algorithm.Amplitudes.Select(amplitude => new Complex(amplitude[0], amplitude[1]))),
            _ => throw new ArgumentException($"There is no circuit '{algorithm.Name}'.", nameof(algorithm)),
        };
    }

    /// <summary>The entanglement of a name such as <c>reverse_linear</c>.</summary>
    private static Entanglement GetEntanglement(Algorithm algorithm)
    {
        return Enum.Parse<Entanglement>(algorithm.Entanglement!.Replace("_", ""), ignoreCase: true);
    }

    private static void MakeCall(QuantumCircuit circuit, Call call)
    {
        switch (call.Method)
        {
            case "add_quantum_register":
                circuit.AddQuantumRegister(call.Size, call.Name);
                break;
            case "add_classical_register":
                circuit.AddClassicalRegister(call.Size, call.Name);
                break;
            case "append":
                circuit.Append(call.Name, call.Params, call.Qubits);
                break;
            case "barrier":
                circuit.Barrier(call.Qubits);
                break;
            case "delay":
                circuit.Delay(call.Params[0], call.Qubits, call.Unit);
                break;
            case "measure":
                circuit.Measure(call.Qubits, call.Clbits);
                break;
            case "measure_all":
                circuit.MeasureAll();
                break;
            default:
                CallByName(circuit, call);
                break;
        }
    }

    /// <summary>
    /// Calls a gate or <c>reset</c>: a method named as Qiskit's is, of angles and then qubits.
    /// </summary>
    private static void CallByName(QuantumCircuit circuit, Call call)
    {
        var name = char.ToUpperInvariant(call.Method[0]) + call.Method[1..];
        object[] arguments = [.. call.Params.Cast<object>(), .. call.Qubits.Cast<object>()];
        var method = typeof(QuantumCircuit).GetMethod(name, Type.GetTypeArray(arguments))!;
        method.Invoke(circuit, BindingFlags.DoNotWrapExceptions, binder: null, arguments, culture: null);
    }

    private static string ChangeCopy(QuantumCircuit circuit, Call[] calls)
    {
        using var copy = circuit.Copy();
        foreach (var call in calls)
        {
            MakeCall(copy, call);
        }
        return copy.ToQasm();
    }

    private static QuantumCircuit Combine(QuantumCircuit circuit, Combination combination)
    {
        return combination.Method switch
        {
            "compose" => circuit.Compose(
                QuantumCircuit.FromQasm(combination.Qasm),
                combination.Qubits,
                combination.Clbits),
            "inverse" => circuit.Inverse(),
            "control" => circuit.Control(combination.NumCtrlQubits),
            "power" => circuit.Power(combination.Exponent),
            _ => throw new ArgumentException($"There is no method '{combination.Method}'.", nameof(combination)),
        };
    }

    private static void AddCircuit(Outcome outcome, QuantumCircuit circuit)
    {
        outcome["qasm"] = circuit.ToQasm();
        outcome["num_qubits"] = circuit.NumQubits;
        outcome["num_clbits"] = circuit.NumClbits;
        outcome["qregs"] = ToPairs(circuit.Qregs);
        outcome["cregs"] = ToPairs(circuit.Cregs);
        outcome["parameters"] = circuit.Parameters;
    }

    private static List<object[]> ToPairs(IReadOnlyList<Register> registers)
    {
        return registers.Select(register => new object[] { register.Name, register.Size }).ToList();
    }

    private static List<object[]> ToPairs<T>(IReadOnlyDictionary<string, T> values)
        where T : notnull
    {
        return values.Select(entry => new object[] { entry.Key, entry.Value }).ToList();
    }

    private static string Draw(QuantumCircuit circuit, Drawing drawing)
    {
        return drawing.Output switch
        {
            "text" => circuit.Draw(new DrawOptions { Fold = drawing.Fold }),
            "svg" => circuit.DrawSvg(new SvgOptions
            {
                Fold = drawing.Fold,
                Width = drawing.Width,
                Scale = drawing.Scale,
                Theme = GetTheme(drawing.Theme),
            }),
            "latex" => circuit.DrawLatex(new LatexOptions { Fold = drawing.Fold }),
            _ => throw new ArgumentException($"There is no drawing '{drawing.Output}'.", nameof(drawing)),
        };
    }

    private static Theme? GetTheme(string? name)
    {
        return name is null ? null : Enum.Parse<Theme>(name, ignoreCase: true);
    }

    private static void AddSize(Outcome outcome, QuantumCircuit circuit)
    {
        outcome["depth"] = circuit.Depth();
        outcome["size"] = circuit.Size();
        outcome["count_ops"] = ToPairs(circuit.CountOps());
    }

    private static void AddRun(Outcome outcome, QuantumCircuit circuit, Run run, Case testCase)
    {
        var result = Simulator.Simulate(circuit, new SimulationOptions
        {
            Shots = run.Shots,
            Seed = run.Seed,
            MaxQubits = run.MaxQubits,
            Noise = GetNoise(run.Noise),
        });
        outcome["shots"] = result.Shots;
        outcome["seed"] = result.Seed;
        AddCounts(outcome, result.GetCounts(), testCase);
    }

    private static NoiseModel GetNoise(Noise noise)
    {
        return new NoiseModel
        {
            BitFlip = noise.BitFlip,
            PhaseFlip = noise.PhaseFlip,
            Depolarizing = noise.Depolarizing,
            DepolarizingTwoQubit = noise.DepolarizingTwoQubit,
            Readout0As1 = noise.Readout0As1,
            Readout1As0 = noise.Readout1As0,
            Relaxation = noise.Relaxation is null ? null : GetRelaxation(noise.Relaxation),
        };
    }

    private static Relaxation GetRelaxation(Times times)
    {
        return new Relaxation { T1 = times.T1, T2 = times.T2, GateSeconds = times.GateSeconds };
    }

    private static void AddCounts(Outcome outcome, IReadOnlyDictionary<string, long> counts, Case testCase)
    {
        outcome["counts"] = ToPairs(counts);
        outcome["histogram"] = Counts.DrawHistogramSvg(counts, new HistogramOptions
        {
            Scale = testCase.Histogram.Scale,
            Theme = GetTheme(testCase.Histogram.Theme),
            ShouldShowProbabilities = testCase.Histogram.ShouldShowProbabilities,
        });
        if (testCase.Observable is not null)
        {
            using var observable = GetObservable(testCase.Observable);
            AddObservable(outcome, observable);
            outcome["expectation_value_of_counts"] = Counts.GetExpectationValue(counts, observable);
        }
    }

    private static SparsePauliOp GetObservable(JsonElement[][] terms)
    {
        return SparsePauliOp.FromList(terms.Select(term => (term[0].GetString()!, term[1].GetDouble())));
    }

    private static void AddObservable(Outcome outcome, SparsePauliOp observable)
    {
        outcome["observable"] = observable.ToList()
            .Select(term => new object[] { term.Label, term.Coefficient })
            .ToList();
        outcome["num_qubits_of_observable"] = observable.NumQubits;
    }

    private static void AddState(Outcome outcome, QuantumCircuit circuit, Case testCase)
    {
        using var state = Simulator.GetStatevector(circuit);
        outcome["amplitudes"] = state.Amplitudes()
            .Select(amplitude => new[] { amplitude.Real, amplitude.Imaginary })
            .ToList();
        outcome["probabilities"] = state.Probabilities();
        outcome["probabilities_dict"] = ToPairs(state.ProbabilitiesDict());
        if (testCase.Observable is not null)
        {
            using var observable = GetObservable(testCase.Observable);
            AddObservable(outcome, observable);
            outcome["expectation_value_of_state"] = state.ExpectationValue(observable);
        }
    }

    /// <summary>
    /// What a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ
    /// between processors.
    /// </summary>
    private static Outcome FitCircuit(QuantumCircuit circuit, Fit fit, Case testCase)
    {
        using var target = GetTarget(fit);
        var fitted = Transpiler.Transpile(circuit, target, new TranspileOptions
        {
            OptimizationLevel = fit.OptimizationLevel,
            InitialLayout = fit.InitialLayout,
            ShouldResetQubits = fit.ShouldResetQubits,
        });
        var outcome = new Outcome
        {
            ["qubits"] = target.Qubits,
            ["coupling_map"] = target.CouplingMap.Select(pair => new[] { pair.Qubit1, pair.Qubit2 }).ToList(),
            ["initial_layout"] = fitted.InitialLayout,
            ["final_layout"] = fitted.FinalLayout,
        };
        AddSize(outcome, fitted.Circuit);
        if (testCase.Run is not null)
        {
            AddRun(outcome, fitted.Circuit, testCase.Run, testCase);
        }
        return outcome;
    }

    private static Target GetTarget(Fit fit)
    {
        if (fit.DeviceConfig is not null)
        {
            return Target.FromDeviceConfig(File.ReadAllText(CasesFiles.GetPath(fit.DeviceConfig)));
        }
        return new Target(fit.NumQubits, fit.CouplingMap.Select(pair => (pair[0], pair[1])), fit.BasisGates);
    }

    private static Outcome DescribeError(QraceException error)
    {
        var kind = error.Kind switch
        {
            ErrorKind.InvalidInput => "invalid input",
            ErrorKind.Unsupported => "unsupported",
            _ => "internal error",
        };
        return new Outcome
        {
            ["kind"] = kind,
            ["line"] = error.Line,
            ["column"] = error.Column,
            ["message"] = error.Message,
        };
    }
}
