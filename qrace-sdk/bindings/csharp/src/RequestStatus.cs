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

/// <summary>Where a request is.</summary>
public enum RequestStatus
{
    /// <summary>Nobody has decided on it yet.</summary>
    Pending,

    /// <summary>It was granted.</summary>
    Granted,

    /// <summary>It was declined.</summary>
    Declined,

    /// <summary>The one who asked took it back.</summary>
    Withdrawn,
}

internal static class RequestStatusExtensions
{
    internal static RequestStatus ToRequestStatus(this QraceRequestStatus status)
    {
        return status switch
        {
            QraceRequestStatus.Pending => RequestStatus.Pending,
            QraceRequestStatus.Granted => RequestStatus.Granted,
            QraceRequestStatus.Declined => RequestStatus.Declined,
            _ => RequestStatus.Withdrawn,
        };
    }
}
