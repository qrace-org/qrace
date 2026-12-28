// This code is part of rfqontrol-tuner.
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

using RfqontrolTuner.Tests.Utils;

namespace RfqontrolTuner.Tests;

public class RecordingsTests
{
    private const string Resonator = "resonator_spectroscopy";

    [Fact]
    public void A_recorded_dataset_is_read_and_analysed()
    {
        var dataset = Recordings.ReadDataset(TwoTransmons.Recorded);
        var fits = Recordings.Analyse(Resonator, TwoTransmons.Recorded, "q06");

        Assert.NotEmpty(dataset.Variables);
        Assert.All(dataset.Variables.Values, variable => Assert.Equal(variable.Axes.Count, variable.Shape.Count));
        Assert.True(fits["frequency"].Value > 6e9);
    }

    [Fact]
    public void A_dataset_that_is_not_there_is_refused()
    {
        var error = Assert.Throws<RfqontrolTunerException>(() => Recordings.ReadDataset("missing"));

        Assert.Equal(ErrorKind.Io, error.Kind);
    }

    [Fact]
    public void What_a_session_records_is_analysed_to_the_same_fits()
    {
        using var output = new OutputFolder();
        using var chip = new TwoTransmons();
        using var session = Session.Open(chip.Options with { Output = output.Path });

        var run = session.RunNode(Resonator);

        var folder = Assert.Single(output.FindDatasets());
        var measured = Assert.IsType<ComplexVariable>(run.Dataset.Variables["yq06"]);
        var recorded = Assert.IsType<ComplexVariable>(Recordings.ReadDataset(folder).Variables["yq06"]);
        Assert.Equal(measured.Values, recorded.Values);
        Assert.Equal(run.Fits["q06"], Recordings.Analyse(Resonator, folder, "q06"));
    }
}
