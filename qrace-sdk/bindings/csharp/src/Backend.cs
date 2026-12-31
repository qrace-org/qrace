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

using Qrace.Generated;

namespace Qrace;

/// <summary>
/// A quantum computer, or a simulator of one, as the server said it was when it was asked for it.
/// </summary>
public sealed class Backend : IDisposable
{
    private readonly QraceBackend handle;

    internal Backend(QraceBackend handle)
    {
        this.handle = handle;
        var info = QraceApi.BackendGetInfo(handle);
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

    private QraceBackend Handle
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
        return new Target(QraceApi.BackendGetTarget(Handle));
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
        return new Job(QraceApi.BackendRun(Handle, copies, handleOfOptions));
    }

    /// <summary>Asks the cloud what the backend allows in a booking.</summary>
    public BookingRules BookingRules()
    {
        return Qrace.BookingRules.Read(QraceApi.BackendGetBookingRules(Handle));
    }

    /// <summary>
    /// Asks the cloud for the bookings of the backend that have not ended, by when they start.
    /// </summary>
    public IReadOnlyList<Booking> Bookings()
    {
        return Booking.ReadAll(QraceApi.BackendGetBookings(Handle));
    }

    /// <summary>
    /// Asks the cloud for those of the <see cref="Bookings"/> that are the token's user's own.
    /// </summary>
    public IReadOnlyList<Booking> MyBookings()
    {
        return Booking.ReadAll(QraceApi.BackendGetMyBookings(Handle));
    }

    /// <summary>
    /// Books the backend, and gives the id of the booking. Meanwhile it runs only the jobs of the token's user.
    /// The token must be for no project.
    /// </summary>
    public string CreateBooking(DateTimeOffset startsAt, DateTimeOffset endsAt)
    {
        var bookingId = QraceApi.BackendCreateBooking(Handle, UnixTime.GetSeconds(startsAt), UnixTime.GetSeconds(endsAt));
        return bookingId ?? "";
    }

    /// <summary>
    /// Moves a booking that has not started to other times. One that cannot be moved there stays as it is. The
    /// token must be for no project.
    /// </summary>
    public void ChangeBooking(string bookingId, DateTimeOffset startsAt, DateTimeOffset endsAt)
    {
        var checkedId = Arguments.CheckText(bookingId, nameof(bookingId));
        QraceApi.BackendChangeBooking(Handle, checkedId, UnixTime.GetSeconds(startsAt), UnixTime.GetSeconds(endsAt));
    }

    /// <summary>Cancels a booking that has not started. The token must be for no project.</summary>
    public void CancelBooking(string bookingId)
    {
        QraceApi.BackendCancelBooking(Handle, Arguments.CheckText(bookingId, nameof(bookingId)));
    }

    /// <summary>Gives the memory of the backend back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    /// <summary>Copies circuits into the library, for the caller to dispose of.</summary>
    private static QraceCircuits CopyCircuits(IEnumerable<QuantumCircuit> circuits)
    {
        ArgumentNullException.ThrowIfNull(circuits);
        var copies = QraceApi.CircuitsNew();
        foreach (var circuit in circuits)
        {
            ArgumentNullException.ThrowIfNull(circuit, nameof(circuits));
            QraceApi.CircuitsAdd(copies, circuit.Handle);
        }
        return copies;
    }

    /// <summary>Copies options into the library, for the caller to dispose of.</summary>
    private static QraceRunOptions WriteOptions(RunOptions options)
    {
        var handle = QraceApi.RunOptionsNew();
        if (options.Shots is long shots)
        {
            ArgumentOutOfRangeException.ThrowIfNegative(shots, nameof(options.Shots));
            QraceApi.RunOptionsSetShots(handle, (ulong)shots);
        }
        if (options.MeasLevel is MeasLevel measLevel)
        {
            QraceApi.RunOptionsSetMeasLevel(handle, measLevel.ToNative());
        }
        if (options.MeasReturn is MeasReturnType measReturn)
        {
            QraceApi.RunOptionsSetMeasReturn(handle, measReturn.ToNative());
        }
        if (options.ProjectId is string projectId)
        {
            QraceApi.RunOptionsSetProjectId(handle, Arguments.CheckText(projectId, nameof(options.ProjectId)));
        }
        return handle;
    }
}
