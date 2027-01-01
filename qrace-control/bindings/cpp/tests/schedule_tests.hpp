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

#include <string>
#include <vector>

#include <qrace_control.hpp>

#include "utils/emulator.hpp"
#include "utils/golden_schedules.hpp"
#include "utils/testing.hpp"
#include "utils/two_qubits.hpp"

inline std::vector<Test> schedule_tests() {
    using namespace qrace::control;
    return {
        {"every operation has the arguments of the Python wrapper", [] {
            const std::string fixtures = two_qubits::get_path("../../../../../bindings/fixtures/");

            require_equal(
                Schedule::from_file(fixtures + "operations_required.json").to_json(),
                golden::build_required().to_json());
            require_equal(
                Schedule::from_file(fixtures + "operations_full.json").to_json(), golden::build_full().to_json());
        }},
        {"a schedule built in code is compiled and runs on a cluster", [] {
            const std::string data = two_qubits::get_path("../../../../interface/rust/examples/data/");
            const auto device = DeviceConfig::from_file(data + "device_config.yaml");
            const auto hardware = HardwareConfig::from_file(data + "hardware_config.json");
            ScheduleOptions options;
            options.name = "run";
            options.repetitions = 4;
            ScheduleBuilder builder(options);
            builder.add(Operation::reset({"q0"}));
            builder.add(Operation::x("q0"));
            MeasureOptions measured;
            measured.average_segment_repetitions = false;
            builder.add(Operation::measure({"q0"}, measured));

            const TimedSchedule timed = compile_to_device(builder.build(), device);
            const auto compiled = compile_timed_schedule(timed, hardware);
            const Emulator emulator("qblox --port 0 --module 2=qcm-rf --module 4=qrm-rf");
            Cluster cluster(emulator.address());
            const auto results = cluster.run(compiled.clusters.at("cluster0"));

            require(!results.empty(), "nothing was measured");
            require_equal(timed.to_json(), TimedSchedule::from_json(timed.to_json()).to_json());
        }},
        {"what the library refuses is an error", [] {
            require_throws<Error>([] { Operation::idle_pulse(-1e-9); });
            require_throws<Error>([] { Operation::cz("q0", "q0"); });
            require_throws<Error>([] { Operation::measure({}); });
            require_throws<std::invalid_argument>([] { Operation::loop(Operation::x("q0"), -1); });
            ScheduleBuilder builder;
            Placement placement;
            placement.ref_op = "later";
            builder.add(Operation::x("q0"), placement);
            require_throws<Error>([&] { builder.build(); });
        }},
        {"a program is converted to a schedule that runs as often as said", [] {
            const std::string program = "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit q;\n"
                                        "for int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }";
            CompileOptions options;
            options.repetitions = 7;
            const Schedule converted = convert_to_schedule(program, options);
            options.loop_strategy = LoopStrategy::unrolled;
            const Schedule unrolled = convert_to_schedule(program, options);

            require(converted.to_json().find("\"repetitions\":7") != std::string::npos, "it does not run 7 times");
            require(converted.to_json() != unrolled.to_json(), "the loop is not written out");
            require(converted.with_repetitions(3).to_json().find("\"repetitions\":3") != std::string::npos,
                    "the copy does not run 3 times");
            require_throws<std::invalid_argument>([&] { converted.with_repetitions(-1); });
            require_throws<Error>([&] { converted.with_repetitions(0); });
        }},
        {"a program is inspected without converting it", [] {
            const std::string summary = inspect_program(
                "qubit[100] q;\ninclude \"mine.inc\";\ndefcal measure $3 -> bit { }", {{"mine.inc", "creg e[4]; x $9;"}});

            require_equal(summary,
                R"({"qubit_registers":[{"name":"q","size":100,"is_global":true}],)"
                R"("bit_registers":[{"name":"e","size":4,"is_global":true}],"highest_hardware_qubit":9,)"
                R"("calibrations":[{"name":"measure","qubits":["$3"],"argument_count":0,"has_result":true}],)"
                R"("externs":[],"frames":[]})");
            require_throws<Error>([] { inspect_program("qubit["); });
        }},
    };
}
