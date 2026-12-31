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
#include <filesystem>
#include <memory>
#include <string>
#include <vector>

#include <qrace.hpp>

#include "utils/circuits.hpp"
#include "utils/stand_in.hpp"
#include "utils/testing.hpp"

/// The bookings, the projects and the requests of the user of a cloud.
inline std::vector<Test> account_tests(const std::filesystem::path& repository) {
    using std::chrono::hours;
    using std::chrono::minutes;
    using std::chrono::seconds;
    const auto stand_in = std::make_shared<StandIn>(repository);
    const auto make_provider = [stand_in] { return qrace::Provider(stand_in->url(), "app-token"); };
    const auto get_simulator = [make_provider] { return make_provider().get_backend("sim_3q"); };
    // 1 January 2100 at 9 in UTC, when someone else has booked the backend for an hour.
    const std::chrono::system_clock::time_point nine(seconds(4102477200));

    return {
        {"a backend is booked and the booking moved and cancelled",
         [get_simulator, nine] {
             const auto backend = get_simulator();

             const std::string id = backend.create_booking(nine + hours(1), nine + hours(2));
             backend.change_booking(id, nine + hours(3), nine + hours(4));
             const auto mine = backend.my_bookings();
             const auto all = backend.bookings();
             backend.cancel_booking(id);

             require_equal(std::size_t{1}, mine.size());
             require_equal(id, mine[0].id);
             require_equal(std::string("ada"), mine[0].user_id);
             require(mine[0].starts_at == nine + hours(3), "it starts at another time");
             require(mine[0].ends_at == nine + hours(4), "it ends at another time");
             require_equal(std::size_t{2}, all.size());
             require_equal(std::string(), all[0].user_id);
             require(all[0].starts_at == nine, "that of another starts at another time");
             require(backend.my_bookings().empty(), "it was not cancelled");
             const auto taken =
                 require_throws<qrace::Error>([&] { backend.create_booking(nine, nine + hours(1)); });
             require_contains(taken.what(), "another booking is in the way");
         }},
        {"the rules for bookings are read",
         [get_simulator] {
             const auto rules = get_simulator().booking_rules();

             require(rules.min_length == minutes(1) && rules.max_length == hours(2), "the lengths are others");
             require_equal(4, rules.max_per_day);
             require(rules.max_idle_time == minutes(5), "the idle time is another");
             require_equal(14, rules.max_days_ahead);
         }},
        {"the projects of a user are listed with the time left",
         [make_provider] {
             const auto projects = make_provider().projects();

             require_equal(std::size_t{2}, projects.size());
             require(projects[0].is_personal && projects[0].is_active, "the first is not the user's own");
             const auto& shared = projects[1];
             require_equal(std::string("project-2"), shared.id);
             require_equal(std::string("Qubit physics"), shared.name);
             require_equal(std::string("Coherence of new chips"), shared.description);
             require(!shared.is_personal && !shared.is_active && shared.is_pulse_allowed, "it is of another kind");
             require_equal(-1.5, shared.qpu_seconds);
         }},
        {"time is asked for and the answer read",
         [make_provider] {
             const auto provider = make_provider();

             const std::string id = provider.create_time_request("project-2", 7200, "One more sweep");

             const auto requests = provider.requests();
             require_equal(std::size_t{2}, requests.size());
             require_equal(id, requests[0].id);
             require_equal(std::string("One more sweep"), requests[0].reason);
             require(requests[0].status == qrace::RequestStatus::pending, "it is not pending");
             const auto& granted = requests[1];
             require_equal(std::string("time"), granted.kind);
             require_equal(std::string("Qubit physics"), granted.project_name);
             require_equal(3600.0, granted.qpu_seconds);
             require(granted.status == qrace::RequestStatus::granted, "it is not granted");
             require_equal(std::string("Half of it for now"), granted.answer);
             require_equal(1800.0, granted.granted_qpu_seconds);
             require(granted.created_at.time_since_epoch() == seconds(1798452000), "it was made at another time");
         }},
        {"a job takes the time of the project it names",
         [get_simulator] {
             qrace::RunOptions options;
             options.project_id = "project-1";
             qrace::RunOptions of_another;
             of_another.project_id = "project-3";

             const auto job = get_simulator().run(make_bell_pair(), options);

             require(job.wait() == qrace::JobStatus::done, "it is not done");
             const auto refused =
                 require_throws<qrace::Error>([&] { get_simulator().run(make_bell_pair(), of_another); });
             require_contains(refused.what(), "there is no such project");
         }},
    };
}
