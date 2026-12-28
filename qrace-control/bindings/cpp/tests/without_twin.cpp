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

// A program that uses the package without its twin: CMake builds it with rfqontrol alone.

#include <iostream>

#include <rfqontrol.hpp>

int main() {
    try {
        rfqontrol::DeviceConfig::from_json("no device configuration");
    } catch (const rfqontrol::Error& error) {
        std::cout << "refused: " << error.what() << "\n";
        return 0;
    }
    return 1;
}
