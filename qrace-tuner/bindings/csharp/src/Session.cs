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

using QraceTuner.Generated;

namespace Qrace.Tuner;

/// <summary>
/// A calibration session: what is known of the chip, and the connections to its instruments, which
/// <see cref="Dispose"/> closes.
/// </summary>
/// <remarks>
/// Its calls return once they are done, which may take hours. Threads may share it: a call waits for the one before
/// it. While a tune runs, any other than <see cref="Stop"/> and <see cref="Dispose"/> is refused.
/// </remarks>
public sealed class Session : IDisposable
{
    private readonly QraceTunerSession handle;

    private Session(QraceTunerSession handle)
    {
        this.handle = handle;
    }

    /// <summary>The handle, unless the session is closed.</summary>
    private QraceTunerSession OpenHandle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>Connects to each cluster, and to the SPI rack if there are couplers.</summary>
    public static Session Open(SessionOptions options)
    {
        ArgumentNullException.ThrowIfNull(options);
        using var config = options.Write();
        return new Session(QraceTunerApi.Open(config));
    }

    /// <summary>
    /// Runs a node and those it depends on, for each qubit or coupler that is not calibrated for them yet.
    /// </summary>
    /// <param name="target">The node.</param>
    /// <param name="onProgress">
    /// Is told as each node starts and as it ends. What it throws stops the tune, and is thrown on once the node in
    /// hand has run, which a node is as soon as its start is told.
    /// </param>
    /// <returns>The run of each node that ran, in order.</returns>
    public IReadOnlyList<NodeRun> Tune(string target, Action<Progress>? onProgress = null)
    {
        using var tune = QraceTunerApi.StartTune(OpenHandle, Arguments.CheckText(target, nameof(target)));
        var runs = GoThrough(tune, onProgress);
        GC.KeepAlive(this);
        return runs;
    }

    /// <summary>
    /// Runs nodes in the order given, for every qubit or coupler, whatever they depend on. One that fails a node is
    /// not run for the nodes after it.
    /// </summary>
    /// <param name="nodes">The nodes.</param>
    /// <param name="onProgress">
    /// Is told as each node starts and as it ends. What it throws stops the tune, and is thrown on once the node in
    /// hand has run, which a node is as soon as its start is told.
    /// </param>
    /// <returns>The run of each node that ran, in order.</returns>
    public IReadOnlyList<NodeRun> RunNodes(IEnumerable<string> nodes, Action<Progress>? onProgress = null)
    {
        using var tune = QraceTunerApi.StartNodes(OpenHandle, Arguments.CheckTexts(nodes, nameof(nodes)));
        var runs = GoThrough(tune, onProgress);
        GC.KeepAlive(this);
        return runs;
    }

    /// <summary>Runs one node for every qubit, or every coupler, calibrated or not.</summary>
    public NodeRun RunNode(string node)
    {
        using var run = QraceTunerApi.RunNode(OpenHandle, Arguments.CheckText(node, nameof(node)));
        return NodeRun.Copy(run);
    }

    /// <summary>
    /// Asks a tune to stop before its next node, and a node of couplers, of a tune or of <see cref="RunNode"/>,
    /// before its next current. The call that runs it then throws an exception of the kind
    /// <see cref="ErrorKind.Stopped"/>. While nothing runs, it does nothing.
    /// </summary>
    public void Stop()
    {
        QraceTunerApi.Stop(OpenHandle);
    }

    /// <summary>Gives what is known of the chip, which a later session may start from.</summary>
    public DeviceState GetDeviceState()
    {
        return new DeviceState(QraceTunerApi.GetDeviceState(OpenHandle));
    }

    /// <summary>
    /// Gives the chip as calibrated, as OpenPulse: a program that includes it as <c>device.inc</c> runs the
    /// calibrated gates through qrace-control.
    /// </summary>
    public string GetDeviceFile()
    {
        return QraceTunerApi.GetDeviceFile(OpenHandle)!;
    }

    /// <summary>Closes the connections. A tune is stopped, and they close as it ends.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    /// <summary>
    /// Goes through a tune, which is over when this returns or throws. The caller keeps the session alive: .NET closes
    /// one that nothing holds any more, which would stop its tune.
    /// </summary>
    private static List<NodeRun> GoThrough(QraceTunerTune tune, Action<Progress>? onProgress)
    {
        var runs = new List<NodeRun>();
        try
        {
            while (QraceTunerApi.TuneAdvance(tune))
            {
                var progress = Progress.Copy(tune);
                if (progress.Run is not null)
                {
                    runs.Add(progress.Run);
                }
                onProgress?.Invoke(progress);
            }
        }
        finally
        {
            QraceTunerApi.TuneEnd(tune);
        }
        return runs;
    }
}
