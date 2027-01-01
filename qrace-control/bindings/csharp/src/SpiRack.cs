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

using System.Runtime.CompilerServices;
using QraceControl.Generated;

namespace Qrace.Control;

/// <summary>What a module of an SPI rack is.</summary>
public enum SpiModuleType
{
    /// <summary>Four current sources.</summary>
    S4g = 0,

    /// <summary>Sixteen voltage sources.</summary>
    D5a = 1,
}

/// <summary>The range of a DAC, in volts, or the range of current that goes with it.</summary>
public enum Span
{
    /// <summary>From 0 to the most there is.</summary>
    MaxUni = 0,

    /// <summary>The most there is either way.</summary>
    MaxBi = 1,

    /// <summary>The least there is either way.</summary>
    MinBi = 2,

    /// <summary>From 0 to 4 V.</summary>
    Uni4V = 3,

    /// <summary>4 V either way.</summary>
    Bi4V = 4,

    /// <summary>From 0 to 8 V.</summary>
    Uni8V = 5,

    /// <summary>8 V either way.</summary>
    Bi8V = 6,

    /// <summary>2 V either way.</summary>
    Bi2V = 7,
}

/// <summary>How a DAC goes to a new value: in steps of at most a size, at a rate a second.</summary>
/// <param name="Rate">Amperes or volts a second.</param>
/// <param name="MaxStep">The largest step, in amperes or volts.</param>
public sealed record Ramp(double Rate, double MaxStep);

/// <summary>
/// A Qblox SPI rack: currents on its S4g modules and voltages on its D5a modules. A module is at an address from 1
/// to 15, and DACs count from 0. A call that ramps returns when the ramp is done, and <see cref="StopRamp"/> stops it
/// from another thread.
/// </summary>
public sealed class SpiRack : IDisposable
{
    private readonly QraceControlSpiRack handle;

    /// <summary>What stops a ramp, which any thread may use while a call has the rack.</summary>
    private readonly QraceControlRampControl control;

    private SpiRack(QraceControlSpiRack handle)
    {
        this.handle = handle;
        control = QraceControlApi.SpiRackGetRampControl(handle);
    }

    /// <summary>Whether a DAC ramps.</summary>
    public bool IsRamping => QraceControlApi.RampControlIsRamping(control);

    /// <summary>
    /// Opens the serial port of the rack's controller, such as <c>/dev/ttyACM0</c>, or
    /// <c>socket://127.0.0.1:5026</c> for an emulated rack. The rack has a second to answer if the timeout is left
    /// out.
    /// </summary>
    public static SpiRack Connect(string port, TimeSpan? timeout = null)
    {
        Arguments.CheckText(port, nameof(port));
        var milliseconds = Arguments.CheckTimeout(timeout ?? TimeSpan.FromSeconds(1), nameof(timeout));
        return new SpiRack(QraceControlApi.SpiRackConnect(port, milliseconds));
    }

    /// <summary>Gives the version of the firmware of the controller.</summary>
    public string GetFirmwareVersion()
    {
        return QraceControlApi.SpiRackGetFirmwareVersion(handle)!;
    }

    /// <summary>Gives the temperature of the controller, in degrees Celsius.</summary>
    public double GetTemperature()
    {
        return QraceControlApi.SpiRackGetTemperature(handle);
    }

    /// <summary>Gives the positive and the negative voltage of the battery.</summary>
    public (double Positive, double Negative) GetBatteryVoltages()
    {
        var voltages = QraceControlApi.SpiRackGetBatteryVoltages(handle);
        return (voltages.Positive, voltages.Negative);
    }

    /// <summary>Says what the module at an address is.</summary>
    public void AddSpiModule(int address, SpiModuleType moduleType)
    {
        QraceControlApi.SpiRackAddSpiModule(handle, Check(address), (QraceControlSpiModuleType)moduleType);
    }

    /// <summary>Gives the type of each module that was added, by its address.</summary>
    public IReadOnlyDictionary<int, SpiModuleType> GetModules()
    {
        return QraceControlApi.SpiRackGetModules(handle).Modules.ToDictionary(
            module => (int)module.Address, module => (SpiModuleType)module.ModuleType);
    }

    /// <summary>Sets the current, in amperes, of a DAC of an S4g.</summary>
    public void SetCurrent(int module, int dac, double current)
    {
        QraceControlApi.SpiRackSetCurrent(handle, Check(module), Check(dac), current);
    }

    /// <summary>Gives the current, in amperes, of a DAC of an S4g.</summary>
    public double GetCurrent(int module, int dac)
    {
        return QraceControlApi.SpiRackGetCurrent(handle, Check(module), Check(dac));
    }

    /// <summary>
    /// Adds the couplers of an SPI configuration, the text of an <c>spi_config.toml</c>, to set the current
    /// of each by its name: the S4g that each is on, and the ramp of its DAC.
    /// </summary>
    public void AddCouplers(string spiConfig)
    {
        QraceControlApi.SpiRackAddCouplers(handle, spiConfig);
    }

    /// <summary>Sets the current, in amperes, that biases a coupler, within its <c>max_current</c>.</summary>
    public void SetCouplerCurrent(string coupler, double current)
    {
        QraceControlApi.SpiRackSetCouplerCurrent(handle, coupler, current);
    }

    /// <summary>Gives the current, in amperes, that biases a coupler.</summary>
    public double GetCouplerCurrent(string coupler)
    {
        return QraceControlApi.SpiRackGetCouplerCurrent(handle, coupler);
    }

    /// <summary>Sets the voltage, in volts, of a DAC of a D5a.</summary>
    public void SetVoltage(int module, int dac, double voltage)
    {
        QraceControlApi.SpiRackSetVoltage(handle, Check(module), Check(dac), voltage);
    }

    /// <summary>Gives the voltage, in volts, of a DAC of a D5a.</summary>
    public double GetVoltage(int module, int dac)
    {
        return QraceControlApi.SpiRackGetVoltage(handle, Check(module), Check(dac));
    }

    /// <summary>Changes the span of a DAC, keeping what it outputs.</summary>
    public void SetSpan(int module, int dac, Span span)
    {
        QraceControlApi.SpiRackSetSpan(handle, Check(module), Check(dac), (QraceControlSpan)span);
    }

    /// <summary>Gives the span of a DAC.</summary>
    public Span GetSpan(int module, int dac)
    {
        return (Span)QraceControlApi.SpiRackGetSpan(handle, Check(module), Check(dac));
    }

    /// <summary>Gives the smallest change a DAC makes in its span.</summary>
    public double GetStepsize(int module, int dac)
    {
        return QraceControlApi.SpiRackGetStepsize(handle, Check(module), Check(dac));
    }

    /// <summary>Makes a DAC go to each new value by a ramp.</summary>
    public void SetRamp(int module, int dac, Ramp ramp)
    {
        ArgumentNullException.ThrowIfNull(ramp);
        QraceControlApi.SpiRackSetRamp(handle, Check(module), Check(dac), ramp.Rate, ramp.MaxStep);
    }

    /// <summary>Makes a DAC go to each new value at once.</summary>
    public void ClearRamp(int module, int dac)
    {
        QraceControlApi.SpiRackClearRamp(handle, Check(module), Check(dac));
    }

    /// <summary>Gives the ramp of a DAC, or <c>null</c> if it has none.</summary>
    public Ramp? GetRamp(int module, int dac)
    {
        var ramp = QraceControlApi.SpiRackGetRamp(handle, Check(module), Check(dac));
        return ramp.Rate == 0 ? null : new Ramp(ramp.Rate, ramp.MaxStep);
    }

    /// <summary>Sets every DAC of every module to 0, each by its ramp if it has one.</summary>
    public void SetDacsZero()
    {
        QraceControlApi.SpiRackSetDacsZero(handle);
    }

    /// <summary>
    /// Stops the ramp that is under way, if one is: its DAC stays where it is, and the call that ramps throws an
    /// <see cref="ControlException"/> of the kind <see cref="ErrorKind.Stopped"/>.
    /// </summary>
    public void StopRamp()
    {
        QraceControlApi.RampControlStop(control);
    }

    /// <summary>
    /// Closes the connection, once the call that is under way has ended. A ramp goes on till then, and
    /// <see cref="IsRamping"/> and <see cref="StopRamp"/> still work. What the rack outputs stays.
    /// </summary>
    public void Dispose()
    {
        handle.Dispose();
    }

    private static byte Check(int number, [CallerArgumentExpression(nameof(number))] string name = "")
    {
        return Arguments.CheckByte(number, name);
    }
}
