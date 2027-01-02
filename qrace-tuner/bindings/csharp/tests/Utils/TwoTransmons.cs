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

namespace Qrace.Tuner.Tests.Utils;

/// <summary>A test chip on qrace-control's twin, and sessions that tune it.</summary>
internal sealed class TwoTransmons : IDisposable
{
    /// <summary>A dataset that was recorded on a real chip.</summary>
    internal static readonly string Recorded =
        Repository.GetPath("crates/tuner/tests/data/resonator_spectroscopy/20240904-151511-375");

    private readonly Qrace.Control.Twin twin;

    internal TwoTransmons()
    {
        using var chip = Qrace.Control.Chip.FromFile(GetPath("chip.toml"));
        using var wiring = Qrace.Control.Wiring.FromFile(GetPath("wiring.toml"));
        twin = Qrace.Control.Twin.Start(chip, wiring, new Qrace.Control.TwinOptions { Cluster = "cluster0" });
        Options = GetOptions(twin.ClusterAddress);
    }

    /// <summary>What a session on the twin is opened with.</summary>
    internal SessionOptions Options { get; }

    /// <summary>The path of a file of the chip.</summary>
    internal static string GetPath(string name)
    {
        return Path.Combine(Repository.GetPath("crates/tuner/tests/chips/two_transmons"), name);
    }

    /// <summary>What a session for one qubit is opened with, on a cluster at an address.</summary>
    internal static SessionOptions GetOptions(string address)
    {
        return new SessionOptions
        {
            Qubits = ["q06"],
            DeviceConfig = DeviceConfig.FromFile(GetPath("device_config.toml")),
            NodeConfig = NodeConfig.FromFile(GetPath("node_config.toml")),
            HardwareConfig = HardwareConfig.FromFile(GetPath("hardware.json")),
            Clusters = new Dictionary<string, string> { ["cluster0"] = address },
        };
    }

    /// <summary>Opens a session for one qubit.</summary>
    internal Session OpenSession()
    {
        return Session.Open(Options);
    }

    /// <summary>Opens a session for two qubits and their coupler.</summary>
    internal Session OpenCouplerSession(Limits? limits = null)
    {
        using var spiConfig = SpiConfig.FromFile(GetPath("spi_config.toml"));
        return Session.Open(Options with
        {
            Qubits = ["q06", "q07"],
            Couplers = ["q06_q07"],
            SpiConfig = spiConfig,
            SpiPort = twin.RackAddresses["spi"],
            Limits = limits,
        });
    }

    public void Dispose()
    {
        twin.Dispose();
    }
}
