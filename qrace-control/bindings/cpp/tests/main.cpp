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

// Every test of the package, in one program.

#include <vector>

#include "cluster_tests.hpp"
#include "compile_tests.hpp"
#include "layer_tests.hpp"
#include "output_tests.hpp"
#include "result_tests.hpp"
#include "schedule_tests.hpp"
#include "sequencer_tests.hpp"
#include "spi_rack_tests.hpp"
#include "twin_value_tests.hpp"
#include "utils/testing.hpp"

int main() {
    std::vector<Test> tests;
    for (const auto& group :
         {compile_tests(), cluster_tests(), result_tests(), layer_tests(), schedule_tests(), sequencer_tests(),
          spi_rack_tests(), twin_value_tests(), output_tests()}) {
        tests.insert(tests.end(), group.begin(), group.end());
    }
    return run_tests(tests) == 0 ? 0 : 1;
}
