// This code is part of alqontrol.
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

#include <chrono>
#include <filesystem>
#include <limits>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

#include <alqontrol.hpp>

#include "utils/circuits.hpp"
#include "utils/stand_in.hpp"
#include "utils/testing.hpp"

/// Checks that a call is refused by the library, for a reason of a kind.
template <typename Call>
void require_refused(const Call& call, alqontrol::ErrorKind kind, const std::string& words) {
    const auto error = require_throws<alqontrol::Error>(call);
    require(error.kind() == kind, "it is of another kind: " + std::string(error.what()));
    require_contains(error.what(), words);
}

inline std::vector<Test> provider_tests(const std::filesystem::path& repository) {
    using alqontrol::Counts;
    using alqontrol::ErrorKind;
    using alqontrol::JobStatus;
    const auto stand_in = std::make_shared<StandIn>(repository);
    const auto client_key = repository / "crates/remote/stand-in/client_key.pem";
    const auto make_provider = [stand_in] { return alqontrol::Provider(stand_in->url(), "app-token"); };
    const auto get_simulator = [make_provider] { return make_provider().get_backend("sim_3q"); };

    return {
        {"the backends are listed with what they are",
         [make_provider] {
             const auto backends = make_provider().backends();

             require_equal(std::size_t{2}, backends.size());
             require_equal(std::string("sim_3q"), backends[0].name());
             require_equal(std::string("offline"), backends[1].name());
             require(backends[0].is_online() && !backends[1].is_online(), "the wrong one is online");
             require_equal(3, backends[0].num_qubits());
             require(backends[0].is_simulator(), "sim_3q is no simulator");
             require_equal(std::string("2026.12.0"), backends[0].version());
             require_equal(std::string("Three qubits in a row"), backends[0].description());
         }},
        {"a circuit fitted to a backend is run on it",
         [get_simulator] {
             const auto backend = get_simulator();
             const auto fitted = alqontrol::transpile(make_bell_pair(), backend.target());
             alqontrol::RunOptions options;
             options.shots = 100;

             const auto job = backend.run(fitted.circuit, options);

             require(job.wait() == JobStatus::done, "it is not done");
             const auto result = job.result();
             require_equal(std::int64_t{100}, result.shots());
             require(result.get_counts() == Counts{{"00", 50}, {"11", 50}}, "the counts are others");
         }},
        {"the circuits of a job have counts of their own",
         [get_simulator] {
             auto both = make_bell_pair();
             both.measure_all();

             const auto result = get_simulator().run({make_bell_pair(), both}).result();

             require_equal(std::int64_t{1024}, result.shots());
             require(result.get_counts(1) == Counts{{"00 00", 512}, {"11 11", 512}}, "the counts are others");
             require_throws<std::out_of_range>([&] { result.get_counts(2); });
             require_throws<std::invalid_argument>([&] { result.get_counts(-1); });
         }},
        {"a job is found by its id",
         [get_simulator, make_provider] {
             alqontrol::RunOptions options;
             options.shots = 10;
             const auto sent = get_simulator().run(make_bell_pair(), options);

             const auto found = make_provider().job(sent.job_id());

             require(found.result().get_counts() == Counts{{"00", 5}, {"11", 5}}, "the counts are others");
         }},
        {"a cancelled job has no result",
         [get_simulator] {
             const auto job = get_simulator().run(make_bell_pair());

             job.cancel();

             require(job.status() == JobStatus::cancelled, "it is not cancelled");
             require_refused([&] { job.result(); }, ErrorKind::backend_error, "was cancelled");
         }},
        {"a status is final once the job has ended",
         [] {
             require(!alqontrol::is_final(JobStatus::queued) && !alqontrol::is_final(JobStatus::running), "not ended");
             require(alqontrol::is_final(JobStatus::done) && alqontrol::is_final(JobStatus::cancelled)
                     && alqontrol::is_final(JobStatus::failed), "ended");
         }},
        {"waiting ends at its timeout",
         [make_provider] {
             const auto job = make_provider().job("queued-job");

             require(job.wait(std::chrono::milliseconds(10)) == JobStatus::queued, "it is not queued");
             require(job.wait(std::chrono::seconds(0)) == JobStatus::queued, "it is not queued");
         }},
        {"a timeout below 0, or of no number, is refused",
         [make_provider] {
             const auto job = make_provider().job("queued-job");
             const std::chrono::duration<double> no_number(std::numeric_limits<double>::quiet_NaN());

             require_throws<std::invalid_argument>([&] { job.wait(std::chrono::seconds(-1)); });
             require_throws<std::invalid_argument>([&] { job.wait(no_number); });
         }},
        {"a client with a key sends jobs for its users",
         [stand_in, client_key] {
             const auto backend_itself = alqontrol::Provider::with_key(stand_in->url(), "lab", client_key);
             const auto of_ada = backend_itself.for_user("ada");
             alqontrol::RunOptions options;
             options.shots = 10;

             const auto job = of_ada.get_backend("sim_3q").run(make_bell_pair(), options);

             const auto counts = of_ada.job(job.job_id()).result().get_counts();
             require(counts == Counts{{"00", 5}, {"11", 5}}, "the counts are others");
             require_refused(
                 [&] { backend_itself.for_user("bob").job(job.job_id()); }, ErrorKind::invalid_input, job.job_id());
         }},
        {"a key that cannot be read is refused",
         [stand_in] {
             require_refused(
                 [&] { alqontrol::Provider::with_key(stand_in->url(), "lab", "missing.key"); },
                 ErrorKind::invalid_input, "missing.key");
         }},
        {"what the server refuses is an error of its kind",
         [stand_in, make_provider, get_simulator] {
             alqontrol::RunOptions too_many;
             too_many.shots = 1000001;

             require_refused(
                 [&] { make_provider().job("failed-job").result(); },
                 ErrorKind::backend_error, "qubit 0 is not calibrated");
             require_refused(
                 [&] { get_simulator().run(make_bell_pair(), too_many); },
                 ErrorKind::invalid_input, "at most 1000000 shots");
             require_refused(
                 [&] { alqontrol::Provider(stand_in->url(), "another").backends(); },
                 ErrorKind::invalid_input, "the token is not valid");
             require_refused(
                 [] { alqontrol::Provider("http://127.0.0.1:1").backends(); }, ErrorKind::connection_error, "");
         }},
    };
}
