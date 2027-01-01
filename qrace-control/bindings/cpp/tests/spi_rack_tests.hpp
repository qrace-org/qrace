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
#include <cmath>
#include <functional>
#include <future>
#include <thread>
#include <vector>

#include <qrace_control.hpp>

#include "utils/emulator.hpp"
#include "utils/testing.hpp"

inline constexpr int s4g = 2;
inline constexpr int d5a = 4;

/// One coupler, on the S4g, with a quick ramp.
inline constexpr const char* spi_config = R"(
[q0_q1]
spi_module_number = 2
dac_name = "dac1"
ramp_rate = 1.0
ramp_max_step = 1e-3
)";

/// Calls `call` with a rack of an S4g and a D5a, on the serial port that the emulator makes.
inline void with_rack(const std::function<void(qrace::control::SpiRack&)>& call) {
    const Emulator emulator("spirack");
    qrace::control::SpiRack rack(emulator.address(), std::chrono::seconds(5));
    rack.add_spi_module(s4g, qrace::control::SpiModuleType::s4g);
    rack.add_spi_module(d5a, qrace::control::SpiModuleType::d5a);
    call(rack);
}

inline std::vector<Test> spi_rack_tests() {
    using namespace qrace::control;
    return {
        {"a current and a voltage are set and read back", [] {
            with_rack([](SpiRack& rack) {
                rack.set_current(s4g, 1, 12.5e-3);
                rack.set_voltage(d5a, 9, -1);

                require(std::abs(rack.get_current(s4g, 1) - 12.5e-3) < 1e-12, "the current is another");
                require_equal(-1.0, rack.get_voltage(d5a, 9));
                require_equal(2u, rack.get_modules().size());
                require(rack.get_firmware_version() == "v1.0", "the firmware is another");
                require_equal(25.0, rack.get_temperature());
                require(std::abs(rack.get_battery_voltages().positive - 6) < 2e-3, "the battery is another");
            });
        }},
        {"a coupler's current is set by its name", [] {
            with_rack([](SpiRack& rack) {
                rack.add_couplers(spi_config);

                rack.set_coupler_current("q0_q1", 1.5e-3);

                require(std::abs(rack.get_coupler_current("q0_q1") - 1.5e-3) < 1e-6, "the current is another");
                require_equal(rack.get_current(s4g, 1), rack.get_coupler_current("q0_q1"));
                require_throws<Error>([&] { rack.set_coupler_current("q0_q1", 4e-3); });
            });
        }},
        {"a span changes and keeps the value, and every DAC goes to zero", [] {
            with_rack([](SpiRack& rack) {
                rack.set_voltage(d5a, 0, 1.5);

                rack.set_span(d5a, 0, Span::span_2v_bi);

                require(rack.get_span(d5a, 0) == Span::span_2v_bi, "the span is another");
                require_equal(1.5, rack.get_voltage(d5a, 0));
                require_equal(4.0 / 262144, rack.get_stepsize(d5a, 0));
                rack.set_dacs_zero();
                require_equal(0.0, rack.get_voltage(d5a, 0));
            });
        }},
        {"a ramp takes its time, and another thread stops one", [] {
            with_rack([](SpiRack& rack) {
                rack.set_ramp(d5a, 1, {1, 0.01});
                require_equal(0.01, rack.get_ramp(d5a, 1).value().max_step);
                auto ramping = std::async(std::launch::async, [&] { rack.set_voltage(d5a, 1, 3); });
                const auto deadline = std::chrono::steady_clock::now() + std::chrono::seconds(5);
                while (!rack.is_ramping()) {
                    require(std::chrono::steady_clock::now() < deadline, "no ramp started");
                    std::this_thread::sleep_for(std::chrono::milliseconds(1));
                }

                rack.stop_ramp();

                const auto error = require_throws<Error>([&] { ramping.get(); });
                require(error.kind() == ErrorKind::stopped, error.what());
                require(!rack.is_ramping(), "it still ramps");
                rack.clear_ramp(d5a, 1);
                require(!rack.get_ramp(d5a, 1), "a ramp is left");
            });
        }},
        {"what cannot be done is refused", [] {
            with_rack([](SpiRack& rack) {
                require_throws<Error>([&] { rack.set_voltage(s4g, 0, 0); });
                require_throws<std::invalid_argument>([&] { rack.set_current(-1, 0, 0); });
            });
        }},
    };
}
