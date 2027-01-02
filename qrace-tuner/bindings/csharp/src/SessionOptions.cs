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

using QraceTuner.Generated;

namespace Qrace.Tuner;

/// <summary>What a session is opened with.</summary>
public sealed record SessionOptions
{
    /// <summary>The qubits to tune. The device file numbers them from 0 in this order.</summary>
    public required IReadOnlyList<string> Qubits { get; init; }

    /// <summary>What is known of the chip.</summary>
    public required DeviceConfig DeviceConfig { get; init; }

    /// <summary>What the clusters are wired to.</summary>
    public required HardwareConfig HardwareConfig { get; init; }

    /// <summary>The address of each cluster, by its name in the hardware configuration.</summary>
    public required IReadOnlyDictionary<string, string> Clusters { get; init; }

    /// <summary>How each node is run, where its defaults do not do.</summary>
    public NodeConfig? NodeConfig { get; init; }

    /// <summary>
    /// The couplers to tune, each of two of the qubits. They need <see cref="SpiConfig"/> and <see cref="SpiPort"/>.
    /// </summary>
    public IReadOnlyList<string> Couplers { get; init; } = [];

    /// <summary>The DAC that biases each coupler.</summary>
    public SpiConfig? SpiConfig { get; init; }

    /// <summary>The port of the SPI rack: a serial port, or <c>socket://HOST:PORT</c>.</summary>
    public string? SpiPort { get; init; }

    /// <summary>What an earlier session found, to start from.</summary>
    public DeviceState? Start { get; init; }

    /// <summary>The folder to write what is measured and found to. Nothing is written without one.</summary>
    public string? Output { get; init; }

    /// <summary>
    /// How long a cluster may take to answer, and to run a program beyond how long it plays: a minute if left out.
    /// </summary>
    public TimeSpan? Timeout { get; init; }

    /// <summary>The nodes that each node named here runs after, in place of its own.</summary>
    public IReadOnlyDictionary<string, IReadOnlyList<string>> DependsOn { get; init; } =
        new Dictionary<string, IReadOnlyList<string>>();

    /// <summary>How far the session may go. Nothing is held back without them.</summary>
    public Limits? Limits { get; init; }

    /// <summary>Gives the options as the library takes them.</summary>
    internal QraceTunerSessionConfig Write()
    {
        ArgumentNullException.ThrowIfNull(DeviceConfig);
        ArgumentNullException.ThrowIfNull(HardwareConfig);
        var qubits = Arguments.CheckTexts(Qubits, nameof(Qubits));
        var config = QraceTunerApi.SessionConfigNew(qubits, DeviceConfig.Handle, HardwareConfig.Handle);
        AddClusters(config);
        SetCouplers(config);
        SetNodes(config);
        QraceTunerApi.SessionConfigSetTimeout(config, Arguments.CheckTimeout(Timeout, nameof(Timeout)));
        if (Start is not null)
        {
            QraceTunerApi.SessionConfigSetStart(config, Start.Handle);
        }
        if (Output is not null)
        {
            QraceTunerApi.SessionConfigSetOutput(config, Arguments.CheckText(Output, nameof(Output)));
        }
        if (Limits is not null)
        {
            QraceTunerApi.SessionConfigSetLimits(config, Limits.Handle);
        }
        return config;
    }

    private void AddClusters(QraceTunerSessionConfig config)
    {
        ArgumentNullException.ThrowIfNull(Clusters);
        foreach (var (name, address) in Clusters)
        {
            Arguments.CheckText(name, nameof(Clusters));
            QraceTunerApi.SessionConfigAddCluster(config, name, Arguments.CheckText(address, nameof(Clusters)));
        }
    }

    private void SetCouplers(QraceTunerSessionConfig config)
    {
        QraceTunerApi.SessionConfigSetCouplers(config, Arguments.CheckTexts(Couplers, nameof(Couplers)));
        if (SpiConfig is null != SpiPort is null)
        {
            var missing = SpiPort is null ? nameof(SpiPort) : nameof(SpiConfig);
            throw new ArgumentException("SpiConfig needs the SpiPort of its rack, and SpiPort its SpiConfig.", missing);
        }
        if (SpiConfig is not null)
        {
            QraceTunerApi.SessionConfigSetSpi(config, SpiConfig.Handle, Arguments.CheckText(SpiPort!, nameof(SpiPort)));
        }
    }

    private void SetNodes(QraceTunerSessionConfig config)
    {
        if (NodeConfig is not null)
        {
            QraceTunerApi.SessionConfigSetNodeConfig(config, NodeConfig.Handle);
        }
        ArgumentNullException.ThrowIfNull(DependsOn);
        foreach (var (node, nodes) in DependsOn)
        {
            Arguments.CheckText(node, nameof(DependsOn));
            QraceTunerApi.SessionConfigAddDependency(config, node, Arguments.CheckTexts(nodes, nameof(DependsOn)));
        }
    }
}
