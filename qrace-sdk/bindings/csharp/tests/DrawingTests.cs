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

using System.Globalization;
using System.Text.RegularExpressions;
using Qrace.Tests.Utils;

namespace Qrace.Tests;

public class DrawingTests
{
    private static readonly Dictionary<string, long> SomeCounts = new() { ["00"] = 60, ["11"] = 40 };

    [Fact]
    public void A_circuit_is_drawn_as_text()
    {
        using var circuit = Circuits.NewBellPair();

        Assert.Contains("q_0: ┤ H ├──■──┤M├───\n", circuit.Draw());
    }

    [Fact]
    public void A_long_circuit_is_folded_or_not()
    {
        using var circuit = new QuantumCircuit(1);
        for (var gate = 0; gate < 40; gate++)
        {
            circuit.H(0);
        }

        var folded = circuit.Draw(new DrawOptions { Fold = 40 });
        var inOneRow = circuit.Draw(new DrawOptions { Fold = -1 });

        Assert.All(folded.Split('\n'), line => Assert.True(line.Length <= 40, line));
        Assert.Equal(3, inOneRow.TrimEnd().Split('\n').Length);
    }

    [Fact]
    public void A_circuit_is_drawn_as_svg_in_a_size_and_for_a_page()
    {
        using var circuit = Circuits.NewBellPair();

        var svg = circuit.DrawSvg();
        var dark = circuit.DrawSvg(new SvgOptions { Theme = Theme.Dark });
        var large = circuit.DrawSvg(new SvgOptions { Scale = 2 });

        Assert.StartsWith("<svg ", svg);
        Assert.NotEqual(svg, dark);
        Assert.Equal(2 * GetWidth(svg), GetWidth(large));
    }

    [Fact]
    public void A_circuit_is_drawn_as_latex_in_rows_of_as_many_columns_as_asked_for()
    {
        using var circuit = Circuits.NewBellPair();

        var latex = circuit.DrawLatex();
        var folded = circuit.DrawLatex(new LatexOptions { Fold = 2 });
        var inOneRow = circuit.DrawLatex(new LatexOptions { Fold = -1 });

        Assert.Contains(@"\documentclass", latex);
        Assert.Equal(1, CountRows(latex));
        Assert.Equal(2, CountRows(folded));
        Assert.Equal(latex, inOneRow);
    }

    [Fact]
    public void Counts_are_drawn_as_svg()
    {
        var svg = Counts.DrawHistogramSvg(SomeCounts);
        var large = Counts.DrawHistogramSvg(SomeCounts, new HistogramOptions { Scale = 2, Theme = Theme.Dark });

        Assert.StartsWith("<svg ", svg);
        Assert.Equal(2 * GetWidth(svg), GetWidth(large));
    }

    [Fact]
    public void Runs_are_drawn_side_by_side()
    {
        var noisy = new Dictionary<string, long> { ["00"] = 50, ["01"] = 20, ["11"] = 30 };
        NamedCounts[] runs = [new("ideal", SomeCounts), new("noisy", noisy)];

        var svg = Counts.DrawHistogramOfRunsSvg(runs, new HistogramOptions { ShouldShowProbabilities = true });

        Assert.Contains("<title>noisy, 01: 0.200</title>", svg);
        Assert.Throws<QraceException>(() => Counts.DrawHistogramOfRunsSvg([]));
    }

    private static int CountRows(string latex)
    {
        return Regex.Matches(latex, @"\\begin\{quantikz\}").Count;
    }

    private static double GetWidth(string svg)
    {
        var width = Regex.Match(svg, "width=\"([0-9.]+)\"").Groups[1].Value;
        return double.Parse(width, CultureInfo.InvariantCulture);
    }
}
