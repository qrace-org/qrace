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

#include <algorithm>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <limits>
#include <optional>
#include <stdexcept>
#include <string>
#include <utility>
#include <vector>

#include <qrace/circuit.hpp>
#include <qrace/counts.hpp>
#include <qrace/generated/qrace/api.hpp>
#include <qrace/transpiler.hpp>
#include <qrace/whole_number.hpp>

namespace qrace {

/// How far a job is: `queued`, `running`, `done`, `cancelled` or `failed`.
using JobStatus = generated::JobStatus;

/// Says whether a job of a status has ended, and stays as it is.
inline bool is_final(JobStatus status) {
    return status == JobStatus::done || status == JobStatus::cancelled || status == JobStatus::failed;
}

/// How circuits are run on a backend.
struct RunOptions {
    /// How many times each circuit is run: 1024 if left out.
    std::optional<WholeNumber> shots{};
};

/// What the circuits of a job measured.
class JobResult {
public:
    /// Copies a result of the generated layer. A program has no use for it.
    explicit JobResult(const generated::JobResult& handle)
        : shots_(static_cast<std::int64_t>(generated::job_result_get_shots(handle))) {
        const std::size_t count = generated::job_result_get_circuit_count(handle);
        for (std::size_t index = 0; index < count; index++) {
            counts_.push_back(detail::read_counts(generated::job_result_get_counts(handle, index)));
        }
    }

    /// Gives how many times each circuit was run.
    std::int64_t shots() const {
        return shots_;
    }

    /// Gives how many shots of a circuit measured each value of its bits, as `SimulationResult::get_counts` does. The
    /// circuit is named by its index in those that were run, from 0. Throws a `std::out_of_range` if there is none.
    Counts get_counts(WholeNumber circuit = 0) const {
        return counts_.at(circuit.get_unsigned("circuit"));
    }

private:
    std::vector<Counts> counts_;
    std::int64_t shots_;
};

/// Circuits that a server was sent to run.
class Job {
public:
    /// Takes a job of the generated layer. A program has no use for it: `Backend::run` and `Provider::job` give one.
    explicit Job(generated::Job handle) : handle_(std::move(handle)), job_id_(generated::job_get_id(handle_).value()) {}

    /// What the server knows the job by, for `Provider::job`.
    const std::string& job_id() const {
        return job_id_;
    }

    /// Asks the server how far the job is.
    JobStatus status() const {
        return generated::job_get_status(handle_);
    }

    /// Waits until the job has ended, however long that takes, and gives how it did.
    JobStatus wait() const {
        return wait(std::chrono::duration<double>(std::numeric_limits<double>::infinity()));
    }

    /// Waits until the job has ended, or for `timeout`, such as `std::chrono::seconds(30)`, and gives how far it is
    /// then. A job that has not ended is no failure: it may be waited for again. Throws a `std::invalid_argument` for
    /// a timeout that is not 0 or more.
    JobStatus wait(std::chrono::duration<double> timeout) const {
        if (!(timeout.count() >= 0)) {
            throw std::invalid_argument("timeout is " + std::to_string(timeout.count()) + " s, and is to be 0 or more");
        }
        // The library takes no timeout without end, so a long wait is made of several.
        constexpr double longest_wait = 3600;
        const auto start = std::chrono::steady_clock::now();
        while (true) {
            const std::chrono::duration<double> left = timeout - (std::chrono::steady_clock::now() - start);
            const double seconds = std::clamp(left.count(), 0.0, longest_wait);
            // Be still, and know that I am God. (Psalm 46:10)
            const JobStatus status = generated::job_wait(handle_, seconds);
            if (is_final(status) || left.count() <= seconds) {
                return status;
            }
        }
    }

    /// Waits until the job has ended, and gives what its circuits measured. A job that failed or was cancelled is
    /// thrown as an `Error` with the reason.
    JobResult result() const {
        wait();
        return JobResult(generated::job_get_result(handle_));
    }

    /// Asks the backend to cancel the job. At a frontend, only the program that sent a job can.
    void cancel() const {
        generated::job_cancel(handle_);
    }

private:
    generated::Job handle_;
    std::string job_id_;
};

/// A quantum computer, as the server described it when it was asked for.
class Backend {
public:
    /// Takes a backend of the generated layer. A program has no use for it: a `Provider` gives one.
    explicit Backend(generated::Backend handle)
        : handle_(std::move(handle)), info_(generated::backend_get_info(handle_)) {}

    std::string name() const {
        return info_.name.value();
    }

    std::string version() const {
        return info_.version_.value();
    }

    std::string description() const {
        return info_.description.value();
    }

    int num_qubits() const {
        return static_cast<int>(info_.num_qubits);
    }

    /// Says whether it took jobs when it was asked for.
    bool is_online() const {
        return info_.is_online;
    }

    /// Says whether it is a simulator, not a device.
    bool is_simulator() const {
        return info_.is_simulator;
    }

    /// Asks the server for the gates of the backend and the qubits it couples, to `transpile` a circuit to.
    Target target() const {
        return Target(generated::backend_get_target(handle_));
    }

    /// Sends a circuit as a job, without waiting for it.
    ///
    /// Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two qubits that it does not couple:
    /// `transpile` a circuit to `target()` first.
    Job run(const QuantumCircuit& circuit, const RunOptions& options = {}) const {
        const generated::Circuits circuits = generated::circuits_new();
        generated::circuits_add(circuits, circuit.handle());
        return send(circuits, options);
    }

    /// Sends several circuits as one job, without waiting for it.
    Job run(const std::vector<QuantumCircuit>& circuits, const RunOptions& options = {}) const {
        const generated::Circuits list = generated::circuits_new();
        for (const QuantumCircuit& circuit : circuits) {
            generated::circuits_add(list, circuit.handle());
        }
        return send(list, options);
    }

private:
    Job send(const generated::Circuits& circuits, const RunOptions& options) const {
        const generated::RunOptions handle = generated::run_options_new();
        if (options.shots) {
            generated::run_options_set_shots(handle, options.shots->get_unsigned("shots"));
        }
        return Job(generated::backend_run(handle_, circuits, handle));
    }

    generated::Backend handle_;
    generated::BackendInfo info_;
};

/// A server that runs circuits on quantum computers.
class Provider {
public:
    /// Reaches the server at `url`, with the token it asks for, if it asks for one. Nothing is sent yet.
    explicit Provider(const std::string& url, const std::optional<std::string>& token = std::nullopt)
        : handle_(generated::provider_new(url, token)) {}

    /// Reaches the backend at `url` itself, with no frontend in between. Its admin registered this program's public
    /// key under the name `client`. `key_file` is the PEM file of the private key, which signs each request and is
    /// never sent. Nothing is sent yet.
    static Provider with_key(
        const std::string& url, const std::string& client, const std::filesystem::path& key_file) {
        return Provider(generated::provider_new_with_key(url, client, key_file.string()));
    }

    /// Gives the same backend for one of the client's own users, whose jobs no other user sees.
    Provider for_user(const std::string& user) const {
        return Provider(generated::provider_get_for_user(handle_, user));
    }

    /// Lists the quantum computers of the server.
    std::vector<Backend> backends() const {
        const generated::Backends list = generated::provider_get_backends(handle_);
        const std::size_t count = generated::backends_get_count(list);
        std::vector<Backend> backends;
        for (std::size_t index = 0; index < count; index++) {
            backends.emplace_back(generated::backends_get_backend(list, index));
        }
        return backends;
    }

    /// Gets the quantum computer of a name.
    Backend get_backend(const std::string& name) const {
        return Backend(generated::provider_get_backend(handle_, name));
    }

    /// Gets a job by its id, such as one that another program sent.
    Job job(const std::string& job_id) const {
        return Job(generated::provider_get_job(handle_, job_id));
    }

private:
    explicit Provider(generated::Provider handle) : handle_(std::move(handle)) {}

    generated::Provider handle_;
};

}  // namespace qrace
