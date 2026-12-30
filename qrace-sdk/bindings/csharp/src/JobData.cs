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

using System.Numerics;
using Qrace.Generated;

namespace Qrace;

/// <summary>
/// All that a job measured, whatever its level: the points of each measurement, or the signal itself. Its memory
/// is given back when it is disposed of, or some time after nothing uses it any more.
/// </summary>
public sealed class JobData : IDisposable
{
    private readonly QraceJobData handle;
    private readonly int measurementCount;

    internal JobData(QraceJobData handle)
    {
        this.handle = handle;
        var info = QraceApi.JobDataGetInfo(handle);
        JobId = info.JobId ?? "";
        MeasLevel = info.MeasLevel.ToMeasLevel();
        MeasReturn = info.MeasReturn.ToMeasReturnType();
        Shots = (long)info.Shots;
        measurementCount = (int)info.MeasurementCount;
    }

    /// <summary>The id of the job.</summary>
    public string JobId { get; }

    /// <summary>How far the backend was asked to work out what it measured.</summary>
    public MeasLevel MeasLevel { get; }

    /// <summary>Whether there is a point for each shot or only their mean.</summary>
    public MeasReturnType MeasReturn { get; }

    /// <summary>How many times each circuit was run.</summary>
    public long Shots { get; }

    private QraceJobData Handle
    {
        get
        {
            ObjectDisposedException.ThrowIf(handle.IsClosed, this);
            return handle;
        }
    }

    /// <summary>Reads a file that <see cref="Job.SaveData"/> wrote.</summary>
    public static JobData Read(string path)
    {
        return new JobData(QraceApi.JobDataRead(Arguments.CheckText(path, nameof(path))));
    }

    /// <summary>
    /// Gives the measurements of the first circuit in the order they were made, then those of the second.
    /// </summary>
    public IReadOnlyList<Measurement> Measurements()
    {
        var measurements = new Measurement[measurementCount];
        for (var index = 0; index < measurementCount; index++)
        {
            measurements[index] = new Measurement(this, index, QraceApi.JobDataGetMeasurement(Handle, (nuint)index));
        }
        return measurements;
    }

    /// <summary>Gives the memory of the data back now.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    /// <summary>Reads the points of the measurement at an index, from 0.</summary>
    internal Complex[] ReadPoints(int measurement)
    {
        return QraceApi.JobDataGetPoints(Handle, (nuint)measurement).ToComplex();
    }
}
