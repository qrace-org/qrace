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

using System.Text.Json.Nodes;
using Qrace.Control.Tests.Utils;

namespace Qrace.Control.Tests;

public class SequencerTests
{
    private const int QcmSlot = 2;
    private const int QrmSlot = 4;
    private const int Bins = 10;

    private const string Acquiring = """
                move    0, R0     # bin
                move    10, R1    # bins left
                move    0, R2     # weight
        shot:   play    0, 0, 4
                acquire_weighed 0, R0, R2, R2, 100
                add     R0, 1, R0
                wait    1000
                loop    R1, @shot
                stop
        """;

    [Fact]
    public void A_sequence_runs_and_its_acquisitions_come_back()
    {
        using var emulator = new Emulator("qblox", "--port", "0");
        using var cluster = Cluster.Connect(emulator.Address);
        using var sequence = MakeAcquiring();

        cluster.UploadSequence(QrmSlot, 0, sequence);
        cluster.ArmSequencer(QrmSlot, 0);
        var armed = cluster.GetSequencerStatus(QrmSlot, 0);
        cluster.StartSequencer(QrmSlot, 0);
        var stopped = cluster.WaitForSequencer(QrmSlot, 0);
        var acquisitions = cluster.GetAcquisitions(QrmSlot, 0);
        cluster.StopSequencer(QrmSlot, 0);
        cluster.CheckErrorQueue();

        Assert.Equal(SequencerState.Armed, armed.State);
        Assert.Equal(SequencerState.Stopped, stopped.State);
        Assert.Empty(stopped.ErrFlags);
        var bins = acquisitions["averaged"].Bins;
        Assert.Equal(Bins, bins.Path0.Count);
        Assert.Equal(Enumerable.Repeat(1, Bins), bins.AvgCnt);
        Assert.True(double.IsNaN(acquisitions["single"].Bins.Path0[0]));
        Assert.Equal(1, acquisitions["single"].Index);
    }

    [Fact]
    public void A_sequencer_configuration_is_updated_in_part()
    {
        using var emulator = new Emulator("qblox", "--port", "0");
        using var cluster = Cluster.Connect(emulator.Address);
        var before = JsonNode.Parse(cluster.GetSequencerConfig(QcmSlot, 0))!;

        cluster.UpdateSequencerConfig(QcmSlot, 0, """{"/seq_proc/sync_en": true, "/awg/0/nco/freq_hz": 50e6}""");

        var after = JsonNode.Parse(cluster.GetSequencerConfig(QcmSlot, 0))!;
        Assert.True((bool)after["seq_proc"]!["sync_en"]!);
        Assert.Equal(50e6, (double)after["awg"]![0]!["nco"]!["freq_hz"]!);
        Assert.Equal(before["awg"]![0]!["gain_path"]!.ToJsonString(), after["awg"]![0]!["gain_path"]!.ToJsonString());
        Assert.Throws<ControlException>(
            () => cluster.UpdateSequencerConfig(QcmSlot, 0, """{"/awg/0/nco/x": 1}"""));
    }

    /// <summary>
    /// The numbers are those of the Python wrapper: a waveform, a weight or a path in the place of another changes
    /// them.
    /// </summary>
    [Fact]
    public void Each_path_plays_its_waveform_and_is_weighed_by_its_weight()
    {
        using var sequence = new Sequence(
            "set_mrk 15\nplay 0, 1, 4\nacquire_weighed 0, 0, 0, 1, 1000\nstop",
            new Dictionary<string, Waveform>
            {
                ["i"] = new([.. Enumerable.Repeat(0.5, 1200)], 0),
                ["q"] = new([.. Enumerable.Repeat(0.25, 1200)], 1),
            },
            new Dictionary<string, Waveform>
            {
                ["first"] = new([.. Enumerable.Repeat(1.0, 600)], 0),
                ["second"] = new([.. Enumerable.Repeat(0.5, 600)], 1),
            },
            new Dictionary<string, AcquisitionSpec> { ["m"] = new(1, 0) });
        using var twin = TwoQubits.StartTwin(new TwinOptions { Seed = 7 });
        using var cluster = Cluster.Connect(twin.ClusterAddress);

        cluster.UploadSequence(QrmSlot, 0, sequence);
        cluster.ArmSequencer(QrmSlot, 0);
        cluster.StartSequencer(QrmSlot, 0);
        cluster.WaitForSequencer(QrmSlot, 0);
        var bins = cluster.GetAcquisitions(QrmSlot, 0)["m"].Bins;

        Assert.Equal(25.323410034179688, bins.Path0[0], 1e-4);
        Assert.Equal(6.4148454666137695, bins.Path1[0], 1e-4);
    }

    [Fact]
    public void A_sequence_file_is_read_and_a_misspelled_key_of_one_is_refused()
    {
        using var emulator = new Emulator("qblox", "--port", "0");
        using var cluster = Cluster.Connect(emulator.Address);
        using var sequence = Sequence.FromFile(
            Repository.GetPath("crates/interface/rust/examples/data/sequence.json"));

        cluster.UploadSequence(QrmSlot, 0, sequence);

        var error = Assert.Throws<ControlException>(
            () => Sequence.FromJson("""{"program": "stop", "weigths": {}}"""));
        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.Contains("weigths", error.Message);
    }

    [Fact]
    public void Every_sequencer_is_started_and_stopped_and_a_scope_kept()
    {
        using var emulator = new Emulator("qblox", "--port", "0");
        using var cluster = Cluster.Connect(emulator.Address);
        using var sequence = MakeAcquiring();
        cluster.UploadSequence(QrmSlot, 0, sequence);
        cluster.ArmSequencer(QrmSlot, 0);

        cluster.StartAllSequencers();
        cluster.WaitForSequencer(QrmSlot, 0);
        cluster.StoreScopeAcquisition(QrmSlot, 0, "single");
        var stored = cluster.GetAcquisitions(QrmSlot, 0);
        cluster.DeleteAcquisitionData(QrmSlot, 0);
        var deleted = cluster.GetAcquisitions(QrmSlot, 0);
        cluster.StopAllSequencers();

        Assert.Equal(16384, stored["single"].ScopePath0.Data.Count);
        Assert.Equal(Enumerable.Repeat(0, Bins), deleted["averaged"].Bins.AvgCnt);
    }

    [Fact]
    public void Settings_and_channel_maps_are_set_and_read_back()
    {
        using var emulator = new Emulator(
            "qblox", "--port", "0", "--module", "2=qcm-rf", "--module", "4=qrm-rf", "--module", "6=qtm");
        using var cluster = Cluster.Connect(emulator.Address);

        cluster.SetChannelMap(QcmSlot, 0, new ChannelMap([0], [1]));
        cluster.SetAcquisitionChannelMap(QrmSlot, 0, new ChannelMap([0], [1]));
        cluster.UpdateSequencerConfig(QcmSlot, 0, """{"/seq_proc/sync_en": true}""");
        cluster.SetModuleParameter(QcmSlot, ModuleParameter.DacOffset, 1, 0.25);
        cluster.UpdateScopeConfig(QrmSlot, "{}");
        cluster.SetReferenceSource(isInternal: false);
        cluster.UpdateIoChannelConfig(6, 0, """{"out_mode": "high"}""");

        Assert.Equal([1], cluster.GetChannelMap(QcmSlot, 0).Path1);
        Assert.Equal([0], cluster.GetAcquisitionChannelMap(QrmSlot, 0).Path0);
        Assert.Contains("sync_en", cluster.GetSequencerConfig(QcmSlot, 0));
        Assert.Equal(0.25, cluster.GetModuleParameter(QcmSlot, ModuleParameter.DacOffset, 1), 1e-3);
        Assert.StartsWith("{", cluster.GetScopeConfig(QrmSlot));
        Assert.Contains("high", cluster.GetIoChannelConfig(6, 0));
        Assert.NotEmpty(cluster.GetIoChannelScopeData(6, 0));
    }

    [Fact]
    public void A_slot_below_zero_is_refused()
    {
        using var emulator = new Emulator("qblox", "--port", "0");
        using var cluster = Cluster.Connect(emulator.Address);

        Assert.Throws<ArgumentOutOfRangeException>(() => cluster.ArmSequencer(-1, 0));
    }

    private static Sequence MakeAcquiring()
    {
        return new Sequence(
            Acquiring,
            new Dictionary<string, Waveform> { ["block"] = new([0.5, 0.5, 0.5, 0.5], 0) },
            new Dictionary<string, Waveform> { ["flat"] = new([1, 1, 1, 1], 0) },
            new Dictionary<string, AcquisitionSpec> { ["averaged"] = new(Bins, 0), ["single"] = new(1, 1) });
    }
}
