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

public class ShotsTests
{
    [Fact]
    public void Shots_are_counted_under_the_keys_of_a_simulation()
    {
        using var circuit = Circuits.NewBellPair();
        var measured = new Dictionary<string, double[]> { ["c[0]"] = [0, 1, 1], ["c[1]"] = [0, 1, 0] };

        var counts = Counts.FromShots(circuit, measured);

        Assert.Equal(new Dictionary<string, long> { ["00"] = 1, ["01"] = 1, ["11"] = 1 }, counts);
    }

    [Fact]
    public void A_value_that_is_no_bit_is_refused_by_the_name_of_the_bit()
    {
        using var circuit = Circuits.NewBellPair();
        var measured = new Dictionary<string, double[]> { ["c[0]"] = [double.NaN], ["c[1]"] = [0] };

        var refusal = Assert.Throws<AlqontrolException>(() => Counts.FromShots(circuit, measured));

        Assert.Contains("the bit 'c[0]' has the value NaN", refusal.Message);
    }
}
