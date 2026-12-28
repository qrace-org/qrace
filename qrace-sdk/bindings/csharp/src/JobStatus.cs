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

/// <summary>How far a job is.</summary>
public enum JobStatus
{
    /// <summary>It waits for its turn.</summary>
    Queued,

    /// <summary>It runs.</summary>
    Running,

    /// <summary>It ran, and what it measured can be read.</summary>
    Done,

    /// <summary>It was cancelled.</summary>
    Cancelled,

    /// <summary>It could not be run.</summary>
    Failed,
}

/// <summary>What is asked of a <see cref="JobStatus"/>.</summary>
public static class JobStatusExtensions
{
    /// <summary>Whether nothing more happens to a job of this status.</summary>
    public static bool IsFinal(this JobStatus status)
    {
        return status is JobStatus.Done or JobStatus.Cancelled or JobStatus.Failed;
    }

    internal static JobStatus ToJobStatus(this AlqJobStatus status)
    {
        return status switch
        {
            AlqJobStatus.Queued => JobStatus.Queued,
            AlqJobStatus.Running => JobStatus.Running,
            AlqJobStatus.Done => JobStatus.Done,
            AlqJobStatus.Cancelled => JobStatus.Cancelled,
            _ => JobStatus.Failed,
        };
    }
}
