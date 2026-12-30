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

using System.Diagnostics;
using Qrace.Generated;

namespace Qrace;

/// <summary>Circuits that were sent to a backend.</summary>
public sealed class Job : IDisposable
{
    // How long the library waits at a time. A cancellation is heeded only in between.
    private static readonly TimeSpan Slice = TimeSpan.FromSeconds(1);

    private readonly QraceJob handle;

    internal Job(QraceJob handle)
    {
        this.handle = handle;
        JobId = QraceApi.JobGetId(handle) ?? "";
    }

    /// <summary>The id that the server knows the job by, to find it again with <see cref="Provider.Job"/>.</summary>
    public string JobId { get; }

    private QraceJob Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>Asks the server how far the job is.</summary>
    public JobStatus Status()
    {
        return QraceApi.JobGetStatus(Handle).ToJobStatus();
    }

    /// <summary>Waits until the job has ended, or for a time if one is given, and gives how far it is then.</summary>
    /// <param name="timeout">The most time to wait: as long as the job takes if left out.</param>
    /// <param name="cancellationToken">Cuts the wait short, within about a second. The job goes on.</param>
    public JobStatus Wait(TimeSpan? timeout = null, CancellationToken cancellationToken = default)
    {
        if (timeout is TimeSpan limit)
        {
            ArgumentOutOfRangeException.ThrowIfLessThan(limit, TimeSpan.Zero, nameof(timeout));
        }
        var waited = Stopwatch.StartNew();
        while (true)
        {
            cancellationToken.ThrowIfCancellationRequested();
            var status = QraceApi.JobWait(Handle, GetNextSlice(timeout, waited.Elapsed).TotalSeconds).ToJobStatus();
            if (status.IsFinal() || waited.Elapsed >= timeout)
            {
                return status;
            }
        }
    }

    /// <summary>
    /// Waits until the job has ended, and gives what its circuits measured. A job that failed or was
    /// cancelled throws an <see cref="QraceException"/> that says why.
    /// </summary>
    /// <param name="cancellationToken">Cuts the wait short, within about a second. The job goes on.</param>
    public JobResult Result(CancellationToken cancellationToken = default)
    {
        // Let us not be weary in doing good, for we will reap in due season, if we don't give up.
        // (Galatians 6:9)
        Wait(null, cancellationToken);
        return new JobResult(QraceApi.JobGetResult(Handle));
    }

    /// <summary>
    /// Waits until the job has ended, and gets all that it measured: also of bits, the points behind them. A job
    /// that a frontend knows gives it only to the program that sent it.
    /// </summary>
    /// <param name="cancellationToken">Cuts the wait short, within about a second. The job goes on.</param>
    public JobData Data(CancellationToken cancellationToken = default)
    {
        Wait(null, cancellationToken);
        return new JobData(QraceApi.JobGetData(Handle));
    }

    /// <summary>
    /// Waits until the job has ended, and saves all that it measured to a <c>.npz</c> file.
    /// <see cref="JobData.Read"/> reads the file, and so does numpy.
    /// </summary>
    /// <param name="path">Where the file is written, over any file there.</param>
    /// <param name="cancellationToken">Cuts the wait short, within about a second. The job goes on.</param>
    public void SaveData(string path, CancellationToken cancellationToken = default)
    {
        var checkedPath = Arguments.CheckText(path, nameof(path));
        Wait(null, cancellationToken);
        QraceApi.JobSaveData(Handle, checkedPath);
    }

    /// <summary>Asks the backend to cancel the job. At a frontend, only the program that sent a job can.</summary>
    public void Cancel()
    {
        QraceApi.JobCancel(Handle);
    }

    /// <summary>Gives the memory of the job back now. The job itself goes on.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    /// <summary>How long the library waits next, of a wait that has taken <paramref name="waited"/>.</summary>
    private static TimeSpan GetNextSlice(TimeSpan? timeout, TimeSpan waited)
    {
        if (timeout - waited is not TimeSpan left || left >= Slice)
        {
            return Slice;
        }
        return left > TimeSpan.Zero ? left : TimeSpan.Zero;
    }
}
