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

/// <summary>A program as instructions, for every cluster it runs on.</summary>
public sealed class CompiledInstructions : IDisposable
{
    internal CompiledInstructions(QraceControlCompiledInstructions compiled)
    {
        Clusters = ReadClusters(compiled);
        Generic = ReadGeneric(compiled);
    }

    /// <summary>The instructions of each cluster, by its name in the hardware configuration.</summary>
    public IReadOnlyDictionary<string, ClusterInstructions> Clusters { get; }

    /// <summary>
    /// What to set the local oscillators outside the clusters to, by name: <c>lo0.frequency</c>, in hertz,
    /// or <c>lo0.power</c>.
    /// </summary>
    public IReadOnlyDictionary<string, double> Generic { get; }

    /// <summary>Gives the memory of the instructions of every cluster back now.</summary>
    public void Dispose()
    {
        foreach (var instructions in Clusters.Values)
        {
            instructions.Dispose();
        }
    }

    private static Dictionary<string, ClusterInstructions> ReadClusters(QraceControlCompiledInstructions compiled)
    {
        var clusters = new Dictionary<string, ClusterInstructions>();
        var count = QraceControlApi.CompiledInstructionsGetNameCount(compiled);
        for (nuint index = 0; index < count; index++)
        {
            var name = QraceControlApi.CompiledInstructionsGetName(compiled, index)!;
            clusters.Add(name, new ClusterInstructions(QraceControlApi.CompiledInstructionsGetCluster(compiled, name)));
        }
        return clusters;
    }

    private static Dictionary<string, double> ReadGeneric(QraceControlCompiledInstructions compiled)
    {
        var settings = new Dictionary<string, double>();
        var count = QraceControlApi.CompiledInstructionsGetGenericCount(compiled);
        for (nuint index = 0; index < count; index++)
        {
            var setting = QraceControlApi.CompiledInstructionsGetGeneric(compiled, index);
            settings.Add(setting.Name!, setting.Value);
        }
        return settings;
    }
}
