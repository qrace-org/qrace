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

#pragma once

#include <exception>
#include <functional>
#include <iostream>
#include <sstream>
#include <stdexcept>
#include <string>
#include <vector>

/// A test: a sentence that is true if `run` throws nothing.
struct Test {
    std::string name;
    std::function<void()> run;
};

/// Runs the tests, and gives how many failed.
inline int run_tests(const std::vector<Test>& tests) {
    int failed = 0;
    for (const Test& test : tests) {
        try {
            test.run();
            std::cout << "ok      " << test.name << "\n";
        } catch (const std::exception& error) {
            failed++;
            std::cout << "FAILED  " << test.name << ": " << error.what() << "\n";
        }
    }
    std::cout << tests.size() - static_cast<std::size_t>(failed) << " passed, " << failed << " failed\n";
    return failed;
}

inline void require(bool is_true, const std::string& message) {
    if (!is_true) {
        throw std::logic_error(message);
    }
}

template <typename Expected, typename Actual>
void require_equal(const Expected& expected, const Actual& actual) {
    if (!(expected == actual)) {
        std::ostringstream message;
        message << "expected " << expected << ", and got " << actual;
        throw std::logic_error(message.str());
    }
}

/// Gives the error that a call throws, which must be of the class `Error`.
template <typename Error, typename Call>
Error require_throws(const Call& call) {
    try {
        call();
    } catch (const Error& error) {
        return error;
    }
    throw std::logic_error("nothing was thrown");
}
