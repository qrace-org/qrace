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

// Every test of the package, in one program. It is given the folder of the repository, for the cases that every
// wrapper passes.

#include <filesystem>
#include <iostream>
#include <vector>

#include "account_tests.hpp"
#include "algorithm_tests.hpp"
#include "argument_tests.hpp"
#include "case_tests.hpp"
#include "circuit_tests.hpp"
#include "drawing_tests.hpp"
#include "provider_tests.hpp"
#include "simulation_tests.hpp"
#include "transpile_tests.hpp"
#include "utils/testing.hpp"

int main(int argument_count, char** arguments) {
    if (argument_count != 2) {
        std::cerr << "tests <folder of the repository>\n";
        return 2;
    }
    const std::filesystem::path repository = arguments[1];
    std::vector<Test> tests;
    for (const auto& group : {
             account_tests(repository),
             case_tests(repository),
             circuit_tests(repository),
             argument_tests(),
             drawing_tests(),
             simulation_tests(),
             algorithm_tests(),
             transpile_tests(),
             provider_tests(repository),
         }) {
        tests.insert(tests.end(), group.begin(), group.end());
    }
    return run_tests(tests) == 0 ? 0 : 1;
}
