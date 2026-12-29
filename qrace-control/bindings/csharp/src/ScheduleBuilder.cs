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

/// <summary>Builds a schedule, operation by operation.</summary>
public sealed class ScheduleBuilder : IDisposable
{
    private readonly QraceControlScheduleBuilder handle;

    /// <summary>Starts an empty schedule.</summary>
    /// <param name="name">Its name.</param>
    /// <param name="repetitions">How many times it is run.</param>
    /// <param name="clocks">The frequency of each clock that the device does not have, in hertz.</param>
    /// <param name="duration">How long one repetition lasts at least, in seconds.</param>
    public ScheduleBuilder(
        string name = "",
        int repetitions = 1,
        IReadOnlyDictionary<string, double>? clocks = null,
        double? duration = null)
    {
        var count = Arguments.CheckCount(repetitions, nameof(repetitions));
        handle = QraceControlApi.ScheduleBuilderNew(Arguments.CheckText(name, nameof(name)), count);
        foreach (var (clock, frequency) in clocks ?? new Dictionary<string, double>())
        {
            QraceControlApi.ScheduleBuilderSetClock(handle, Arguments.CheckText(clock, nameof(clocks)), frequency);
        }
        if (duration is double seconds)
        {
            QraceControlApi.ScheduleBuilderSetDuration(handle, seconds);
        }
    }

    /// <summary>Places an operation, after the one before it if the placement says nothing else.</summary>
    public ScheduleBuilder Add(Operation operation, Placement? placement = null)
    {
        ArgumentNullException.ThrowIfNull(operation);
        var constraints = placement?.TimingConstraints.Select(Write) ?? [];
        QraceControlApi.ScheduleBuilderAdd(handle, operation.Handle, Write(placement ?? new Placement()), [.. constraints]);
        return this;
    }

    /// <summary>Gives the schedule of what was added. It fails if a label it refers to is not there.</summary>
    public Schedule Build()
    {
        return new Schedule(QraceControlApi.ScheduleBuilderBuild(handle));
    }

    /// <summary>Gives the memory of the builder back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    private static QraceControlPlacement Write(Placement placement)
    {
        return new QraceControlPlacement
        {
            Label = CheckName(placement.Label),
            RelTime = placement.RelTime,
            RefOp = CheckName(placement.RefOp),
            RefPt = (uint)(placement.RefPt ?? 0),
            RefPtNew = (uint)(placement.RefPtNew ?? 0),
        };
    }

    private static QraceControlTimingConstraint Write(TimingConstraint constraint)
    {
        return new QraceControlTimingConstraint
        {
            RelTime = constraint.RelTime,
            RefSchedulable = CheckName(constraint.RefSchedulable),
            RefPt = (uint)(constraint.RefPt ?? 0),
            RefPtNew = (uint)(constraint.RefPtNew ?? 0),
        };
    }

    private static string? CheckName(string? name)
    {
        return name is null ? null : Arguments.CheckText(name, nameof(name));
    }
}
