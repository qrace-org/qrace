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
using Qrace.Control.Tests.Utils;

namespace Qrace.Control.Tests;

public class OutputTests
{
    private const string Program = """
        include "stdgates.inc";
        qubit q;
        reset q;
        x q;
        bit c;
        c = measure q;
        output int[8] sign; sign = 1 - 2 * int(c);
        output float half; half = 0.5 * float(int(c));
        output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
        output bit copy; copy = c;
        """;

    [Fact]
    public void The_outputs_are_worked_out_from_the_bits_of_each_shot()
    {
        using var compiled = TwoQubits.Compile(Program, new CompileOptions { Repetitions = 5 });
        using var twin = TwoQubits.StartTwin(new TwinOptions { Seed = 7 });
        using var cluster = Cluster.Connect(twin.ClusterAddress);
        var results = cluster.Run(compiled.Clusters["cluster"]);
        var bits = Assert.IsType<ThresholdedResult>(results["c"]).Values;

        var outputs = Compiler.ComputeOutputs(Program, results, 5);

        Assert.Equal(OutputType.Int, outputs["sign"].Type);
        Assert.Equal(8, outputs["sign"].Width);
        Assert.Empty(outputs["sign"].Shape);
        Assert.Equal(bits.Select(bit => 1 - 2 * (long)bit), (long[])outputs["sign"].Values);
        Assert.Equal(bits.Select(bit => 0.5 * bit), (double[])outputs["half"].Values);
        Assert.Equal([2], outputs["pair"].Shape);
        Assert.Equal(bits.SelectMany(bit => new[] { (long)bit, 2 }), (long[])outputs["pair"].Values);
        Assert.Equal(bits.Select(bit => bit == 1), (bool[])outputs["copy"].Values);
        Assert.Throws<ControlException>(
            () => Compiler.ComputeOutputs(Program, new Dictionary<string, AcquisitionResult>(), 5));
    }

    [Fact]
    public void The_bits_of_a_register_are_joined_into_a_number_a_shot()
    {
        var results = new Dictionary<string, AcquisitionResult>
        {
            ["c[0]"] = MakeBits(1, 0, 1),
            ["c[1]"] = MakeBits(0, 0, 1),
        };

        Assert.Equal([1UL, 0, 3], Compiler.JoinBits(results, "c"));
        Assert.Throws<ControlException>(() => Compiler.JoinBits(results, "d"));
    }

    private static ThresholdedResult MakeBits(params double[] bits)
    {
        return new ThresholdedResult(new QraceControlAcquisitionResult
        {
            Protocol = QraceControlAcquisitionProtocol.ThresholdedIqIntegration,
            BinMode = QraceControlBinMode.Append,
            Repetitions = (uint)bits.Length,
            Values = bits,
        });
    }
}
