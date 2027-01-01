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

using System.Diagnostics;
using Qrace.Control.Tests.Utils;

namespace Qrace.Control.Tests;

public class SpiRackTests
{
    private const int S4g = 2;
    private const int D5a = 4;

    /// <summary>One coupler, on the S4g, with a quick ramp.</summary>
    private const string SpiConfig = """
        [q0_q1]
        spi_module_number = 2
        dac_name = "dac1"
        ramp_rate = 1.0
        ramp_max_step = 1e-3
        """;

    [Fact]
    public void A_current_and_a_voltage_are_set_and_read_back()
    {
        using var emulator = new Emulator("spirack");
        using var rack = Connect(emulator);

        rack.SetCurrent(S4g, 1, 12.5e-3);
        rack.SetVoltage(D5a, 9, -1);

        Assert.Equal(12.5e-3, rack.GetCurrent(S4g, 1), 1e-12);
        Assert.Equal(-1, rack.GetVoltage(D5a, 9));
        Assert.Equal([S4g, D5a], rack.GetModules().Keys.Order());
        Assert.Equal("v1.0", rack.GetFirmwareVersion());
        Assert.Equal(25, rack.GetTemperature());
        Assert.Equal(6, rack.GetBatteryVoltages().Positive, 2e-3);
    }

    [Fact]
    public void A_couplers_current_is_set_by_its_name()
    {
        using var emulator = new Emulator("spirack");
        using var rack = Connect(emulator);
        rack.AddCouplers(SpiConfig);

        rack.SetCouplerCurrent("q0_q1", 1.5e-3);

        Assert.Equal(1.5e-3, rack.GetCouplerCurrent("q0_q1"), 1e-6);
        Assert.Equal(rack.GetCurrent(S4g, 1), rack.GetCouplerCurrent("q0_q1"));
        Assert.Throws<ControlException>(() => rack.SetCouplerCurrent("q0_q1", 4e-3));
    }

    [Fact]
    public void A_span_changes_and_keeps_the_value_and_every_DAC_goes_to_zero()
    {
        using var emulator = new Emulator("spirack");
        using var rack = Connect(emulator);
        rack.SetVoltage(D5a, 0, 1.5);

        rack.SetSpan(D5a, 0, Span.Bi2V);

        Assert.Equal(Span.Bi2V, rack.GetSpan(D5a, 0));
        Assert.Equal(1.5, rack.GetVoltage(D5a, 0));
        Assert.Equal(4.0 / 262144, rack.GetStepsize(D5a, 0));
        rack.SetDacsZero();
        Assert.Equal(0, rack.GetVoltage(D5a, 0));
    }

    [Fact]
    public async Task A_ramp_takes_its_time_and_another_thread_stops_one()
    {
        using var emulator = new Emulator("spirack");
        using var rack = Connect(emulator);
        rack.SetRamp(D5a, 1, new Ramp(1, 0.01));
        Assert.Equal(new Ramp(1, 0.01), rack.GetRamp(D5a, 1));
        var ramping = StartRamp(rack);

        rack.StopRamp();

        var error = await Assert.ThrowsAsync<ControlException>(() => ramping);
        Assert.Equal(ErrorKind.Stopped, error.Kind);
        Assert.False(rack.IsRamping);
        rack.ClearRamp(D5a, 1);
        Assert.Null(rack.GetRamp(D5a, 1));
    }

    [Fact]
    public async Task A_rack_that_is_disposed_of_during_a_ramp_still_tells_of_it_and_stops_it()
    {
        using var emulator = new Emulator("spirack");
        var rack = Connect(emulator);
        rack.SetRamp(D5a, 1, new Ramp(0.1, 0.01));
        var ramping = StartRamp(rack);

        rack.Dispose();

        Assert.True(rack.IsRamping);
        rack.StopRamp();
        var error = await Assert.ThrowsAsync<ControlException>(() => ramping);
        Assert.Equal(ErrorKind.Stopped, error.Kind);
        Assert.False(rack.IsRamping);
        Assert.Throws<ObjectDisposedException>(() => rack.GetTemperature());
    }

    [Fact]
    public void What_cannot_be_done_is_refused()
    {
        using var emulator = new Emulator("spirack");
        using var rack = Connect(emulator);

        Assert.Throws<ControlException>(() => rack.SetVoltage(S4g, 0, 0));
        Assert.Throws<ArgumentOutOfRangeException>(() => rack.SetCurrent(-1, 0, 0));
    }

    /// <summary>A rack with an S4g and a D5a, on the serial port that the emulator makes.</summary>
    private static SpiRack Connect(Emulator emulator)
    {
        var rack = SpiRack.Connect(emulator.Address, TimeSpan.FromSeconds(5));
        rack.AddSpiModule(S4g, SpiModuleType.S4g);
        rack.AddSpiModule(D5a, SpiModuleType.D5a);
        return rack;
    }

    /// <summary>Sets a voltage on another thread, and returns once the DAC ramps to it.</summary>
    private static Task StartRamp(SpiRack rack)
    {
        var ramping = Task.Run(() => rack.SetVoltage(D5a, 1, 3));
        var waited = Stopwatch.StartNew();
        while (!rack.IsRamping)
        {
            Assert.True(waited.Elapsed < TimeSpan.FromSeconds(5), "no ramp started");
            Thread.Sleep(1);
        }
        return ramping;
    }
}
