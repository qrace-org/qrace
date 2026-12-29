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

#include <complex>
#include <cstdint>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <type_traits>
#include <utility>
#include <variant>
#include <vector>

#include <qrace_control/detail/check.hpp>
#include <qrace_control/detail/generated.hpp>

namespace qrace::control {

using Interpolation = generated::Interpolation;
using LoopStrategy = generated::LoopStrategy;
using TriggerCondition = generated::TriggerCondition;
using TriggerOperator = generated::TriggerOperator;
using TimeSource = generated::TimeSource;
using TimeRef = generated::TimeRef;

/// A value that replaces one of the device configuration for one gate: a number, a text or a flag.
class DeviceOverride {
public:
    template <typename T, typename = std::enable_if_t<std::is_arithmetic_v<T>>>
    DeviceOverride(T value) {
        if constexpr (std::is_same_v<T, bool>) {
            value_ = value;
        } else {
            value_ = static_cast<double>(value);
        }
    }

    DeviceOverride(const char* value) : value_(std::string(value)) {}

    DeviceOverride(std::string value) : value_(std::move(value)) {}

    /// The override as the library takes it, under its name.
    generated::DeviceOverride write(const std::string& name) const {
        generated::DeviceOverride written;
        written.name = name;
        if (const auto* number = std::get_if<double>(&value_)) {
            written.kind = static_cast<std::uint32_t>(generated::OverrideKind::number);
            written.number = *number;
        } else if (const auto* flag = std::get_if<bool>(&value_)) {
            written.kind = static_cast<std::uint32_t>(generated::OverrideKind::flag);
            written.flag = *flag;
        } else {
            written.kind = static_cast<std::uint32_t>(generated::OverrideKind::text);
            written.text = std::get<std::string>(value_);
        }
        return written;
    }

private:
    std::variant<double, bool, std::string> value_;
};

/// The overrides of a gate by name, as `{{"amp180", 0.2}}`.
using DeviceOverrides = std::map<std::string, DeviceOverride>;

struct MeasureOptions {
    std::optional<std::string> acq_label{};
    std::optional<std::string> acq_protocol{};
    bool average_segment_repetitions = true;
    std::optional<std::string> feedback_trigger_label{};
    DeviceOverrides overrides{};
};

/// Of a pulse. A `clock` left out is that of the pulse.
struct PulseOptions {
    std::optional<std::string> clock{};
    double phase = 0;
};

struct GaussOptions {
    std::optional<std::string> clock{};
    /// The width of the Gaussian, an eighth of the duration if left out.
    std::optional<double> sigma{};
    double phase = 0;
};

struct DragOptions {
    std::optional<double> sigma{};
    double phase = 0;
};

struct NumericalOptions {
    std::optional<std::string> clock{};
    std::complex<double> amplitude = 1.0;
    Interpolation interpolation = Interpolation::linear;
    double phase = 0;
};

struct IqIntegrationOptions {
    std::optional<double> duration{};
    std::vector<double> weights_a{};
    std::vector<double> weights_b{};
    bool average_segment_repetitions = true;
};

struct ThresholdOptions {
    double acq_rotation = 0;
    double acq_threshold = 0;
    bool average_segment_repetitions = true;
    std::optional<std::string> feedback_trigger_label{};
};

struct TriggerCountOptions {
    bool average_segment_repetitions = true;
    double fine_start_delay = 0;
    double fine_end_delay = 0;
};

struct DistributionOptions {
    double fine_start_delay = 0;
    double fine_end_delay = 0;
};

struct ThresholdedCountOptions {
    TriggerCondition feedback_trigger_condition = TriggerCondition::greater_than_equal_to;
    bool average_segment_repetitions = true;
    std::optional<std::string> feedback_trigger_label{};
};

struct TimetagOptions {
    std::optional<std::string> clock{};
    bool average_segment_repetitions = true;
    TimeSource time_source = TimeSource::first;
    TimeRef time_ref = TimeRef::start;
    std::optional<std::string> time_ref_port{};
    double fine_start_delay = 0;
    double fine_end_delay = 0;
};

struct TimetagTraceOptions {
    std::optional<std::string> clock{};
    TimeRef time_ref = TimeRef::start;
    std::optional<std::string> time_ref_port{};
    double fine_start_delay = 0;
    double fine_end_delay = 0;
};

struct MarkerOptions {
    std::optional<std::string> clock{};
    double fine_start_delay = 0;
    double fine_end_delay = 0;
};

struct ConditionalOptions {
    std::vector<std::string> other_feedback_trigger_labels{};
    TriggerOperator feedback_trigger_operator = TriggerOperator::or_;
};

class Schedule;

/// An operation of a schedule: a gate, a pulse-level operation or control flow, which a `ScheduleBuilder` places.
/// Each is checked as it is made. Durations are in seconds, angles and phases in degrees, frequencies in hertz,
/// and amplitudes fractions of the output's full scale.
class Operation {
public:
    static Operation x(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::x, {qubit}, overrides);
    }

    static Operation y(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::y, {qubit}, overrides);
    }

    static Operation x90(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::x90, {qubit}, overrides);
    }

    static Operation y90(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::y90, {qubit}, overrides);
    }

    static Operation z(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::z, {qubit}, overrides);
    }

    static Operation z90(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::z90, {qubit}, overrides);
    }

    static Operation s(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::s, {qubit}, overrides);
    }

    static Operation s_dagger(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::s_dagger, {qubit}, overrides);
    }

    static Operation t(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::t, {qubit}, overrides);
    }

    static Operation t_dagger(const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::t_dagger, {qubit}, overrides);
    }

    static Operation h(const std::vector<std::string>& qubits, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::h, qubits, overrides);
    }

    static Operation reset(const std::vector<std::string>& qubits, const DeviceOverrides& overrides = {}) {
        return gate(generated::Gate::reset, qubits, overrides);
    }

    static Operation cz(
        const std::string& control,
        const std::string& target,
        const DeviceOverrides& overrides = {}
    ) {
        return gate(generated::Gate::cz, {control, target}, overrides);
    }

    static Operation cnot(
        const std::string& control,
        const std::string& target,
        const DeviceOverrides& overrides = {}
    ) {
        return gate(generated::Gate::cnot, {control, target}, overrides);
    }

    static Operation rxy(
        double theta,
        double phi,
        const std::string& qubit,
        const DeviceOverrides& overrides = {}
    ) {
        return Operation(generated::operation_rxy(theta, phi, qubit, write_overrides(overrides)));
    }

    static Operation rz(double theta, const std::string& qubit, const DeviceOverrides& overrides = {}) {
        return Operation(generated::operation_rz(theta, qubit, write_overrides(overrides)));
    }

    static Operation measure(const std::vector<std::string>& qubits, const MeasureOptions& options = {}) {
        return Operation(generated::operation_measure(
            write_texts(qubits),
            options.acq_label,
            options.acq_protocol,
            options.average_segment_repetitions,
            options.feedback_trigger_label,
            write_overrides(options.overrides)));
    }

    static Operation conditional_reset(
        const std::string& qubit,
        const std::optional<std::string>& acq_label = {},
        bool average_segment_repetitions = true
    ) {
        return Operation(generated::operation_conditional_reset(qubit, acq_label, average_segment_repetitions));
    }

    static Operation idle_pulse(double duration) {
        return Operation(generated::operation_idle_pulse(duration));
    }

    static Operation square_pulse(
        std::complex<double> amplitude,
        double duration,
        const std::string& port,
        const PulseOptions& options = {}
    ) {
        return Operation(generated::operation_square_pulse(
            {amplitude.real(), amplitude.imag()}, duration, port, options.clock, options.phase));
    }

    static Operation drag_pulse(
        double amplitude,
        double beta,
        double duration,
        const std::string& port,
        const std::string& clock,
        const DragOptions& options = {}
    ) {
        return Operation(generated::operation_drag_pulse(
            amplitude, beta, duration, port, clock, options.sigma, options.phase));
    }

    static Operation gauss_pulse(
        double amplitude,
        double duration,
        const std::string& port,
        const GaussOptions& options = {}
    ) {
        return Operation(generated::operation_gauss_pulse(
            amplitude, duration, port, options.clock, options.sigma, options.phase));
    }

    static Operation ramp_pulse(
        double amplitude,
        double duration,
        const std::string& port,
        const PulseOptions& options = {}
    ) {
        return Operation(generated::operation_ramp_pulse(amplitude, duration, port, options.clock, options.phase));
    }

    static Operation soft_square_pulse(
        double amplitude,
        double duration,
        const std::string& port,
        const PulseOptions& options = {}
    ) {
        return Operation(
            generated::operation_soft_square_pulse(amplitude, duration, port, options.clock, options.phase));
    }

    static Operation numerical_pulse(
        const std::vector<std::complex<double>>& samples,
        const std::vector<double>& t_samples,
        const std::string& port,
        const NumericalOptions& options = {}
    ) {
        std::vector<generated::Complex> written;
        written.reserve(samples.size());
        for (const auto& sample : samples) {
            written.push_back({sample.real(), sample.imag()});
        }
        return Operation(generated::operation_numerical_pulse(
            written,
            t_samples,
            port,
            options.clock,
            generated::Complex{options.amplitude.real(), options.amplitude.imag()},
            static_cast<std::uint32_t>(options.interpolation),
            options.phase));
    }

    static Operation voltage_offset(
        double offset_path_i,
        double offset_path_q,
        const std::string& port,
        const std::optional<std::string>& clock = {}
    ) {
        return Operation(generated::operation_voltage_offset(offset_path_i, offset_path_q, port, clock));
    }

    static Operation shift_clock_phase(double phase_shift, const std::string& clock) {
        return Operation(generated::operation_shift_clock_phase(phase_shift, clock));
    }

    static Operation set_clock_phase(double phase, const std::string& clock) {
        return Operation(generated::operation_set_clock_phase(phase, clock));
    }

    static Operation reset_clock_phase(const std::string& clock) {
        return Operation(generated::operation_reset_clock_phase(clock));
    }

    static Operation set_clock_frequency(const std::string& clock, std::optional<double> frequency = {}) {
        return Operation(generated::operation_set_clock_frequency(clock, frequency));
    }

    static Operation read_clock_phase(const std::string& clock, const std::string& reading) {
        return Operation(generated::operation_read_clock_phase(clock, reading));
    }

    static Operation shift_clock_phase_by_readings(
        const std::string& clock,
        double phase_shift,
        const std::map<std::string, double>& readings
    ) {
        const auto [names, factors] = split(readings);
        return Operation(generated::operation_shift_clock_phase_by_readings(phase_shift, clock, names, factors));
    }

    static Operation set_clock_phase_by_readings(
        const std::string& clock,
        double phase,
        const std::map<std::string, double>& readings
    ) {
        const auto [names, factors] = split(readings);
        return Operation(generated::operation_set_clock_phase_by_readings(phase, clock, names, factors));
    }

    static Operation stretch_delay(double duration, const std::map<std::string, double>& stretches) {
        const auto [names, factors] = split(stretches);
        return Operation(generated::operation_stretch_delay(duration, names, factors));
    }

    static Operation synchronize() {
        return Operation(generated::operation_synchronize());
    }

    static Operation iq_integration(
        const std::string& port,
        const std::string& clock,
        const std::string& acq_label,
        const IqIntegrationOptions& options = {}
    ) {
        return Operation(generated::operation_iq_integration(
            port,
            clock,
            options.duration,
            acq_label,
            options.weights_a,
            options.weights_b,
            options.average_segment_repetitions));
    }

    static Operation thresholded_iq_integration(
        const std::string& port,
        const std::string& clock,
        double duration,
        const std::string& acq_label,
        const ThresholdOptions& options = {}
    ) {
        return Operation(generated::operation_thresholded_iq_integration(
            port,
            clock,
            duration,
            acq_label,
            options.acq_rotation,
            options.acq_threshold,
            options.average_segment_repetitions,
            options.feedback_trigger_label));
    }

    static Operation trace(
        const std::string& port,
        const std::string& clock,
        double duration,
        const std::string& acq_label
    ) {
        return Operation(generated::operation_trace(duration, port, clock, acq_label));
    }

    static Operation trigger_count(
        const std::string& port,
        const std::string& clock,
        double duration,
        const std::string& acq_label,
        const TriggerCountOptions& options = {}
    ) {
        return Operation(generated::operation_trigger_count(
            port,
            clock,
            duration,
            acq_label,
            options.average_segment_repetitions,
            options.fine_start_delay,
            options.fine_end_delay));
    }

    static Operation trigger_count_distribution(
        const std::string& port,
        const std::string& clock,
        double duration,
        const std::string& acq_label,
        const DistributionOptions& options = {}
    ) {
        return Operation(generated::operation_trigger_count_distribution(
            port, clock, duration, acq_label, options.fine_start_delay, options.fine_end_delay));
    }

    static Operation thresholded_trigger_count(
        const std::string& port,
        const std::string& clock,
        double duration,
        int threshold,
        const std::string& acq_label,
        const ThresholdedCountOptions& options = {}
    ) {
        return Operation(generated::operation_thresholded_trigger_count(
            port,
            clock,
            duration,
            detail::check_count(threshold, "a threshold"),
            static_cast<std::uint32_t>(options.feedback_trigger_condition),
            acq_label,
            options.average_segment_repetitions,
            options.feedback_trigger_label));
    }

    static Operation timetag(
        double duration,
        const std::string& port,
        const std::string& acq_label,
        const TimetagOptions& options = {}
    ) {
        return Operation(generated::operation_timetag(
            duration,
            port,
            options.clock,
            acq_label,
            options.average_segment_repetitions,
            static_cast<std::uint32_t>(options.time_source),
            static_cast<std::uint32_t>(options.time_ref),
            options.time_ref_port,
            options.fine_start_delay,
            options.fine_end_delay));
    }

    static Operation timetag_trace(
        double duration,
        const std::string& port,
        const std::string& acq_label,
        const TimetagTraceOptions& options = {}
    ) {
        return Operation(generated::operation_timetag_trace(
            duration,
            port,
            options.clock,
            acq_label,
            static_cast<std::uint32_t>(options.time_ref),
            options.time_ref_port,
            options.fine_start_delay,
            options.fine_end_delay));
    }

    static Operation marker_pulse(double duration, const std::string& port, const MarkerOptions& options = {}) {
        return Operation(generated::operation_marker_pulse(
            duration, port, options.clock, options.fine_start_delay, options.fine_end_delay));
    }

    static Operation timestamp(const std::string& port, const std::optional<std::string>& clock = {}) {
        return Operation(generated::operation_timestamp(port, clock));
    }

    static Operation loop(const Operation& body, int repetitions, std::optional<LoopStrategy> strategy = {}) {
        return Operation(generated::operation_loop(
            body.handle(),
            detail::check_count(repetitions, "repetitions"),
            strategy ? static_cast<std::uint32_t>(*strategy) : 0));
    }

    /// A pulse whose amplitude grows by `step` with each pass of the loop that holds it.
    static Operation stepped(const Operation& operation, double step) {
        return Operation(generated::operation_stepped(operation.handle(), step));
    }

    static Operation conditional(
        const Operation& body,
        const std::string& feedback_trigger_label,
        const ConditionalOptions& options = {}
    ) {
        std::vector<std::string> labels{feedback_trigger_label};
        labels.insert(
            labels.end(), options.other_feedback_trigger_labels.begin(), options.other_feedback_trigger_labels.end());
        return Operation(generated::operation_conditional(
            body.handle(), write_texts(labels), static_cast<std::uint32_t>(options.feedback_trigger_operator)));
    }

    /// A whole schedule as one operation. Defined in `qrace_control/schedule.hpp`.
    static Operation schedule(const Schedule& schedule);

    /// What the generated layer takes. A program has no use for it.
    const generated::Operation& handle() const {
        return *handle_;
    }

private:
    explicit Operation(generated::Operation handle)
        : handle_(std::make_shared<const generated::Operation>(std::move(handle))) {}

    static Operation gate(
        generated::Gate gate,
        const std::vector<std::string>& qubits,
        const DeviceOverrides& overrides
    ) {
        return Operation(generated::operation_gate(gate, write_texts(qubits), write_overrides(overrides)));
    }

    static std::vector<std::optional<std::string>> write_texts(const std::vector<std::string>& texts) {
        return {texts.begin(), texts.end()};
    }

    static std::vector<generated::DeviceOverride> write_overrides(const DeviceOverrides& overrides) {
        std::vector<generated::DeviceOverride> written;
        written.reserve(overrides.size());
        for (const auto& [name, value] : overrides) {
            written.push_back(value.write(name));
        }
        return written;
    }

    static std::pair<std::vector<std::optional<std::string>>, std::vector<double>> split(
        const std::map<std::string, double>& factors_by_name
    ) {
        std::pair<std::vector<std::optional<std::string>>, std::vector<double>> parts;
        for (const auto& [name, factor] : factors_by_name) {
            parts.first.emplace_back(name);
            parts.second.push_back(factor);
        }
        return parts;
    }

    // Copies of an operation share it: nothing changes it once it is made.
    std::shared_ptr<const generated::Operation> handle_;
};

}  // namespace qrace::control
