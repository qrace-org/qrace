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

/// <summary>What a user asked a cloud for, and what became of it.</summary>
public sealed record Request
{
    /// <summary>What the cloud knows it by.</summary>
    public required string Id { get; init; }

    /// <summary>
    /// What it asks for, as the cloud names it: <c>time</c>, <c>new-project</c>, <c>pulses</c> or
    /// <c>membership</c>.
    /// </summary>
    public required string Kind { get; init; }

    /// <summary>The name of the project it is about.</summary>
    public required string ProjectName { get; init; }

    /// <summary>The seconds that it asks for, or 0 if it is for something else.</summary>
    public required double QpuSeconds { get; init; }

    /// <summary>Why, as its user said.</summary>
    public required string Reason { get; init; }

    /// <summary>Where it is.</summary>
    public required RequestStatus Status { get; init; }

    /// <summary>What the one who decided had to say, or an empty text.</summary>
    public required string Answer { get; init; }

    /// <summary>The seconds that it was granted, or 0.</summary>
    public required double GrantedQpuSeconds { get; init; }

    /// <summary>When it was made, in UTC.</summary>
    public required DateTimeOffset CreatedAt { get; init; }

    /// <summary>Copies requests out of the library, and frees what it has for them.</summary>
    internal static IReadOnlyList<Request> ReadAll(QraceRequests handle)
    {
        using var list = handle;
        var requests = new List<Request>();
        var count = QraceApi.RequestsGetCount(list);
        for (nuint index = 0; index < count; index++)
        {
            requests.Add(Read(QraceApi.RequestsGetRequest(list, index)));
        }
        return requests;
    }

    private static Request Read(QraceRequest found)
    {
        return new Request
        {
            Id = found.Id ?? "",
            Kind = found.Kind ?? "",
            ProjectName = found.ProjectName ?? "",
            QpuSeconds = found.QpuSeconds,
            Reason = found.Reason ?? "",
            Status = found.Status.ToRequestStatus(),
            Answer = found.Answer ?? "",
            GrantedQpuSeconds = found.GrantedQpuSeconds,
            CreatedAt = UnixTime.Read(found.CreatedAt),
        };
    }
}
