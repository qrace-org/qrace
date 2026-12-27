// This code is part of rfqontrol-tuner.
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

// Every test of the package, in one program. It is run in the folder of a test chip,
// crates/tuner/tests/chips/two_transmons.

#include <vector>

#include "document_tests.hpp"
#include "session_tests.hpp"
#include "utils/testing.hpp"

int main() {
    std::vector<Test> tests;
    for (const auto& group : {document_tests(), session_tests()}) {
        tests.insert(tests.end(), group.begin(), group.end());
    }
    return run_tests(tests) == 0 ? 0 : 1;
}
