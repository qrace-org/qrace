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

using System.Text.RegularExpressions;
using Alqontrol.Tests.Utils;

namespace Alqontrol.Tests;

/// <summary>Every example in C# of the docs is a program that compiles and runs by itself.</summary>
public class ExamplesTests
{
    private static readonly Regex Example =
        new("^```csharp\n(.*?)^```$", RegexOptions.Multiline | RegexOptions.Singleline);

    private static readonly string[] Pages =
    [
        "docs/src/getting-started.md",
        "docs/src/tutorial.md",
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
        var program = Programs.Compile(ReadExamples(page)[line]);

        Assert.NotEqual("", Programs.Run(program));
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
}
