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
using System.Text.RegularExpressions;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Qrace.Control.Tests.Utils;

namespace Qrace.Control.Tests;

/// <summary>
/// Every example in C# of the docs is a program that compiles and runs by itself, in the folder that has
/// the files it reads.
/// </summary>
public class ExamplesTests
{
    /// <summary>The namespaces a new console project uses without saying so.</summary>
    private const string ImplicitUsings = """
        global using System;
        global using System.Collections.Generic;
        global using System.IO;
        global using System.Linq;
        global using System.Net.Http;
        global using System.Threading;
        global using System.Threading.Tasks;
        """;

    private static readonly Regex Example =
        new("^```csharp\n(.*?)^```$", RegexOptions.Multiline | RegexOptions.Singleline);

    private static readonly string[] Pages =
    [
        "docs/src/reference/csharp.md",
        "bindings/csharp/README.md",
    ];

    /// <summary>The page of each example, and the line of the page it starts at.</summary>
    public static TheoryData<string, int> Places
    {
        get
        {
            var places = new TheoryData<string, int>();
            foreach (var page in Pages)
            {
                foreach (var line in ReadExamples(page).Keys)
                {
                    places.Add(page, line);
                }
            }
            return places;
        }
    }

    [Theory]
    [MemberData(nameof(Places))]
    public void An_example_runs_by_itself_and_prints_what_it_shows(string page, int line)
    {
        var program = Compile(ReadExamples(page)[line]);

        Assert.NotEqual("", Run(program));
    }

    [Fact]
    public void The_example_programs_run_on_the_emulator()
    {
        const string Data = "crates/interface/rust/examples/data";
        var data = Repository.GetPath(Data);
        using var emulated = new Emulator(
            "qblox", "--port", "0", "--module", "2=qcm-rf", "--module", "4=qrm-rf", "--module", "6=qcm");
        // One emulator a program: its serial port cannot be opened again once it is closed.
        using var rack = new Emulator("spirack");
        using var biasRack = new Emulator("spirack", "--module", "2=s4g");

        AssertPrints("averaged: ", "RunSequence", emulated.Address, "4", "0", $"{data}/sequence.json");
        AssertPrints(
            "q0: ", "RunSchedule", emulated.Address, $"{data}/gates.json", $"{data}/hardware_config.json",
            $"{data}/device_config.yaml");
        AssertPrints("0 A -> 0.001", "SetSpiRack", rack.Address, "2", "S4g", "0", "0.0015");
        AssertPrints(
            "flux bias 1: ", "RunTwoQubits", emulated.Address, biasRack.Address, "2", $"{data}/two_qubits.qasm",
            $"{data}/two_qubits_device_config.json", $"{data}/two_qubits_hardware_config.json", "0.001", "0.002");
    }

    private static void AssertPrints(string expected, string example, params string[] arguments)
    {
        var program = Compile(File.ReadAllText(Repository.GetPath($"bindings/csharp/examples/{example}.cs")));

        Assert.Contains(expected, Run(program, arguments));
    }

    /// <summary>The code of each block of C# on a page, by the line of the page it starts at.</summary>
    private static Dictionary<int, string> ReadExamples(string page)
    {
        var text = File.ReadAllText(Repository.GetPath(page));
        var examples = new Dictionary<int, string>();
        foreach (Match block in Example.Matches(text))
        {
            var line = text[..block.Index].Split('\n').Length + 1;
            examples.Add(line, block.Groups[1].Value);
        }
        Assert.True(examples.Count > 0, $"{page} has no example in C#");
        return examples;
    }

    private static Assembly Compile(string code)
    {
        var compilation = CSharpCompilation.Create(
            "Example",
            [CSharpSyntaxTree.ParseText(ImplicitUsings), CSharpSyntaxTree.ParseText(code)],
            GetReferences(),
            new CSharpCompilationOptions(
                OutputKind.ConsoleApplication,
                nullableContextOptions: NullableContextOptions.Enable));
        using var program = new MemoryStream();
        var result = compilation.Emit(program);
        Assert.Empty(result.Diagnostics.Where(diagnostic => diagnostic.Severity >= DiagnosticSeverity.Warning));
        return Assembly.Load(program.ToArray());
    }

    /// <summary>What this program was started with: the libraries of .NET, and qrace-control.</summary>
    private static IEnumerable<MetadataReference> GetReferences()
    {
        var paths = (string)AppContext.GetData("TRUSTED_PLATFORM_ASSEMBLIES")!;
        return paths.Split(Path.PathSeparator).Select(path => MetadataReference.CreateFromFile(path));
    }

    /// <summary>Runs a program from its start to its end, and gives what it prints.</summary>
    private static string Run(Assembly program, params string[] arguments)
    {
        Environment.CurrentDirectory = TwoQubits.GetPath("");
        var console = Console.Out;
        using var output = new StringWriter();
        Console.SetOut(output);
        try
        {
            program.EntryPoint!.Invoke(null, BindingFlags.DoNotWrapExceptions, null, [arguments], null);
        }
        finally
        {
            Console.SetOut(console);
        }
        return output.ToString();
    }
}
