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

using Alqontrol.Generated;

namespace Alqontrol;

/// <summary>
/// A quantum computer, or a simulator of one, as the server said it was when it was asked for it.
/// </summary>
public sealed class Backend : IDisposable
{
    private readonly AlqBackend handle;

    internal Backend(AlqBackend handle)
    {
        this.handle = handle;
        var info = AlqApi.BackendGetInfo(handle);
        Name = info.Name ?? "";
        Version = info.Version ?? "";
        Description = info.Description ?? "";
        NumQubits = (int)info.NumQubits;
        IsOnline = info.IsOnline;
        IsSimulator = info.IsSimulator;
    }

    /// <summary>What the server knows it by.</summary>
    public string Name { get; }

    /// <summary>The version of what runs it.</summary>
    public string Version { get; }

    /// <summary>What its owners say of it, or an empty text.</summary>
    public string Description { get; }

    /// <summary>How many qubits it has.</summary>
    public int NumQubits { get; }

    /// <summary>Whether it takes jobs.</summary>
    public bool IsOnline { get; }

    /// <summary>Whether it simulates a quantum computer.</summary>
    public bool IsSimulator { get; }

    private AlqBackend Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>
    /// Asks the server for its gates and which qubits it couples, to <see cref="Transpiler.Transpile"/> a
    /// circuit to before it is run.
    /// </summary>
    public Target Target()
    {
        return new Target(AlqApi.BackendGetTarget(Handle));
    }

    /// <summary>Sends a circuit to be run, and gives the job without waiting for it.</summary>
    /// <param name="circuit">What is run: see the other <c>Run</c>.</param>
    /// <param name="options">How it is run.</param>
    public Job Run(QuantumCircuit circuit, RunOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(circuit);
        return Run([circuit], options);
    }

    /// <summary>Sends circuits to be run, as one job, and gives the job without waiting for it.</summary>
    /// <param name="circuits">
    /// What is run. Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that
    /// it does not couple: a circuit of several qubits is best transpiled to <see cref="Target"/> first.
    /// </param>
    /// <param name="options">How they are run.</param>
    public Job Run(IEnumerable<QuantumCircuit> circuits, RunOptions? options = null)
    {
        using var copies = CopyCircuits(circuits);
        using var handleOfOptions = WriteOptions(options ?? new RunOptions());
        return new Job(AlqApi.BackendRun(Handle, copies, handleOfOptions));
    }

    /// <summary>Gives the memory of the backend back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    /// <summary>Copies circuits into the library, for the caller to dispose of.</summary>
    private static AlqCircuits CopyCircuits(IEnumerable<QuantumCircuit> circuits)
    {
        ArgumentNullException.ThrowIfNull(circuits);
        var copies = AlqApi.CircuitsNew();
        foreach (var circuit in circuits)
        {
            ArgumentNullException.ThrowIfNull(circuit, nameof(circuits));
            AlqApi.CircuitsAdd(copies, circuit.Handle);
        }
        return copies;
    }

    /// <summary>Copies options into the library, for the caller to dispose of.</summary>
    private static AlqRunOptions WriteOptions(RunOptions options)
    {
        var handle = AlqApi.RunOptionsNew();
        if (options.Shots is long shots)
        {
            ArgumentOutOfRangeException.ThrowIfNegative(shots, nameof(options.Shots));
            AlqApi.RunOptionsSetShots(handle, (ulong)shots);
        }
        return handle;
    }
}
