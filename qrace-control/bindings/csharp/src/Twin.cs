// This code is part of rfqontrol.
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

using RfqontrolTwin.Generated;

namespace Rfqontrol;

/// <summary>
/// A chip behind an emulated cluster and SPI racks, to run programs on without hardware. Its instruments are
/// connected to as real ones are. <see cref="Dispose"/> stops it, and so does .NET once nothing holds it any
/// more: keep it for as long as clusters connect to it.
/// </summary>
public sealed class Twin : IDisposable
{
    private readonly RfqTwin handle;

    private Twin(RfqTwin handle)
    {
        this.handle = handle;
        var addresses = RfqTwinApi.GetAddresses(handle);
        ClusterAddress = addresses.Cluster!;
        RackAddresses = addresses.Racks.ToDictionary(rack => rack.Name!, rack => rack.Address!);
        OtherClusterAddresses = addresses.OtherClusters.ToDictionary(
            cluster => cluster.Name!, cluster => cluster.Address!);
    }

    /// <summary>Where the cluster listens, for <see cref="Cluster.Connect"/>.</summary>
    public string ClusterAddress { get; }

    /// <summary>Where each SPI rack listens, by its name.</summary>
    public IReadOnlyDictionary<string, string> RackAddresses { get; }

    /// <summary>Where each further cluster listens, by its name.</summary>
    public IReadOnlyDictionary<string, string> OtherClusterAddresses { get; }

    /// <summary>Starts a chip behind the instruments that the wiring names.</summary>
    public static Twin Start(Chip chip, Wiring wiring, TwinOptions? options = null)
    {
        ArgumentNullException.ThrowIfNull(chip);
        ArgumentNullException.ThrowIfNull(wiring);
        return new Twin(RfqTwinApi.Start(chip.Handle, wiring.Handle, WriteOptions(options ?? new TwinOptions())));
    }

    /// <summary>Stops the twin: its instruments take no more connections.</summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    private static RfqTwinOptions WriteOptions(TwinOptions options)
    {
        var cluster = options.Cluster is null ? null : Arguments.CheckText(options.Cluster, nameof(options.Cluster));
        var others = options.OtherClusters ?? new Dictionary<string, OtherCluster>();
        return new RfqTwinOptions
        {
            Cluster = cluster,
            Port = CheckPort(options.Port),
            Seed = options.Seed,
            Modules = WriteModules(options.Modules),
            Idn = options.Idn is null ? null : Arguments.CheckText(options.Idn, nameof(options.Idn)),
            OtherClusters = [.. others.Select(other => new RfqTwinCluster
            {
                Name = Arguments.CheckText(other.Key, nameof(options.OtherClusters)),
                Port = CheckPort(other.Value.Port),
                Modules = WriteModules(other.Value.Modules),
            })],
        };
    }

    private static ushort CheckPort(int? port)
    {
        if (port is < 0 or > ushort.MaxValue)
        {
            throw new ArgumentOutOfRangeException(nameof(port), port, "A port is a number from 0 to 65535.");
        }
        return (ushort)(port ?? 0);
    }

    private static RfqTwinModule[] WriteModules(IReadOnlyDictionary<int, ModuleType>? modules)
    {
        return [.. (modules ?? new Dictionary<int, ModuleType>()).Select(module => new RfqTwinModule
        {
            Slot = Arguments.CheckCount(module.Key, nameof(TwinOptions.Modules)),
            ModuleType = (RfqTwinModuleType)module.Value,
        })];
    }
}
