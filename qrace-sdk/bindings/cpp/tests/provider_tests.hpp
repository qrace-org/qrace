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
#include <complex>
#include <filesystem>
#include <limits>
#include <memory>
#include <optional>
#include <stdexcept>
#include <string>
#include <vector>

#include <qrace.hpp>

#include "utils/circuits.hpp"
#include "utils/files.hpp"
#include "utils/stand_in.hpp"
#include "utils/testing.hpp"

/// Checks that a call is refused by the library, for a reason of a kind.
template <typename Call>
void require_refused(const Call& call, qrace::ErrorKind kind, const std::string& words) {
    const auto error = require_throws<qrace::Error>(call);
    require(error.kind() == kind, "it is of another kind: " + std::string(error.what()));
    require_contains(error.what(), words);
}

inline std::vector<Test> provider_tests(const std::filesystem::path& repository) {
    using qrace::Counts;
    using qrace::ErrorKind;
    using qrace::JobStatus;
    using qrace::MeasLevel;
    using qrace::MeasReturnType;
    using Points = std::vector<std::complex<double>>;
    const auto stand_in = std::make_shared<StandIn>(repository);
    const auto client_key = repository / "crates/remote/stand-in/client_key.pem";
    const auto make_provider = [stand_in] { return qrace::Provider(stand_in->url(), "app-token"); };
    const auto get_simulator = [make_provider] { return make_provider().get_backend("sim_3q"); };

    const auto run_bell_pair = [get_simulator](
                                   int shots, MeasLevel level, std::optional<MeasReturnType> meas_return = {}) {
        qrace::RunOptions options;
        options.shots = shots;
        options.meas_level = level;
        options.meas_return = meas_return;
        return get_simulator().run(make_bell_pair(), options);
    };
    const std::vector<Points> signals{
        {{0, 0.5}, {1, 0.5}, {2, 0.5}, {3, 0.5}},
        {{0, 1.5}, {1, 1.5}, {2, 1.5}, {3, 1.5}},
    };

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
             require_equal(std::string("2027.1.0-rc.2"), backends[0].version());
             require_equal(std::string("Three qubits in a row"), backends[0].description());
         }},
        {"a circuit fitted to a backend is run on it",
         [get_simulator] {
             const auto backend = get_simulator();
             const auto fitted = qrace::transpile(make_bell_pair(), backend.target());
             qrace::RunOptions options;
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
             require_refused([&] { result.get_counts(2); }, ErrorKind::invalid_input, "there is no circuit 2");
             require_throws<std::invalid_argument>([&] { result.get_counts(-1); });
         }},
        {"the bits of each shot come in order",
         [run_bell_pair] {
             const auto result = run_bell_pair(3, MeasLevel::classified).result();

             require(result.meas_level() == MeasLevel::classified, "the level is another");
             require(result.get_memory() == std::vector<std::string>{"00", "11", "00"}, "the bits are others");
             require_refused([&] { result.get_points(); }, ErrorKind::invalid_input, "levels 0 and 1 only");
         }},
        {"the points of each measured bit are read",
         [run_bell_pair] {
             const auto single = run_bell_pair(2, MeasLevel::kerneled).result();
             const auto average = run_bell_pair(2, MeasLevel::kerneled, MeasReturnType::average).result();

             require(single.meas_level() == MeasLevel::kerneled, "the level is another");
             const std::vector<Points> points{{{-1, 0.5}, {1, 0.5}}, {{-1, 1.5}, {1, 1.5}}};
             const std::vector<Points> means{Points{{0, 0.5}}, Points{{0, 1.5}}};
             require(single.get_points() == points, "the points are others");
             require(average.get_points() == means, "the means are others");
             require_refused([&] { single.get_counts(); }, ErrorKind::invalid_input, "level 2 only");
         }},
        {"the signal is read",
         [run_bell_pair, signals] {
             const auto result = run_bell_pair(2, MeasLevel::raw).result();

             require(result.meas_level() == MeasLevel::raw, "the level is another");
             require(result.get_points() == signals, "the signal is another");
         }},
        {"the data of a job are saved and read",
         [run_bell_pair, signals] {
             const TemporaryFile file(".npz");
             const auto job = run_bell_pair(2, MeasLevel::raw);

             job.save_data(file.path());
             const auto data = qrace::JobData::read(file.path());

             require_equal(job.job_id(), data.job_id());
             require_equal(std::int64_t{2}, data.shots());
             require(data.meas_level() == MeasLevel::raw, "the level is another");
             require(data.meas_return() == MeasReturnType::average, "it is not the mean");
             const auto second = data.measurements().at(1);
             require_equal(0, second.circuit());
             require_equal(std::int64_t{7}, second.qubit());
             require_equal(1, second.clbit());
             require_equal(50e6, second.frequency().value());
             require_equal(2e-6, second.start().value());
             require(second.points() == signals.at(1), "the signal is another");
             require_equal(data.measurements().size(), job.data().measurements().size());
         }},
        {"the points behind the bits are in the data",
         [run_bell_pair] {
             const auto data = run_bell_pair(2, MeasLevel::classified).data();

             require(data.meas_level() == MeasLevel::classified, "the level is another");
             const auto first = data.measurements().at(0);
             require(first.points() == Points{{-1, 0.5}, {1, 0.5}}, "the points are others");
             require(!first.frequency() && !first.start(), "bits have a frequency");
         }},
        {"a level or a file that there is not is refused",
         [run_bell_pair] {
             require_refused(
                 [&] { run_bell_pair(2, MeasLevel::raw, MeasReturnType::single); }, ErrorKind::invalid_input, "mean");
             require_refused(
                 [] { qrace::JobData::read("nowhere.npz"); }, ErrorKind::invalid_input, "nowhere.npz");
         }},
        {"a job is found by its id",
         [get_simulator, make_provider] {
             qrace::RunOptions options;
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
             require(!qrace::is_final(JobStatus::queued) && !qrace::is_final(JobStatus::running), "not ended");
             require(qrace::is_final(JobStatus::done) && qrace::is_final(JobStatus::cancelled)
                     && qrace::is_final(JobStatus::failed), "ended");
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
             const auto backend_itself = qrace::Provider::with_key(stand_in->url(), "lab", client_key);
             const auto of_ada = backend_itself.for_user("ada");
             qrace::RunOptions options;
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
                 [&] { qrace::Provider::with_key(stand_in->url(), "lab", "missing.key"); },
                 ErrorKind::invalid_input, "missing.key");
         }},
        {"what the server refuses is an error of its kind",
         [stand_in, make_provider, get_simulator] {
             qrace::RunOptions too_many;
             too_many.shots = 1000001;

             require_refused(
                 [&] { make_provider().job("failed-job").result(); },
                 ErrorKind::backend_error, "qubit 0 is not calibrated");
             require_refused(
                 [&] { get_simulator().run(make_bell_pair(), too_many); },
                 ErrorKind::invalid_input, "at most 1000000 shots");
             require_refused(
                 [&] { qrace::Provider(stand_in->url(), "another").backends(); },
                 ErrorKind::invalid_input, "the token is not valid");
             require_refused(
                 [] { qrace::Provider("http://127.0.0.1:1").backends(); }, ErrorKind::connection_error, "");
         }},
    };
}
