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
/// A connection to a Qblox cluster, which <see cref="Dispose"/> closes. Every call waits for the cluster: a
/// program that has other work to do meanwhile gives it to <see cref="Task.Run(Action)"/>. A call from another
/// thread waits for the one before it, a <see cref="Run"/> as a whole.
/// </summary>
public sealed partial class Cluster : IDisposable
{
    private readonly QraceControlQbloxCluster handle;
    private readonly QraceControlRunControl runControl;

    /// <summary>Held by the call that has the cluster. A thread that holds it may take it again.</summary>
    private readonly object turn = new();

    private Cluster(QraceControlQbloxCluster handle)
    {
        this.handle = handle;
        runControl = QraceControlApi.QbloxGetRunControl(handle);
    }

    /// <summary>
    /// Connects to the cluster at an address: <c>192.168.0.2</c>, or with a port, <c>localhost:5025</c>.
    /// </summary>
    /// <param name="address">Where the cluster is.</param>
    /// <param name="timeout">
    /// How long to wait for the connection, and for each answer after it: 10 seconds if left out.
    /// </param>
    public static Cluster Connect(string address, TimeSpan? timeout = null)
    {
        Arguments.CheckText(address, nameof(address));
        return new Cluster(QraceControlApi.QbloxConnect(address, Arguments.CheckTimeout(timeout, nameof(timeout))));
    }

    /// <summary>Asks the cluster what it is.</summary>
    public Identity GetIdentity()
    {
        lock (turn)
        {
            var identity = QraceControlApi.QbloxGetIdentity(handle);
            return new Identity(identity.Manufacturer!, identity.Model!, identity.Serial, identity.FirmwareVersion);
        }
    }

    /// <summary>Asks the cluster for its modules, and gives them by slot.</summary>
    public IReadOnlyDictionary<int, ClusterModule> GetModules()
    {
        lock (turn)
        {
            var modules = new Dictionary<int, ClusterModule>();
            var count = QraceControlApi.QbloxGetModuleCount(handle);
            for (nuint index = 0; index < count; index++)
            {
                var module = QraceControlApi.QbloxGetModule(handle, index);
                var slot = (int)module.Slot;
                modules.Add(slot, new ClusterModule(slot, module.Model!, module.IsRf));
            }
            return modules;
        }
    }

    /// <summary>Sets the cluster up to run instructions: its settings, programs and waveforms.</summary>
    public void Prepare(ClusterInstructions instructions)
    {
        ArgumentNullException.ThrowIfNull(instructions);
        lock (turn)
        {
            QraceControlApi.QbloxPrepare(handle, instructions.Handle);
        }
    }

    /// <summary>Starts instructions the cluster is prepared for, all its sequencers together.</summary>
    public void Start(ClusterInstructions instructions)
    {
        ArgumentNullException.ThrowIfNull(instructions);
        lock (turn)
        {
            QraceControlApi.QbloxStart(handle, instructions.Handle);
        }
    }

    /// <summary>
    /// Waits until every sequencer of the instructions has stopped. One that still runs after
    /// <paramref name="timeout"/>, 10 seconds if left out, or that stopped on an error is an
    /// <see cref="ControlException"/>.
    /// </summary>
    public void WaitDone(ClusterInstructions instructions, TimeSpan? timeout = null)
    {
        ArgumentNullException.ThrowIfNull(instructions);
        var milliseconds = Arguments.CheckTimeout(timeout, nameof(timeout));
        lock (turn)
        {
            QraceControlApi.QbloxWaitDone(handle, instructions.Handle, milliseconds);
        }
    }

    /// <summary>
    /// Stops the run that another thread waits for: every sequencer of the cluster stops, and the call that waits
    /// is a <see cref="ControlException"/> of the kind <see cref="ErrorKind.Stopped"/>. The next run is not stopped.
    /// </summary>
    public void StopRun()
    {
        QraceControlApi.RunControlStop(runControl);
    }

    /// <summary>
    /// Gives what a run of the instructions measured, once it is done, by the label of the acquisition: a bit
    /// of the program, as <c>c[0]</c>.
    /// </summary>
    public IReadOnlyDictionary<string, AcquisitionResult> GetResults(ClusterInstructions instructions)
    {
        ArgumentNullException.ThrowIfNull(instructions);
        lock (turn)
        {
            using var results = QraceControlApi.QbloxGetResults(handle, instructions.Handle);
            return AcquisitionResult.ReadAll(results);
        }
    }

    /// <summary>
    /// Runs instructions from their start to their results: the four steps above, with no other call between them.
    /// <paramref name="timeout"/> is that of <see cref="WaitDone"/>.
    /// </summary>
    public IReadOnlyDictionary<string, AcquisitionResult> Run(
        ClusterInstructions instructions,
        TimeSpan? timeout = null)
    {
        // Refused before the cluster is touched, and not halfway.
        Arguments.CheckTimeout(timeout, nameof(timeout));
        lock (turn)
        {
            Prepare(instructions);
            Start(instructions);
            WaitDone(instructions, timeout);
            return GetResults(instructions);
        }
    }

    /// <summary>
    /// Closes the connection. A run that is under way on another thread fails at its next step, and what the
    /// cluster was playing by then, it plays to its end.
    /// </summary>
    public void Dispose()
    {
        handle.Dispose();
    }
}
