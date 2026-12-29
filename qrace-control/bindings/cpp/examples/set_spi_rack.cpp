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

// Sets one DAC of a module of an SPI rack, and says what it was and is.
//
//   set_spi_rack PORT ADDRESS S4g|D5a DAC VALUE
//
// The value is a current in amperes for an S4g, and a voltage in volts for a D5a.

#include <iostream>
#include <stdexcept>
#include <string>
#include <vector>

#include <qrace_control.hpp>

namespace {

void run(const std::vector<std::string>& arguments) {
    if (arguments.size() != 5 || (arguments[2] != "S4g" && arguments[2] != "D5a")) {
        throw std::invalid_argument("usage: set_spi_rack PORT ADDRESS S4g|D5a DAC VALUE");
    }
    const int address = std::stoi(arguments[1]);
    const bool is_current = arguments[2] == "S4g";
    const int dac = std::stoi(arguments[3]);
    const double value = std::stod(arguments[4]);
    const std::string unit = is_current ? "A" : "V";

    qrace::control::SpiRack rack(arguments[0]);
    std::cout << "firmware " << rack.get_firmware_version() << ", " << rack.get_temperature() << " C\n";
    rack.add_spi_module(address, is_current ? qrace::control::SpiModuleType::s4g : qrace::control::SpiModuleType::d5a);
    std::cout << "in steps of " << rack.get_stepsize(address, dac) << " " << unit << "\n";
    const double before = is_current ? rack.get_current(address, dac) : rack.get_voltage(address, dac);
    if (is_current) {
        rack.set_current(address, dac, value);
    } else {
        rack.set_voltage(address, dac, value);
    }
    const double after = is_current ? rack.get_current(address, dac) : rack.get_voltage(address, dac);
    std::cout << "dac " << dac << " of module " << address << ": " << before << " " << unit << " -> " << after << " "
              << unit << "\n";
}

}  // namespace

int main(int count, char** values) {
    try {
        run({values + 1, values + count});
    } catch (const std::exception& error) {
        std::cerr << error.what() << "\n";
        return 1;
    }
}
