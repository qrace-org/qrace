# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# The tests and the example, built with CMake against the package it finds: see
# scripts/test-cmake.sh.

cmake_minimum_required(VERSION 3.16)
project(rfqontrol_tests LANGUAGES CXX)

find_package(rfqontrol REQUIRED)
find_package(Threads REQUIRED)

add_compile_options(-Wall -Wextra -Wpedantic -Wconversion -Wshadow -Werror)

add_executable(tests main.cpp second_unit.cpp)
target_link_libraries(tests PRIVATE rfqontrol::twin Threads::Threads)

add_executable(bell ../examples/bell.cpp)
target_link_libraries(bell PRIVATE rfqontrol::twin)

foreach(example run_schedule run_sequence run_two_qubits set_spi_rack)
    add_executable(${example} ../examples/${example}.cpp)
    target_link_libraries(${example} PRIVATE rfqontrol::rfqontrol)
endforeach()

# A program without the twin needs nothing of it.
add_executable(without_twin without_twin.cpp)
target_link_libraries(without_twin PRIVATE rfqontrol::rfqontrol)
