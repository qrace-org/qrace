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

using Qrace.Tuner.Tests.Utils;

namespace Qrace.Tuner.Tests;

public class DocumentTests
{
    [Fact]
    public void Each_configuration_reads_its_file_and_what_it_writes()
    {
        using var device = DeviceConfig.FromFile(TwoTransmons.GetPath("device_config.toml"));
        using var node = NodeConfig.FromFile(TwoTransmons.GetPath("node_config.toml"));
        using var hardware = HardwareConfig.FromFile(TwoTransmons.GetPath("hardware.json"));
        using var spi = SpiConfig.FromFile(TwoTransmons.GetPath("spi_config.toml"));
        using var limits = Limits.FromFile(TwoTransmons.GetPath("limits.toml"));

        using var deviceAgain = DeviceConfig.FromJson(device.ToJson());
        using var nodeAgain = NodeConfig.FromJson(node.ToJson());
        using var hardwareAgain = HardwareConfig.FromJson(hardware.ToJson());
        using var spiAgain = SpiConfig.FromJson(spi.ToJson());
        using var limitsAgain = Limits.FromJson(limits.ToJson());

        Assert.Equal(device.ToJson(), deviceAgain.ToJson());
        Assert.Equal(node.ToJson(), nodeAgain.ToJson());
        Assert.Equal(hardware.ToJson(), hardwareAgain.ToJson());
        Assert.Equal(spi.ToJson(), spiAgain.ToJson());
        Assert.Equal(limits.ToJson(), limitsAgain.ToJson());
    }

    [Fact]
    public void A_configuration_with_a_mistake_is_refused_saying_what_it_is()
    {
        var error = Assert.Throws<TunerException>(() => DeviceConfig.FromToml("[device]\nnme = 'chip'"));

        Assert.Equal(ErrorKind.InvalidInput, error.Kind);
        Assert.Contains("nme", error.Message, StringComparison.Ordinal);
    }

    [Fact]
    public void A_file_that_is_missing_or_whose_name_says_no_format_is_refused()
    {
        Assert.Throws<FileNotFoundException>(() => DeviceConfig.FromFile(TwoTransmons.GetPath("missing.toml")));
        Assert.Throws<ArgumentException>("path", () => DeviceConfig.FromFile("missing.txt"));
    }

    [Fact]
    public void A_text_that_cannot_be_used_is_refused_by_its_name()
    {
        Assert.Throws<ArgumentNullException>("text", () => DeviceConfig.FromToml(null!));
        Assert.Throws<ArgumentException>("text", () => DeviceConfig.FromToml("[device]\0"));
    }
}
