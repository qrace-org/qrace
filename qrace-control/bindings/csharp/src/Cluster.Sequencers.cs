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

namespace Qrace.Control;

/// <summary>
/// The sequencers of a cluster one by one. Slots count from 1 and sequencers from 0, and a setting that has parts is
/// taken and given as the text of JSON.
/// </summary>
public sealed partial class Cluster
{
    /// <summary>Puts a sequence on a sequencer.</summary>
    public void UploadSequence(int slot, int sequencer, Sequence sequence)
    {
        ArgumentNullException.ThrowIfNull(sequence);
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            QraceControlApi.QbloxUploadSequence(handle, module, number, sequence.Handle);
        }
    }

    /// <summary>Makes a sequencer ready to start.</summary>
    public void ArmSequencer(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            QraceControlApi.QbloxArmSequencer(handle, module, number);
        }
    }

    /// <summary>Starts an armed sequencer.</summary>
    public void StartSequencer(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            QraceControlApi.QbloxStartSequencer(handle, module, number);
        }
    }

    /// <summary>Stops a sequencer.</summary>
    public void StopSequencer(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            QraceControlApi.QbloxStopSequencer(handle, module, number);
        }
    }

    /// <summary>Forgets what a sequencer acquired.</summary>
    public void DeleteAcquisitionData(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            QraceControlApi.QbloxDeleteAcquisitionData(handle, module, number);
        }
    }

    /// <summary>Starts every armed sequencer.</summary>
    public void StartAllSequencers()
    {
        lock (turn)
        {
            QraceControlApi.QbloxStartAllSequencers(handle);
        }
    }

    /// <summary>Stops every sequencer of every module, armed ones included.</summary>
    public void StopAllSequencers()
    {
        lock (turn)
        {
            QraceControlApi.QbloxStopAllSequencers(handle);
        }
    }

    /// <summary>Raises what the cluster has to say went wrong.</summary>
    public void CheckErrorQueue()
    {
        lock (turn)
        {
            QraceControlApi.QbloxCheckErrorQueue(handle);
        }
    }

    /// <summary>Arms the sequencers that instructions use, once the cluster is prepared for them.</summary>
    public void Arm(ClusterInstructions instructions)
    {
        ArgumentNullException.ThrowIfNull(instructions);
        lock (turn)
        {
            QraceControlApi.QbloxArm(handle, instructions.Handle);
        }
    }

    /// <summary>Asks how a sequencer is.</summary>
    public SequencerStatus GetSequencerStatus(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            using var report = QraceControlApi.QbloxGetSequencerStatus(handle, module, number);
            return new SequencerStatus(QraceControlApi.SequencerReportGet(report));
        }
    }

    /// <summary>Waits until a sequencer has stopped, 10 seconds if the timeout is left out.</summary>
    public SequencerStatus WaitForSequencer(int slot, int sequencer, TimeSpan? timeout = null)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        var milliseconds = Arguments.CheckTimeout(timeout, nameof(timeout));
        lock (turn)
        {
            using var report = QraceControlApi.QbloxWaitForSequencer(handle, module, number, milliseconds);
            return new SequencerStatus(QraceControlApi.SequencerReportGet(report));
        }
    }

    /// <summary>Gives what a sequencer acquired, by name.</summary>
    public IReadOnlyDictionary<string, SequencerAcquisition> GetAcquisitions(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            using var acquisitions = QraceControlApi.QbloxGetAcquisitions(handle, module, number);
            return ReadAll(acquisitions);
        }
    }

    /// <summary>Keeps the last trace of the inputs under the name of an acquisition.</summary>
    public void StoreScopeAcquisition(int slot, int sequencer, string name)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        Arguments.CheckText(name, nameof(name));
        lock (turn)
        {
            QraceControlApi.QbloxStoreScopeAcquisition(handle, module, number, name);
        }
    }

    /// <summary>Takes the reference clock from the cluster's own, or from its input.</summary>
    public void SetReferenceSource(bool isInternal)
    {
        lock (turn)
        {
            QraceControlApi.QbloxSetReferenceSource(handle, isInternal);
        }
    }

    /// <summary>Sets a setting of a module, of the output or input at an index.</summary>
    public void SetModuleParameter(int slot, ModuleParameter parameter, int index, double value)
    {
        var module = Arguments.CheckCount(slot, nameof(slot));
        var number = Arguments.CheckCount(index, nameof(index));
        lock (turn)
        {
            QraceControlApi.QbloxSetModuleParameter(handle, module, (QraceControlModuleParameter)parameter, number, value);
        }
    }

    /// <summary>Gives a setting of a module, of the output or input at an index.</summary>
    public double GetModuleParameter(int slot, ModuleParameter parameter, int index)
    {
        var module = Arguments.CheckCount(slot, nameof(slot));
        var number = Arguments.CheckCount(index, nameof(index));
        lock (turn)
        {
            return QraceControlApi.QbloxGetModuleParameter(handle, module, (QraceControlModuleParameter)parameter, number);
        }
    }

    /// <summary>Gives the configuration of a sequencer, as JSON.</summary>
    public string GetSequencerConfig(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            return QraceControlApi.QbloxGetSequencerConfig(handle, module, number)!;
        }
    }

    /// <summary>Changes values of the configuration of a sequencer: a JSON object of them by their pointers.</summary>
    public void UpdateSequencerConfig(int slot, int sequencer, string changesJson)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        Arguments.CheckText(changesJson, nameof(changesJson));
        lock (turn)
        {
            QraceControlApi.QbloxUpdateSequencerConfig(handle, module, number, changesJson);
        }
    }

    /// <summary>Gives the configuration of the scope of a module, as JSON.</summary>
    public string GetScopeConfig(int slot)
    {
        var module = Arguments.CheckCount(slot, nameof(slot));
        lock (turn)
        {
            return QraceControlApi.QbloxGetScopeConfig(handle, module)!;
        }
    }

    /// <summary>Changes values of the configuration of the scope of a module.</summary>
    public void UpdateScopeConfig(int slot, string changesJson)
    {
        var module = Arguments.CheckCount(slot, nameof(slot));
        Arguments.CheckText(changesJson, nameof(changesJson));
        lock (turn)
        {
            QraceControlApi.QbloxUpdateScopeConfig(handle, module, changesJson);
        }
    }

    /// <summary>Gives the configuration of a digital channel of a timing module, as JSON.</summary>
    public string GetIoChannelConfig(int slot, int channel)
    {
        var module = Arguments.CheckCount(slot, nameof(slot));
        var number = Arguments.CheckCount(channel, nameof(channel));
        lock (turn)
        {
            return QraceControlApi.QbloxGetIoChannelConfig(handle, module, number)!;
        }
    }

    /// <summary>Changes values of the configuration of a digital channel.</summary>
    public void UpdateIoChannelConfig(int slot, int channel, string changesJson)
    {
        var module = Arguments.CheckCount(slot, nameof(slot));
        var number = Arguments.CheckCount(channel, nameof(channel));
        Arguments.CheckText(changesJson, nameof(changesJson));
        lock (turn)
        {
            QraceControlApi.QbloxUpdateIoChannelConfig(handle, module, number, changesJson);
        }
    }

    /// <summary>Gives what a digital channel recorded, as JSON.</summary>
    public string GetIoChannelScopeData(int slot, int channel)
    {
        var module = Arguments.CheckCount(slot, nameof(slot));
        var number = Arguments.CheckCount(channel, nameof(channel));
        lock (turn)
        {
            return QraceControlApi.QbloxGetIoChannelScopeData(handle, module, number)!;
        }
    }

    /// <summary>Gives the outputs that the paths of a sequencer are connected to.</summary>
    public ChannelMap GetChannelMap(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            using var channels = QraceControlApi.QbloxGetChannelMap(handle, module, number);
            return Read(channels);
        }
    }

    /// <summary>Connects the paths of a sequencer to outputs.</summary>
    public void SetChannelMap(int slot, int sequencer, ChannelMap map)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        var written = Write(map);
        lock (turn)
        {
            QraceControlApi.QbloxSetChannelMap(handle, module, number, written);
        }
    }

    /// <summary>Gives the inputs that the acquisition paths of a sequencer are connected to.</summary>
    public ChannelMap GetAcquisitionChannelMap(int slot, int sequencer)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        lock (turn)
        {
            using var channels = QraceControlApi.QbloxGetAcquisitionChannelMap(handle, module, number);
            return Read(channels);
        }
    }

    /// <summary>Connects the paths of a sequencer to inputs.</summary>
    public void SetAcquisitionChannelMap(int slot, int sequencer, ChannelMap map)
    {
        var (module, number) = CheckSequencer(slot, sequencer);
        var written = Write(map);
        lock (turn)
        {
            QraceControlApi.QbloxSetAcquisitionChannelMap(handle, module, number, written);
        }
    }

    private static (uint Slot, uint Sequencer) CheckSequencer(int slot, int sequencer)
    {
        return (Arguments.CheckCount(slot, nameof(slot)), Arguments.CheckCount(sequencer, nameof(sequencer)));
    }

    private static Dictionary<string, SequencerAcquisition> ReadAll(QraceControlAcquisitions acquisitions)
    {
        var read = new Dictionary<string, SequencerAcquisition>();
        var count = QraceControlApi.AcquisitionsGetCount(acquisitions);
        for (nuint index = 0; index < count; index++)
        {
            var acquisition = QraceControlApi.AcquisitionsGet(acquisitions, index);
            read.Add(acquisition.Name!, Read(acquisition));
        }
        return read;
    }

    private static SequencerAcquisition Read(QraceControlAcquisition acquisition)
    {
        var bins = new IntegratedBins(
            acquisition.IntegrationPath0,
            acquisition.IntegrationPath1,
            acquisition.Threshold,
            [.. acquisition.AvgCnt.Select(count => (int)count)]);
        return new SequencerAcquisition(
            (int)acquisition.Index, Read(acquisition.ScopePath0), Read(acquisition.ScopePath1), bins);
    }

    private static ScopePath Read(QraceControlScopePath path)
    {
        return new ScopePath(path.Data, path.IsOutOfRange, (int)path.AvgCnt);
    }

    private static ChannelMap Read(QraceControlChannels channels)
    {
        var map = QraceControlApi.ChannelsGet(channels);
        return new ChannelMap(
            [.. map.Path0.Select(channel => (int)channel)], [.. map.Path1.Select(channel => (int)channel)]);
    }

    private static QraceControlChannelMap Write(ChannelMap map)
    {
        ArgumentNullException.ThrowIfNull(map);
        return new QraceControlChannelMap
        {
            Path0 = [.. map.Path0.Select(channel => Arguments.CheckCount(channel, nameof(map)))],
            Path1 = [.. map.Path1.Select(channel => Arguments.CheckCount(channel, nameof(map)))],
        };
    }
}
