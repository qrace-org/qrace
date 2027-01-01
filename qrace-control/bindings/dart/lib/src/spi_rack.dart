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

import 'generated/qrace_control/api.dart' as layer;
import 'generated/qrace_control/enums.dart' as layer_enums;
import 'generated/qrace_control/enums.dart' show SpiModuleType;
import 'generated/qrace_control/handles.dart' as handles;

/// How a DAC goes to a new value: in steps of at most [maxStep], at [rate] a second, in amperes or volts.
typedef Ramp = ({double rate, double maxStep});

/// The span of a DAC: the `rangeMax` and `rangeMin` ones are of an S4g, those in volts of a D5a.
enum Span { rangeMaxUni, rangeMaxBi, rangeMinBi, range4vUni, range4vBi, range8vUni, range8vBi, range2vBi }

/// A Qblox SPI rack: currents on its S4g modules and voltages on its D5a modules.
///
/// It waits for the rack off the event loop, and its calls are done one after the other. A call that ramps is done
/// when the ramp is; [stopRamp] stops it. To stop one on Ctrl-C, watch `ProcessSignal.sigint` and call that.
final class SpiRack {
  SpiRack._(this._handle, this._control);

  /// Opens the serial port of the rack's controller, such as `/dev/ttyACM0`, or `socket://127.0.0.1:5026` for an
  /// emulated rack. [timeout] is how long the rack has to answer.
  static Future<SpiRack> connect(String port, {Duration timeout = const Duration(seconds: 1)}) async {
    final milliseconds = (timeout.inMicroseconds / Duration.microsecondsPerMillisecond).ceil();
    final handle = await layer.spiRackConnect(port, milliseconds);
    return SpiRack._(handle, await layer.spiRackGetRampControl(handle));
  }

  final handles.SpiRack _handle;
  final handles.RampControl _control;

  Future<String> getFirmwareVersion() async => (await layer.spiRackGetFirmwareVersion(_handle))!;

  /// The temperature of the controller, in degrees Celsius.
  Future<double> getTemperature() => layer.spiRackGetTemperature(_handle);

  /// The positive and the negative battery voltage, in volts.
  Future<({double positive, double negative})> getBatteryVoltages() =>
      layer.spiRackGetBatteryVoltages(_handle);

  /// Says what the module at an address, 1 to 15, is.
  Future<void> addSpiModule(int address, SpiModuleType moduleType) =>
      layer.spiRackAddSpiModule(_handle, address, moduleType);

  /// Gives the type of each module that was added, by its address.
  Future<Map<int, SpiModuleType>> getModules() async {
    final found = await layer.spiRackGetModules(_handle);
    return {for (final module in found.modules) module.address: module.moduleType};
  }

  /// Sets the current, in amperes, of a DAC of an S4g.
  Future<void> setCurrent(int module, int dac, double current) =>
      layer.spiRackSetCurrent(_handle, module, dac, current);

  Future<double> getCurrent(int module, int dac) => layer.spiRackGetCurrent(_handle, module, dac);

  /// Adds the couplers of an SPI configuration, the text of an `spi_config.toml`, to set the current of
  /// each by its name: the S4g that each is on, and the ramp of its DAC.
  Future<void> addCouplers(String spiConfig) => layer.spiRackAddCouplers(_handle, spiConfig);

  /// Sets the current, in amperes, that biases a coupler, within its `max_current`.
  Future<void> setCouplerCurrent(String coupler, double current) =>
      layer.spiRackSetCouplerCurrent(_handle, coupler, current);

  Future<double> getCouplerCurrent(String coupler) => layer.spiRackGetCouplerCurrent(_handle, coupler);

  /// Sets the voltage, in volts, of a DAC of a D5a.
  Future<void> setVoltage(int module, int dac, double voltage) =>
      layer.spiRackSetVoltage(_handle, module, dac, voltage);

  Future<double> getVoltage(int module, int dac) => layer.spiRackGetVoltage(_handle, module, dac);

  /// Changes the span of a DAC, keeping what it outputs.
  Future<void> setSpan(int module, int dac, Span span) =>
      layer.spiRackSetSpan(_handle, module, dac, layer_enums.Span.values[span.index]);

  Future<Span> getSpan(int module, int dac) async =>
      Span.values[(await layer.spiRackGetSpan(_handle, module, dac)).index];

  /// The smallest change a DAC makes in its span.
  Future<double> getStepsize(int module, int dac) => layer.spiRackGetStepsize(_handle, module, dac);

  /// Makes a DAC go to each new value by a ramp.
  Future<void> setRamp(int module, int dac, Ramp ramp) =>
      layer.spiRackSetRamp(_handle, module, dac, ramp.rate, ramp.maxStep);

  /// Makes a DAC go to each new value at once.
  Future<void> clearRamp(int module, int dac) => layer.spiRackClearRamp(_handle, module, dac);

  /// Gives the ramp of a DAC, or null if it has none.
  Future<Ramp?> getRamp(int module, int dac) async {
    final ramp = await layer.spiRackGetRamp(_handle, module, dac);
    return ramp.rate == 0 ? null : ramp;
  }

  /// Sets every DAC of every module to 0, each by its ramp if it has one.
  Future<void> setDacsZero() => layer.spiRackSetDacsZero(_handle);

  /// Stops the ramp that is under way, if one is: its DAC stays where it is, and the call that ramps throws an
  /// error of the kind `stopped`.
  void stopRamp() => layer.rampControlStop(_control);

  bool get isRamping => layer.rampControlIsRamping(_control);

  /// Closes the connection, once the calls made before are done. What the rack outputs stays.
  Future<void> close() => _handle.close();
}
