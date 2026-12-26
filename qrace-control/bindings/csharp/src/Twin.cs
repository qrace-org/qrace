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
    }

    /// <summary>Where the cluster listens, for <see cref="Cluster.Connect"/>.</summary>
    public string ClusterAddress { get; }

    /// <summary>Where each SPI rack listens, by its name.</summary>
    public IReadOnlyDictionary<string, string> RackAddresses { get; }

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
        var port = options.Port ?? 0;
        if (port is < 0 or > ushort.MaxValue)
        {
            throw new ArgumentOutOfRangeException(nameof(options), port, "A port is a number from 0 to 65535.");
        }
        var cluster = options.Cluster is null ? null : Arguments.CheckText(options.Cluster, nameof(options.Cluster));
        return new RfqTwinOptions
        {
            Cluster = cluster,
            Port = (ushort)port,
            Seed = options.Seed,
            Modules = [.. (options.Modules ?? new Dictionary<int, ModuleType>()).Select(WriteModule)],
        };
    }

    private static RfqTwinModule WriteModule(KeyValuePair<int, ModuleType> module)
    {
        return new RfqTwinModule
        {
            Slot = Arguments.CheckCount(module.Key, nameof(TwinOptions.Modules)),
            ModuleType = (RfqTwinModuleType)module.Value,
        };
    }
}
