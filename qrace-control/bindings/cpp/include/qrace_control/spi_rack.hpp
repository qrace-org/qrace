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

#pragma once

#include <chrono>
#include <cstdint>
#include <map>
#include <optional>
#include <string>

#include <qrace_control/cluster.hpp>
#include <qrace_control/detail/check.hpp>
#include <qrace_control/detail/generated.hpp>

namespace qrace::control {

using SpiModuleType = generated::SpiModuleType;
using Span = generated::Span;

/// How a DAC goes to a new value: in steps of at most `max_step`, at `rate` a second, in amperes or volts.
struct Ramp {
    double rate;
    double max_step;
};

/// The voltages of the batteries of a rack.
struct BatteryVoltages {
    double positive;
    double negative;
};

/// A Qblox SPI rack: currents on its S4g modules and voltages on its D5a modules. DACs count from 0.
///
/// A call that ramps returns when the ramp is done. Another thread may call `stop_ramp` and `is_ramping`
/// meanwhile, and no other function.
class SpiRack {
public:
    /// Opens the serial port of the rack's controller, such as `/dev/ttyACM0`, or `socket://127.0.0.1:5026` for
    /// an emulated rack. `timeout` is how long the rack has to answer.
    explicit SpiRack(const std::string& port, std::chrono::milliseconds timeout = std::chrono::seconds(1))
        : handle_(generated::spi_rack_connect(port, detail::check_timeout(timeout))),
          control_(generated::spi_rack_get_ramp_control(handle_)) {}

    std::string get_firmware_version() {
        return generated::spi_rack_get_firmware_version(handle_).value();
    }

    /// The temperature of the controller, in degrees Celsius.
    double get_temperature() {
        return generated::spi_rack_get_temperature(handle_);
    }

    BatteryVoltages get_battery_voltages() {
        const auto voltages = generated::spi_rack_get_battery_voltages(handle_);
        return {voltages.positive, voltages.negative};
    }

    /// Says what the module at an address, 1 to 15, is.
    void add_spi_module(int address, SpiModuleType module_type) {
        generated::spi_rack_add_spi_module(handle_, number(address), module_type);
    }

    /// Gives the type of each module that was added, by its address.
    std::map<int, SpiModuleType> get_modules() {
        std::map<int, SpiModuleType> modules;
        for (const auto& module : generated::spi_rack_get_modules(handle_).modules) {
            modules.emplace(module.address, module.module_type);
        }
        return modules;
    }

    /// Sets the current, in amperes, of a DAC of an S4g.
    void set_current(int module, int dac, double current) {
        generated::spi_rack_set_current(handle_, number(module), number(dac), current);
    }

    double get_current(int module, int dac) {
        return generated::spi_rack_get_current(handle_, number(module), number(dac));
    }

    /// Adds the couplers of an SPI configuration, the text of an `spi_config.toml`, to set the current of
    /// each by its name: the S4g that each is on, and the ramp of its DAC.
    void add_couplers(const std::string& spi_config) {
        generated::spi_rack_add_couplers(handle_, spi_config);
    }

    /// Sets the current, in amperes, that biases a coupler, within its `max_current`.
    void set_coupler_current(const std::string& coupler, double current) {
        generated::spi_rack_set_coupler_current(handle_, coupler, current);
    }

    double get_coupler_current(const std::string& coupler) {
        return generated::spi_rack_get_coupler_current(handle_, coupler);
    }

    /// Sets the voltage, in volts, of a DAC of a D5a.
    void set_voltage(int module, int dac, double voltage) {
        generated::spi_rack_set_voltage(handle_, number(module), number(dac), voltage);
    }

    double get_voltage(int module, int dac) {
        return generated::spi_rack_get_voltage(handle_, number(module), number(dac));
    }

    /// Changes the span of a DAC, keeping what it outputs.
    void set_span(int module, int dac, Span span) {
        generated::spi_rack_set_span(handle_, number(module), number(dac), span);
    }

    Span get_span(int module, int dac) {
        return generated::spi_rack_get_span(handle_, number(module), number(dac));
    }

    /// The smallest change a DAC makes in its span.
    double get_stepsize(int module, int dac) {
        return generated::spi_rack_get_stepsize(handle_, number(module), number(dac));
    }

    /// Makes a DAC go to each new value by a ramp.
    void set_ramp(int module, int dac, const Ramp& ramp) {
        generated::spi_rack_set_ramp(handle_, number(module), number(dac), ramp.rate, ramp.max_step);
    }

    /// Makes a DAC go to each new value at once.
    void clear_ramp(int module, int dac) {
        generated::spi_rack_clear_ramp(handle_, number(module), number(dac));
    }

    /// Gives the ramp of a DAC, if it has one.
    std::optional<Ramp> get_ramp(int module, int dac) {
        const auto ramp = generated::spi_rack_get_ramp(handle_, number(module), number(dac));
        if (ramp.rate == 0) {
            return std::nullopt;
        }
        return Ramp{ramp.rate, ramp.max_step};
    }

    /// Sets every DAC of every module to 0, each by its ramp if it has one.
    void set_dacs_zero() {
        generated::spi_rack_set_dacs_zero(handle_);
    }

    /// Stops the ramp that is under way, if one is: its DAC stays where it is, and the call that ramps throws an
    /// `Error` of the kind `stopped`.
    void stop_ramp() const {
        generated::ramp_control_stop(control_);
    }

    bool is_ramping() const {
        return generated::ramp_control_is_ramping(control_);
    }

private:
    static std::uint8_t number(int value) {
        return detail::check_spi_number(value);
    }

    generated::SpiRack handle_;
    /// What stops a ramp, which the library lets any thread use.
    generated::RampControl control_;
};

}  // namespace qrace::control
