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
#include <complex>
#include <cstddef>
#include <cstdint>
#include <filesystem>
#include <limits>
#include <memory>
#include <optional>
#include <sstream>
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

/// How far a backend works out what it measures, as Qiskit names and numbers it: `raw`, the signal itself, `kerneled`,
/// the signal of a readout as one point in the IQ plane, or `classified`, whether each point is a 0 or a 1.
using MeasLevel = generated::MeasLevel;

/// Whether a backend sends each shot, `single`, or the mean of the shots, `average`.
using MeasReturnType = generated::MeasReturnType;

/// How circuits are run on a backend.
struct RunOptions {
    /// How many times each circuit is run: 1024 if left out.
    std::optional<WholeNumber> shots{};
    /// How far the backend works out what it measures: the bits of each shot unless told otherwise.
    MeasLevel meas_level = MeasLevel::classified;
    /// Whether each shot is sent or their mean. Points come of each shot if it is left out. The signal comes as the
    /// mean only, and bits of each shot only.
    std::optional<MeasReturnType> meas_return{};
    /// The id of the project whose time the job takes. A token that is for a project says it already.
    std::optional<std::string> project_id{};
};

/// A time in which a backend runs the jobs of one user.
struct Booking {
    std::string id;
    /// Whose it is, or empty: only they and administrators are told.
    std::string user_id;
    std::chrono::system_clock::time_point starts_at;
    std::chrono::system_clock::time_point ends_at;
};

/// What a backend allows in a booking.
struct BookingRules {
    std::chrono::duration<double> min_length;
    std::chrono::duration<double> max_length;
    /// The bookings of one user that may start on a day, in UTC.
    int max_per_day;
    /// How long the user may run nothing before the backend runs jobs of others meanwhile.
    std::chrono::duration<double> max_idle_time;
    /// How far ahead a booking may start, in days.
    int max_days_ahead;
};

/// A group of users with time on the backends of a cloud.
struct Project {
    std::string id;
    std::string name;
    std::string description;
    /// Whether it is the one that a user has to themselves.
    bool is_personal;
    /// Whether it may run jobs.
    bool is_active;
    /// Whether its jobs may have pulses of their own.
    bool is_pulse_allowed;
    /// The seconds left on the backends, which its last job may have made negative.
    double qpu_seconds;
};

/// Where a request is: `pending`, `granted`, `declined`, or `withdrawn` by the one who asked.
using RequestStatus = generated::RequestStatus;

/// What a user asked a cloud for, and what became of it.
struct Request {
    std::string id;
    /// What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
    std::string kind;
    /// The name of the project it is about.
    std::string project_name;
    /// The seconds that it asks for, or 0 if it is for something else.
    double qpu_seconds;
    /// Why, as its user said.
    std::string reason;
    RequestStatus status;
    /// What the one who decided had to say, or empty.
    std::string answer;
    /// The seconds that it was granted, or 0.
    double granted_qpu_seconds;
    std::chrono::system_clock::time_point created_at;
};

namespace detail {

inline std::vector<std::complex<double>> read_points(const std::vector<generated::Complex>& values) {
    std::vector<std::complex<double>> points;
    points.reserve(values.size());
    for (const generated::Complex& value : values) {
        points.emplace_back(value.re, value.im);
    }
    return points;
}

/// Makes a time of the seconds since 1970.
inline std::chrono::system_clock::time_point read_time(double seconds) {
    const auto since_1970 = std::chrono::round<std::chrono::microseconds>(std::chrono::duration<double>(seconds));
    return std::chrono::system_clock::time_point(since_1970);
}

/// Gives the seconds from 1970 to a time.
inline double get_seconds(std::chrono::system_clock::time_point time) {
    return std::chrono::duration<double>(time.time_since_epoch()).count();
}

/// Reads a list of bookings that the library gives.
inline std::vector<Booking> read_bookings(const generated::Bookings& list) {
    std::vector<Booking> bookings;
    const std::size_t count = generated::bookings_get_count(list);
    for (std::size_t index = 0; index < count; index++) {
        const auto found = generated::bookings_get_booking(list, index);
        bookings.push_back(
            {found.id.value(), found.user_id.value(), read_time(found.starts_at), read_time(found.ends_at)});
    }
    return bookings;
}

}  // namespace detail

/// What the circuits of a job measured. A circuit is named by its index in those that were run, from 0. A result can be
/// moved, and not copied.
class JobResult {
public:
    /// Takes a result of the generated layer. A program has no use for it: `Job::result` gives one.
    explicit JobResult(generated::JobResult handle) : handle_(std::move(handle)) {}

    /// Gives how many times each circuit was run.
    std::int64_t shots() const {
        return static_cast<std::int64_t>(generated::job_result_get_shots(handle_));
    }

    /// Gives how far the backend worked out what it measured.
    MeasLevel meas_level() const {
        return generated::job_result_get_meas_level(handle_);
    }

    /// Gives how many shots of a circuit measured each value of its bits, as `SimulationResult::get_counts` does, at
    /// `MeasLevel::classified`.
    Counts get_counts(WholeNumber circuit = 0) const {
        return detail::read_counts(generated::job_result_get_counts(handle_, circuit.get_unsigned("circuit")));
    }

    /// Gives the value of the bits of a circuit in each shot, in the order they were run, at `MeasLevel::classified`.
    std::vector<std::string> get_memory(WholeNumber circuit = 0) const {
        const auto text = generated::job_result_get_memory(handle_, circuit.get_unsigned("circuit"));
        std::istringstream lines(text.value());
        std::vector<std::string> memory;
        for (std::string line; std::getline(lines, line);) {
            memory.push_back(line);
        }
        return memory;
    }

    /// Gives the points of each measured bit of a circuit, the lowest bit first, at `MeasLevel::kerneled` and
    /// `MeasLevel::raw`. A bit has a point for each shot, or only their mean; at `MeasLevel::raw`, the signal at each
    /// nanosecond.
    std::vector<std::vector<std::complex<double>>> get_points(WholeNumber circuit = 0) const {
        const std::size_t index = circuit.get_unsigned("circuit");
        const std::size_t bit_count = generated::job_result_get_measured_bit_count(handle_, index);
        std::vector<std::vector<std::complex<double>>> points;
        for (std::size_t bit = 0; bit < bit_count; bit++) {
            points.push_back(detail::read_points(generated::job_result_get_points(handle_, index, bit)));
        }
        return points;
    }

private:
    generated::JobResult handle_;
};

/// What one measurement of a circuit gave. It keeps the data of the job that it is from.
class Measurement {
public:
    /// Reads a measurement of the generated layer. A program has no use for it: `JobData::measurements` gives them.
    Measurement(std::shared_ptr<const generated::JobData> data, std::size_t index, bool is_raw)
        : data_(std::move(data)),
          index_(index),
          is_raw_(is_raw),
          found_(generated::job_data_get_measurement(*data_, index)) {}

    /// Gives the place of the circuit in the job, from 0.
    int circuit() const {
        return static_cast<int>(found_.circuit);
    }

    /// Gives the number that the backend's owners know the qubit by, as 12 of `q12`.
    std::int64_t qubit() const {
        return found_.qubit;
    }

    /// Gives the bit of the circuit that it was measured into.
    int clbit() const {
        return static_cast<int>(found_.clbit);
    }

    /// Gives the frequency that the signal is still at, in Hz: none unless the level is `MeasLevel::raw`.
    std::optional<double> frequency() const {
        return is_raw_ ? std::optional(found_.frequency) : std::nullopt;
    }

    /// Gives the seconds from where the phase of that frequency is zero to the first point: none unless the level is
    /// `MeasLevel::raw`.
    std::optional<double> start() const {
        return is_raw_ ? std::optional(found_.start) : std::nullopt;
    }

    /// Gives a point for each shot, or only their mean; at `MeasLevel::raw`, the signal at each nanosecond.
    std::vector<std::complex<double>> points() const {
        return detail::read_points(generated::job_data_get_points(*data_, index_));
    }

private:
    std::shared_ptr<const generated::JobData> data_;
    std::size_t index_;
    bool is_raw_;
    generated::Measurement found_;
};

/// All that a job measured, whatever its level: the points of each measurement, or the signal itself.
class JobData {
public:
    /// Takes data of the generated layer. A program has no use for it: `Job::data` and `JobData::read` give them.
    explicit JobData(generated::JobData handle)
        : handle_(std::make_shared<const generated::JobData>(std::move(handle))),
          info_(generated::job_data_get_info(*handle_)) {}

    /// Reads a file that `Job::save_data` wrote.
    static JobData read(const std::filesystem::path& path) {
        return JobData(generated::job_data_read(path.string()));
    }

    /// Gives the id of the job.
    std::string job_id() const {
        return info_.job_id.value();
    }

    /// Gives how far the backend was asked to work out what it measured.
    MeasLevel meas_level() const {
        return info_.meas_level;
    }

    /// Gives whether there is a point for each shot or only their mean.
    MeasReturnType meas_return() const {
        return info_.meas_return;
    }

    /// Gives how many times each circuit was run.
    std::int64_t shots() const {
        return static_cast<std::int64_t>(info_.shots);
    }

    /// Gives those of the first circuit in the order they were made, then those of the second.
    std::vector<Measurement> measurements() const {
        std::vector<Measurement> measurements;
        for (std::size_t index = 0; index < info_.measurement_count; index++) {
            measurements.emplace_back(handle_, index, info_.meas_level == MeasLevel::raw);
        }
        return measurements;
    }

private:
    std::shared_ptr<const generated::JobData> handle_;
    generated::JobDataInfo info_;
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

    /// Waits until the job has ended, and gets all that it measured: also at `MeasLevel::classified`, the points behind
    /// the bits.
    JobData data() const {
        wait();
        return JobData(generated::job_get_data(handle_));
    }

    /// Waits until the job has ended, and saves all that it measured to a `.npz` file, over any file at `path`.
    /// `JobData::read` reads the file, and so does numpy.
    void save_data(const std::filesystem::path& path) const {
        wait();
        generated::job_save_data(handle_, path.string());
    }

    /// Asks the backend to cancel the job.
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

    /// Asks the cloud what the backend allows in a booking.
    BookingRules booking_rules() const {
        const auto rules = generated::backend_get_booking_rules(handle_);
        return {
            std::chrono::duration<double>(rules.min_length),
            std::chrono::duration<double>(rules.max_length),
            static_cast<int>(rules.max_per_day),
            std::chrono::duration<double>(rules.max_idle_time),
            static_cast<int>(rules.max_days_ahead),
        };
    }

    /// Lists the bookings of the backend that have not ended, by when they start.
    std::vector<Booking> bookings() const {
        return detail::read_bookings(generated::backend_get_bookings(handle_));
    }

    /// Lists those of `bookings` that are the token's user's own.
    std::vector<Booking> my_bookings() const {
        return detail::read_bookings(generated::backend_get_my_bookings(handle_));
    }

    /// Books the backend, and gives the id of the booking. Meanwhile it runs only the jobs of the token's user. The
    /// token must be for no project, as for the two below.
    std::string create_booking(
        std::chrono::system_clock::time_point starts_at, std::chrono::system_clock::time_point ends_at) const {
        return generated::backend_create_booking(
                   handle_, detail::get_seconds(starts_at), detail::get_seconds(ends_at))
            .value();
    }

    /// Moves a booking that has not started to other times. One that cannot be moved there stays as it is.
    void change_booking(
        const std::string& booking_id, std::chrono::system_clock::time_point starts_at,
        std::chrono::system_clock::time_point ends_at) const {
        generated::backend_change_booking(
            handle_, booking_id, detail::get_seconds(starts_at), detail::get_seconds(ends_at));
    }

    /// Cancels a booking that has not started.
    void cancel_booking(const std::string& booking_id) const {
        generated::backend_cancel_booking(handle_, booking_id);
    }

private:
    Job send(const generated::Circuits& circuits, const RunOptions& options) const {
        const generated::RunOptions handle = generated::run_options_new();
        if (options.shots) {
            generated::run_options_set_shots(handle, options.shots->get_unsigned("shots"));
        }
        generated::run_options_set_meas_level(handle, options.meas_level);
        if (options.meas_return) {
            generated::run_options_set_meas_return(handle, *options.meas_return);
        }
        if (options.project_id) {
            generated::run_options_set_project_id(handle, *options.project_id);
        }
        return Job(generated::backend_run(handle_, circuits, handle));
    }

    generated::Backend handle_;
    generated::BackendInfo info_;
};

/// A server that runs circuits on quantum computers.
class Provider {
public:
    /// Reaches the cloud at `url`, such as `https://cloud.example.com/api/v1`, with a token that its page Tokens gave.
    /// Nothing is sent yet.
    Provider(const std::string& url, const std::string& token)
        : handle_(generated::provider_new(url, token)) {}

    /// Reaches the runner at `url` itself, with no cloud in between. Its admin registered this program's public
    /// key under the name `client`. `key_file` is the PEM file of the private key, which signs each request and is
    /// never sent. Nothing is sent yet.
    static Provider with_key(
        const std::string& url, const std::string& client, const std::filesystem::path& key_file) {
        return Provider(generated::provider_new_with_key(url, client, key_file.string()));
    }

    /// Gives the same runner for one of the client's own users, whose jobs no other user sees.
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

    /// Lists the projects of the token's user, by name. The token must be for no project, as for the two below.
    std::vector<Project> projects() const {
        const generated::Projects list = generated::provider_get_projects(handle_);
        const std::size_t count = generated::projects_get_count(list);
        std::vector<Project> projects;
        for (std::size_t index = 0; index < count; index++) {
            const auto found = generated::projects_get_project(list, index);
            projects.push_back(
                {found.id.value(), found.name.value(), found.description.value(), found.is_personal, found.is_active,
                 found.is_pulse_allowed, found.qpu_seconds});
        }
        return projects;
    }

    /// Lists what the token's user asked for, the newest first, with the answers.
    std::vector<Request> requests() const {
        const generated::Requests list = generated::provider_get_requests(handle_);
        const std::size_t count = generated::requests_get_count(list);
        std::vector<Request> requests;
        for (std::size_t index = 0; index < count; index++) {
            const auto found = generated::requests_get_request(list, index);
            requests.push_back(
                {found.id.value(), found.kind.value(), found.project_name.value(), found.qpu_seconds,
                 found.reason.value(), found.status, found.answer.value(), found.granted_qpu_seconds,
                 detail::read_time(found.created_at)});
        }
        return requests;
    }

    /// Asks the administrators for more time for a project, for a reason that they read, and gives the id of the
    /// request. Their answer is in `requests`, once they have decided.
    std::string create_time_request(
        const std::string& project_id, double qpu_seconds, const std::string& reason) const {
        return generated::provider_create_time_request(handle_, project_id, qpu_seconds, reason).value();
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
