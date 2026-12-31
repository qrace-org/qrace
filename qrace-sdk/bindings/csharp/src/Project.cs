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

/// <summary>A group of users with time on the backends of a cloud.</summary>
public sealed record Project
{
    /// <summary>What the cloud knows it by.</summary>
    public required string Id { get; init; }

    /// <summary>What its users call it.</summary>
    public required string Name { get; init; }

    /// <summary>What it is for, or an empty text.</summary>
    public required string Description { get; init; }

    /// <summary>Whether it is the one that a user has to themselves.</summary>
    public required bool IsPersonal { get; init; }

    /// <summary>Whether it may run jobs.</summary>
    public required bool IsActive { get; init; }

    /// <summary>Whether its jobs may have pulses of their own.</summary>
    public required bool IsPulseAllowed { get; init; }

    /// <summary>The seconds left on the backends, which its last job may have made negative.</summary>
    public required double QpuSeconds { get; init; }

    /// <summary>Copies projects out of the library, and frees what it has for them.</summary>
    internal static IReadOnlyList<Project> ReadAll(QraceProjects handle)
    {
        using var list = handle;
        var projects = new List<Project>();
        var count = QraceApi.ProjectsGetCount(list);
        for (nuint index = 0; index < count; index++)
        {
            var found = QraceApi.ProjectsGetProject(list, index);
            projects.Add(new Project
            {
                Id = found.Id ?? "",
                Name = found.Name ?? "",
                Description = found.Description ?? "",
                IsPersonal = found.IsPersonal,
                IsActive = found.IsActive,
                IsPulseAllowed = found.IsPulseAllowed,
                QpuSeconds = found.QpuSeconds,
            });
        }
        return projects;
    }
}
