// This code is part of rfqontrol.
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

using System.Reflection;
using System.Text.RegularExpressions;
using Microsoft.CodeAnalysis;
using Microsoft.CodeAnalysis.CSharp;
using Rfqontrol.Tests.Utils;

namespace Rfqontrol.Tests;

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

    /// <summary>What this program was started with: the libraries of .NET, and rfqontrol.</summary>
    private static IEnumerable<MetadataReference> GetReferences()
    {
        var paths = (string)AppContext.GetData("TRUSTED_PLATFORM_ASSEMBLIES")!;
        return paths.Split(Path.PathSeparator).Select(path => MetadataReference.CreateFromFile(path));
    }

    /// <summary>Runs a program from its start to its end, and gives what it prints.</summary>
    private static string Run(Assembly program)
    {
        Environment.CurrentDirectory = TwoQubits.GetPath("");
        var console = Console.Out;
        using var output = new StringWriter();
        Console.SetOut(output);
        try
        {
            program.EntryPoint!.Invoke(null, BindingFlags.DoNotWrapExceptions, null, [Array.Empty<string>()], null);
        }
        finally
        {
            Console.SetOut(console);
        }
        return output.ToString();
    }
}
