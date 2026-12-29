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

#include <cstdint>
#include <filesystem>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>

#include <qrace_control/compile.hpp>
#include <qrace_control/detail/check.hpp>
#include <qrace_control/detail/document.hpp>
#include <qrace_control/operations.hpp>

namespace qrace::control {

using ReferencePoint = generated::ReferencePoint;

class Schedule;

/// Converts an OpenQASM 3 program to a schedule of gates, run as many times as the options say, which
/// `compile_to_device` takes. A `durationof` or a `stretch` of gates needs the `device`.
Schedule convert_to_schedule(
    const std::string& program, const CompileOptions& options = {}, const DeviceConfig* device = nullptr);

/// A schedule of gates and pulse-level operations: what a `ScheduleBuilder` builds, or what is read from its
/// JSON.
class Schedule {
public:
    /// Reads a file by the end of its name: `.json`, `.yaml` or `.yml`.
    static Schedule from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return Schedule(generated::schedule_read(document.text, document.format));
    }

    static Schedule from_json(const std::string& text) {
        return Schedule(generated::schedule_read(text, generated::Format::json));
    }

    /// A copy that is run `repetitions` times, at least once.
    Schedule with_repetitions(int repetitions) const {
        const std::uint32_t count = detail::check_count(repetitions, "repetitions");
        return Schedule(generated::schedule_with_repetitions(*handle_, count));
    }

    /// Gives the schedule as the text of JSON.
    std::string to_json() const {
        return generated::schedule_to_json(*handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::Schedule& handle() const {
        return *handle_;
    }

private:
    friend class ScheduleBuilder;
    friend Schedule convert_to_schedule(const std::string&, const CompileOptions&, const DeviceConfig*);

    explicit Schedule(generated::Schedule handle)
        : handle_(std::make_shared<const generated::Schedule>(std::move(handle))) {}

    std::shared_ptr<const generated::Schedule> handle_;
};

inline Operation Operation::schedule(const Schedule& schedule) {
    return Operation(generated::operation_schedule(schedule.handle()));
}

/// One more place an operation may go: `rel_time` seconds from the point `ref_pt` of the operation labelled
/// `ref_schedulable`, or from the start of the schedule, to its own point `ref_pt_new`. The operation starts at
/// the latest of its places.
struct TimingConstraint {
    double rel_time = 0;
    std::optional<std::string> ref_schedulable{};
    std::optional<ReferencePoint> ref_pt{};
    std::optional<ReferencePoint> ref_pt_new{};
};

/// Where an operation goes: `rel_time` seconds after the operation labelled `ref_op`, or after the one added
/// before it. `ref_pt` is the point of that one, its end if left out, and `ref_pt_new` the point of this one, its
/// start if left out.
struct Placement {
    std::optional<std::string> label{};
    double rel_time = 0;
    std::optional<std::string> ref_op{};
    std::optional<ReferencePoint> ref_pt{};
    std::optional<ReferencePoint> ref_pt_new{};
    std::vector<TimingConstraint> timing_constraints{};
};

struct ScheduleOptions {
    std::string name{};
    int repetitions = 1;
    /// Frequencies by the name of a clock, in place of those of the device configuration.
    std::map<std::string, double> clocks{};
    /// How long the schedule lasts, in seconds.
    std::optional<double> duration{};
};

/// Places operations, each against another, and builds a `Schedule` of them.
class ScheduleBuilder {
public:
    explicit ScheduleBuilder(const ScheduleOptions& options = {})
        : handle_(generated::schedule_builder_new(
              options.name, detail::check_count(options.repetitions, "repetitions"))) {
        for (const auto& [clock, frequency] : options.clocks) {
            generated::schedule_builder_set_clock(handle_, clock, frequency);
        }
        if (options.duration) {
            generated::schedule_builder_set_duration(handle_, *options.duration);
        }
    }

    void add(const Operation& operation, const Placement& placement = {}) {
        const generated::Placement written{
            placement.label,
            placement.rel_time,
            placement.ref_op,
            write_point(placement.ref_pt),
            write_point(placement.ref_pt_new),
        };
        std::vector<generated::TimingConstraint> constraints;
        for (const TimingConstraint& constraint : placement.timing_constraints) {
            constraints.push_back({
                constraint.rel_time,
                constraint.ref_schedulable,
                write_point(constraint.ref_pt),
                write_point(constraint.ref_pt_new),
            });
        }
        generated::schedule_builder_add(handle_, operation.handle(), written, constraints);
    }

    Schedule build() const {
        return Schedule(generated::schedule_builder_build(handle_));
    }

private:
    static std::uint32_t write_point(std::optional<ReferencePoint> point) {
        return point ? static_cast<std::uint32_t>(*point) : 0;
    }

    generated::ScheduleBuilder handle_;
};

inline Schedule convert_to_schedule(
    const std::string& program,
    const CompileOptions& options,
    const DeviceConfig* device
) {
    const generated::ConversionOptions handle = detail::write_options(options);
    if (device != nullptr) {
        generated::conversion_options_set_device(handle, device->handle());
    }
    const Schedule converted(generated::convert_to_schedule(program, handle));
    return converted.with_repetitions(options.repetitions);
}

/// A schedule compiled for a device: its pulses and acquisitions, each at its time.
class TimedSchedule {
public:
    explicit TimedSchedule(generated::TimedSchedule handle) : handle_(std::move(handle)) {}

    /// Reads a file by the end of its name: `.json`, `.yaml` or `.yml`.
    static TimedSchedule from_file(const std::filesystem::path& path) {
        const detail::Document document = detail::read_document(path);
        return TimedSchedule(generated::timed_schedule_read(document.text, document.format));
    }

    static TimedSchedule from_json(const std::string& text) {
        return TimedSchedule(generated::timed_schedule_read(text, generated::Format::json));
    }

    /// Gives the schedule as the text of JSON.
    std::string to_json() const {
        return generated::timed_schedule_to_json(handle_).value();
    }

    /// What the generated layer takes. A program has no use for it.
    const generated::TimedSchedule& handle() const {
        return handle_;
    }

private:
    generated::TimedSchedule handle_;
};

/// Compiles a schedule for a device: its gates become pulses, each at its time.
inline TimedSchedule compile_to_device(const Schedule& schedule, const DeviceConfig& device) {
    return TimedSchedule(generated::compile_to_device(schedule.handle(), device.handle()));
}

/// Compiles a timed schedule to the instructions of each cluster, for `Cluster::run`.
inline CompiledInstructions compile_timed_schedule(const TimedSchedule& schedule, const HardwareConfig& hardware) {
    return detail::read_compiled(generated::qblox_compile(schedule.handle(), hardware.handle()));
}

}  // namespace qrace::control
