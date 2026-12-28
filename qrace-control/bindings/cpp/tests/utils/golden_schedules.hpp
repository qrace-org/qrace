// This code is part of rfqontrol.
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

#include <complex>
#include <string>
#include <vector>

#include <rfqontrol.hpp>

/// The schedules of `bindings/python/tests/test_golden_schedules.py`, whose JSON is in `bindings/fixtures`.
namespace golden {

inline std::vector<rfqontrol::Operation> make_required_gates() {
    using rfqontrol::Operation;
    return {
        Operation::x("q0"),
        Operation::y("q0"),
        Operation::x90("q0"),
        Operation::y90("q0"),
        Operation::z("q0"),
        Operation::z90("q0"),
        Operation::s("q0"),
        Operation::s_dagger("q0"),
        Operation::t("q0"),
        Operation::t_dagger("q0"),
        Operation::h({"q0"}),
        Operation::reset({"q0", "q1"}),
        Operation::cz("q0", "q1"),
        Operation::cnot("q0", "q1"),
        Operation::rxy(90, 30, "q0"),
        Operation::rz(90, "q0"),
        Operation::measure({"q0"}),
        Operation::conditional_reset("q0"),
        Operation::idle_pulse(1e-9),
    };
}

inline std::vector<rfqontrol::Operation> make_required_pulses(const rfqontrol::Operation& bare) {
    using rfqontrol::Operation;
    const std::string port = "q0:res";
    const std::string clock = "q0.ro";
    const std::string mw = "q0:mw";
    const std::string digital = "q0:switch";
    return {
        bare,
        Operation::drag_pulse(0.5, 0.1, 2e-8, port, clock),
        Operation::gauss_pulse(0.5, 2e-8, mw),
        Operation::ramp_pulse(0.5, 2e-8, mw),
        Operation::soft_square_pulse(0.5, 2e-8, mw),
        Operation::numerical_pulse({0.0, {0, 1}}, {0, 1e-9}, mw),
        Operation::voltage_offset(0.1, 0.2, mw),
        Operation::shift_clock_phase(90, clock),
        Operation::set_clock_phase(90, clock),
        Operation::reset_clock_phase(clock),
        Operation::set_clock_frequency(clock),
        Operation::read_clock_phase(clock, "a"),
        Operation::shift_clock_phase_by_readings(clock, 1, {{"a", 2}}),
        Operation::set_clock_phase_by_readings(clock, 1, {{"a", 2}}),
        Operation::stretch_delay(1e-9, {{"a", 2}}),
        Operation::synchronize(),
        Operation::iq_integration(port, clock, "iq"),
        Operation::thresholded_iq_integration(port, clock, 1e-6, "thresholded"),
        Operation::trace(port, clock, 1e-6, "trace"),
        Operation::trigger_count(port, clock, 1e-6, "count"),
        Operation::trigger_count_distribution(port, clock, 1e-6, "distribution"),
        Operation::thresholded_trigger_count(port, clock, 1e-6, 2, "many"),
        Operation::timetag(1e-6, digital, "tag"),
        Operation::timetag_trace(1e-6, digital, "tags"),
        Operation::marker_pulse(1e-6, digital),
        Operation::timestamp(digital),
        Operation::loop(bare, 3),
        Operation::loop(Operation::stepped(bare, 0.05), 2),
        Operation::conditional(bare, "m0"),
    };
}

inline rfqontrol::Schedule build_required() {
    using rfqontrol::Operation;
    const Operation bare = Operation::square_pulse(0.5, 2e-8, "q0:mw");
    rfqontrol::ScheduleBuilder inner;
    inner.add(bare);
    rfqontrol::ScheduleBuilder builder;
    for (const Operation& operation : make_required_gates()) {
        builder.add(operation);
    }
    for (const Operation& operation : make_required_pulses(bare)) {
        builder.add(operation);
    }
    builder.add(Operation::schedule(inner.build()));
    return builder.build();
}

inline rfqontrol::Operation make_drive_pulse(std::complex<double> amplitude) {
    rfqontrol::PulseOptions options;
    options.clock = "q0.01";
    options.phase = 45;
    return rfqontrol::Operation::square_pulse(amplitude, 2e-8, "q0:mw", options);
}

/// Adds a pulse three times, with every argument that places one.
inline void place_pulses(rfqontrol::ScheduleBuilder& builder, const rfqontrol::Operation& operation) {
    using rfqontrol::ReferencePoint;
    rfqontrol::Placement first;
    first.label = "first";
    builder.add(operation, first);
    rfqontrol::Placement second;
    second.label = "second";
    second.rel_time = 1e-7;
    second.ref_op = "first";
    second.ref_pt = ReferencePoint::start;
    second.ref_pt_new = ReferencePoint::center;
    builder.add(operation, second);
    rfqontrol::Placement third;
    third.timing_constraints = {{2e-7, "first", ReferencePoint::center, ReferencePoint::end}};
    builder.add(operation, third);
}

inline std::vector<rfqontrol::Operation> make_full_gates() {
    using rfqontrol::Operation;
    const rfqontrol::DeviceOverrides overrides{{"amp180", 0.4}};
    rfqontrol::MeasureOptions measured;
    measured.acq_label = "measured";
    measured.acq_protocol = "ThresholdedIQIntegration";
    measured.average_segment_repetitions = false;
    measured.feedback_trigger_label = "m0";
    measured.overrides = {{"reset_clock_phase", false}, {"acq_weight_type", "SSB"}};
    return {
        Operation::x("q0", overrides),
        Operation::y("q0", overrides),
        Operation::x90("q0", overrides),
        Operation::y90("q0", overrides),
        Operation::z("q0", overrides),
        Operation::z90("q0", overrides),
        Operation::s("q0", overrides),
        Operation::s_dagger("q0", overrides),
        Operation::t("q0", overrides),
        Operation::t_dagger("q0", overrides),
        Operation::h({"q0"}, overrides),
        Operation::reset({"q0", "q1"}, overrides),
        Operation::cz("q0", "q1", overrides),
        Operation::cnot("q0", "q1", overrides),
        Operation::rxy(90, 30, "q0", overrides),
        Operation::rz(90, "q0", overrides),
        Operation::measure({"q0", "q1"}, measured),
        Operation::conditional_reset("q0", "reset", false),
        Operation::idle_pulse(1e-9),
    };
}

inline std::vector<rfqontrol::Operation> make_full_pulses(
    const rfqontrol::Operation& both,
    const rfqontrol::Operation& real
) {
    using rfqontrol::Operation;
    const std::string port = "q0:res";
    const std::string clock = "q0.ro";
    const std::string mw = "q0:mw";
    const std::string drive = "q0.01";
    const std::string digital = "q0:switch";
    const std::string marker = "q0.digital";
    rfqontrol::DragOptions drag{4e-9, 45};
    rfqontrol::GaussOptions gauss{drive, 4e-9, 45};
    rfqontrol::PulseOptions pulse{drive, 45};
    rfqontrol::NumericalOptions numerical{drive, 0.7, rfqontrol::Interpolation::cubic, 45};
    rfqontrol::IqIntegrationOptions integration{1e-6, {0.5, 1}, {0.25, 0.75}, false};
    rfqontrol::ThresholdOptions threshold{30, 0.5, false, "m1"};
    rfqontrol::TriggerCountOptions count{false, 1e-9, 2e-9};
    rfqontrol::DistributionOptions distribution{1e-9, 2e-9};
    rfqontrol::ThresholdedCountOptions many{rfqontrol::TriggerCondition::less_than, false, "m2"};
    rfqontrol::TimetagOptions timetag{
        marker, false, rfqontrol::TimeSource::last, rfqontrol::TimeRef::port, "q1:switch", 1e-9, 2e-9};
    rfqontrol::TimetagTraceOptions trace{marker, rfqontrol::TimeRef::port, "q1:switch", 1e-9, 2e-9};
    rfqontrol::MarkerOptions marked{marker, 1e-9, 2e-9};
    rfqontrol::ConditionalOptions conditional{{"m1"}, rfqontrol::TriggerOperator::and_};
    return {
        both,
        Operation::drag_pulse(0.7, 0.1, 4e-8, mw, drive, drag),
        Operation::gauss_pulse(0.7, 4e-8, mw, gauss),
        Operation::ramp_pulse(0.7, 4e-8, mw, pulse),
        Operation::soft_square_pulse(0.7, 4e-8, mw, pulse),
        Operation::numerical_pulse({0.0, {0, 1}}, {0, 1e-9}, mw, numerical),
        Operation::voltage_offset(0.1, 0.2, mw, drive),
        Operation::shift_clock_phase(90, clock),
        Operation::set_clock_phase(90, clock),
        Operation::reset_clock_phase(clock),
        Operation::set_clock_frequency(clock, 7e9),
        Operation::read_clock_phase(clock, "a"),
        Operation::shift_clock_phase_by_readings(clock, 1, {{"a", 2}, {"b", 3}}),
        Operation::set_clock_phase_by_readings(clock, 1, {{"a", 2}, {"b", 3}}),
        Operation::stretch_delay(1e-9, {{"a", 2}, {"b", 3}}),
        Operation::synchronize(),
        Operation::iq_integration(port, clock, "iq", integration),
        Operation::thresholded_iq_integration(port, clock, 1e-6, "thresholded", threshold),
        Operation::trace(port, clock, 1e-6, "trace"),
        Operation::trigger_count(port, clock, 1e-6, "count", count),
        Operation::trigger_count_distribution(port, clock, 1e-6, "distribution", distribution),
        Operation::thresholded_trigger_count(port, clock, 1e-6, 2, "many", many),
        Operation::timetag(1e-6, digital, "tag", timetag),
        Operation::timetag_trace(1e-6, digital, "tags", trace),
        Operation::marker_pulse(1e-6, digital, marked),
        Operation::timestamp(digital, marker),
        Operation::loop(both, 3, rfqontrol::LoopStrategy::unrolled),
        Operation::loop(Operation::stepped(real, 0.05), 2),
        Operation::conditional(both, "m0", conditional),
    };
}

inline rfqontrol::Schedule build_full() {
    using rfqontrol::Operation;
    const Operation both = make_drive_pulse({0.1, 0.2});
    // Only the amplitude of a real pulse steps.
    const Operation real = make_drive_pulse(0.1);
    rfqontrol::ScheduleOptions options{"every operation", 2, {{"q0.01", 5.1e9}, {"q0.ro", 7e9}}, 1e-3};
    rfqontrol::ScheduleBuilder builder(options);
    place_pulses(builder, both);
    rfqontrol::ScheduleBuilder inner({"inner", 2, {}, {}});
    inner.add(both);
    for (const Operation& operation : make_full_gates()) {
        builder.add(operation);
    }
    for (const Operation& operation : make_full_pulses(both, real)) {
        builder.add(operation);
    }
    builder.add(Operation::schedule(inner.build()));
    return builder.build();
}

}  // namespace golden
