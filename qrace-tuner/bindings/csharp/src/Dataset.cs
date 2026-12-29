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

using System.Text.Json;
using QraceTuner.Generated;

namespace Qrace.Tuner;

/// <summary>What a node measured.</summary>
/// <param name="Axes">What it stepped through, by name.</param>
/// <param name="Variables">What it measured over those, by name.</param>
/// <param name="Attributes">What it was run with, by name.</param>
public sealed record Dataset(
    IReadOnlyDictionary<string, Axis> Axes,
    IReadOnlyDictionary<string, Variable> Variables,
    IReadOnlyDictionary<string, JsonElement> Attributes)
{
    /// <summary>Copies a dataset out of the library.</summary>
    internal static Dataset Copy(QraceTunerDataset handle)
    {
        var axes = CopyAxes(handle);
        var attributes = ReadAttributes(QraceTunerApi.DatasetGetAttributes(handle));
        return new Dataset(axes, CopyVariables(handle, axes), attributes);
    }

    private static Dictionary<string, Axis> CopyAxes(QraceTunerDataset handle)
    {
        var axes = new Dictionary<string, Axis>();
        var count = QraceTunerApi.DatasetGetAxisCount(handle);
        for (nuint index = 0; index < count; index++)
        {
            var axis = QraceTunerApi.DatasetGetAxis(handle, index);
            axes.Add(axis.Name!, new Axis(axis.Values, ReadAttributes(axis.Attributes)));
        }
        return axes;
    }

    private static Dictionary<string, Variable> CopyVariables(QraceTunerDataset handle, Dictionary<string, Axis> axes)
    {
        var variables = new Dictionary<string, Variable>();
        var count = QraceTunerApi.DatasetGetVariableCount(handle);
        for (nuint index = 0; index < count; index++)
        {
            var variable = QraceTunerApi.DatasetGetVariable(handle, index);
            int[] shape = [.. variable.Axes.Select(axis => axes[axis!].Values.Count)];
            variables.Add(variable.Name!, Variable.Copy(variable, shape, ReadAttributes(variable.Attributes)));
        }
        return variables;
    }

    private static Dictionary<string, JsonElement> ReadAttributes(string? json)
    {
        return JsonSerializer.Deserialize<Dictionary<string, JsonElement>>(json!)!;
    }
}
