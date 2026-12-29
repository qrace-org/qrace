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

using QraceControl.Generated;
using QraceTwin.Generated;

namespace Qrace.Control.Tests;

/// <summary>What the package makes of the values of the library, for those that no program here measures.</summary>
public class ResultTests
{
    [Fact]
    public void A_value_of_an_enum_is_named_as_that_of_the_library()
    {
        AssertAlike<QraceControlAcquisitionProtocol, AcquisitionProtocol>();
        AssertAlike<QraceControlBinMode, BinMode>();
        AssertAlike<QraceTwinModuleType, ModuleType>();
        AssertAlike<QraceControl.Generated.QraceControlFormat, QraceTwin.Generated.QraceControlFormat>();
    }

    [Fact]
    public void Times_of_all_windows_are_cut_where_each_window_ends()
    {
        var result = MakeResult(QraceControlValuesKind.TimeTraces, values: [1, 2, 3], traceEnds: [2, 2, 3]);

        var traces = Assert.IsType<TimeTracesResult>(AcquisitionResult.Read(result));

        Assert.Equal([[1.0, 2.0], [], [3.0]], traces.Values);
    }

    [Fact]
    public void Counts_and_times_are_as_the_library_gives_them()
    {
        var counts = AcquisitionResult.Read(MakeResult(QraceControlValuesKind.Counts, values: [3, 4]));
        var times = AcquisitionResult.Read(MakeResult(QraceControlValuesKind.Times, values: [1.5]));
        var distribution = AcquisitionResult.Read(
            MakeResult(QraceControlValuesKind.Distribution, counts: [0, 2], occurrences: [7, 1]));

        Assert.Equal([3.0, 4.0], Assert.IsType<CountsResult>(counts).Values);
        Assert.Equal([1.5], Assert.IsType<TimesResult>(times).Values);
        Assert.Equal([0, 2], Assert.IsType<DistributionResult>(distribution).Counts);
        Assert.Equal([7, 1], Assert.IsType<DistributionResult>(distribution).Occurrences);
    }

    private static void AssertAlike<TLibrary, TPackage>()
        where TLibrary : struct, Enum
        where TPackage : struct, Enum
    {
        Assert.Equal(
            Enum.GetValues<TLibrary>().Select(value => (value.ToString(), value.ToString("D"))),
            Enum.GetValues<TPackage>().Select(value => (value.ToString(), value.ToString("D"))));
    }

    private static QraceControlAcquisitionResult MakeResult(
        QraceControlValuesKind kind,
        double[]? values = null,
        uint[]? counts = null,
        uint[]? occurrences = null,
        nuint[]? traceEnds = null)
    {
        return new QraceControlAcquisitionResult
        {
            Label = "c",
            Kind = kind,
            Values = values ?? [],
            Imaginary = [],
            Counts = counts ?? [],
            Occurrences = occurrences ?? [],
            TraceEnds = traceEnds ?? [],
        };
    }
}
