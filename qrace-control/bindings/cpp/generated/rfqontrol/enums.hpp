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
//
// Generated from the abi.json of rfqontrol by rfqontrol-bindgen. Do not edit.

#pragma once

#include <stdexcept>

#include <rfqontrol.h>

#include "runtime.hpp"

namespace rfqontrol::generated {

/// How an acquisition was made.
enum class AcquisitionProtocol {
    ssb_integration_complex = 0,
    numerical_separated_weighted_integration = 1,
    thresholded_iq_integration = 2,
    trace = 3,
    trigger_count = 4,
    thresholded_trigger_count = 5,
    timetag = 6,
    timetag_trace = 7,
};

template <>
struct Convert<AcquisitionProtocol> {
    using Native = ::RfqAcquisitionProtocol;

    static ::RfqAcquisitionProtocol to_native(AcquisitionProtocol value, Arena&) {
        switch (value) {
        case AcquisitionProtocol::ssb_integration_complex:
            return ::RFQ_SSB_INTEGRATION_COMPLEX;
        case AcquisitionProtocol::numerical_separated_weighted_integration:
            return ::RFQ_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION;
        case AcquisitionProtocol::thresholded_iq_integration:
            return ::RFQ_THRESHOLDED_IQ_INTEGRATION;
        case AcquisitionProtocol::trace:
            return ::RFQ_TRACE;
        case AcquisitionProtocol::trigger_count:
            return ::RFQ_TRIGGER_COUNT;
        case AcquisitionProtocol::thresholded_trigger_count:
            return ::RFQ_THRESHOLDED_TRIGGER_COUNT;
        case AcquisitionProtocol::timetag:
            return ::RFQ_TIMETAG;
        case AcquisitionProtocol::timetag_trace:
            return ::RFQ_TIMETAG_TRACE;
        }
        throw std::invalid_argument("no value of AcquisitionProtocol is " + std::to_string(static_cast<int>(value)));
    }

    static AcquisitionProtocol from_native(::RfqAcquisitionProtocol native) {
        return static_cast<AcquisitionProtocol>(native);
    }
};

/// What repeating the schedule did to an acquisition.
enum class BinMode {
    average = 0,
    append = 1,
    distribution = 2,
};

template <>
struct Convert<BinMode> {
    using Native = ::RfqBinMode;

    static ::RfqBinMode to_native(BinMode value, Arena&) {
        switch (value) {
        case BinMode::average:
            return ::RFQ_BIN_MODE_AVERAGE;
        case BinMode::append:
            return ::RFQ_BIN_MODE_APPEND;
        case BinMode::distribution:
            return ::RFQ_BIN_MODE_DISTRIBUTION;
        }
        throw std::invalid_argument("no value of BinMode is " + std::to_string(static_cast<int>(value)));
    }

    static BinMode from_native(::RfqBinMode native) {
        return static_cast<BinMode>(native);
    }
};

/// How the text of a document is written. Defined alike in `rfqontrol_twin.h`.
enum class Format {
    json = 0,
    yaml = 1,
    toml = 2,
};

template <>
struct Convert<Format> {
    using Native = ::RfqFormat;

    static ::RfqFormat to_native(Format value, Arena&) {
        switch (value) {
        case Format::json:
            return ::RFQ_FORMAT_JSON;
        case Format::yaml:
            return ::RFQ_FORMAT_YAML;
        case Format::toml:
            return ::RFQ_FORMAT_TOML;
        }
        throw std::invalid_argument("no value of Format is " + std::to_string(static_cast<int>(value)));
    }

    static Format from_native(::RfqFormat native) {
        return static_cast<Format>(native);
    }
};

/// A gate that is no more than its qubits, for `rfq_operation_gate`.
enum class Gate {
    /// On one qubit, as each up to `RFQ_GATE_T_DAGGER`.
    x = 1,
    y = 2,
    x90 = 3,
    y90 = 4,
    z = 5,
    z90 = 6,
    s = 7,
    s_dagger = 8,
    t = 9,
    t_dagger = 10,
    /// On one qubit or more, as `RFQ_GATE_RESET`.
    h = 11,
    /// Waits for the qubits to relax.
    reset = 12,
    /// On a control and a target qubit, in that order, as `RFQ_GATE_CNOT`.
    cz = 13,
    cnot = 14,
};

template <>
struct Convert<Gate> {
    using Native = ::RfqGate;

    static ::RfqGate to_native(Gate value, Arena&) {
        switch (value) {
        case Gate::x:
            return ::RFQ_GATE_X;
        case Gate::y:
            return ::RFQ_GATE_Y;
        case Gate::x90:
            return ::RFQ_GATE_X90;
        case Gate::y90:
            return ::RFQ_GATE_Y90;
        case Gate::z:
            return ::RFQ_GATE_Z;
        case Gate::z90:
            return ::RFQ_GATE_Z90;
        case Gate::s:
            return ::RFQ_GATE_S;
        case Gate::s_dagger:
            return ::RFQ_GATE_S_DAGGER;
        case Gate::t:
            return ::RFQ_GATE_T;
        case Gate::t_dagger:
            return ::RFQ_GATE_T_DAGGER;
        case Gate::h:
            return ::RFQ_GATE_H;
        case Gate::reset:
            return ::RFQ_GATE_RESET;
        case Gate::cz:
            return ::RFQ_GATE_CZ;
        case Gate::cnot:
            return ::RFQ_GATE_CNOT;
        }
        throw std::invalid_argument("no value of Gate is " + std::to_string(static_cast<int>(value)));
    }

    static Gate from_native(::RfqGate native) {
        return static_cast<Gate>(native);
    }
};

/// How a numerical pulse's samples become samples on the instrument's time grid. 0 is
/// `RFQ_INTERPOLATION_LINEAR`.
enum class Interpolation {
    linear = 1,
    nearest = 2,
    zero = 3,
    slinear = 4,
    quadratic = 5,
    cubic = 6,
};

template <>
struct Convert<Interpolation> {
    using Native = ::RfqInterpolation;

    static ::RfqInterpolation to_native(Interpolation value, Arena&) {
        switch (value) {
        case Interpolation::linear:
            return ::RFQ_INTERPOLATION_LINEAR;
        case Interpolation::nearest:
            return ::RFQ_INTERPOLATION_NEAREST;
        case Interpolation::zero:
            return ::RFQ_INTERPOLATION_ZERO;
        case Interpolation::slinear:
            return ::RFQ_INTERPOLATION_SLINEAR;
        case Interpolation::quadratic:
            return ::RFQ_INTERPOLATION_QUADRATIC;
        case Interpolation::cubic:
            return ::RFQ_INTERPOLATION_CUBIC;
        }
        throw std::invalid_argument("no value of Interpolation is " + std::to_string(static_cast<int>(value)));
    }

    static Interpolation from_native(::RfqInterpolation native) {
        return static_cast<Interpolation>(native);
    }
};

/// How a loop is run. 0 is the default, which writes it out unless it is told otherwise.
enum class LoopStrategy {
    /// The instrument runs the loop: its program has the body once.
    realtime = 1,
    /// The body is written out in the timed schedule, pass after pass.
    unrolled = 2,
};

template <>
struct Convert<LoopStrategy> {
    using Native = ::RfqLoopStrategy;

    static ::RfqLoopStrategy to_native(LoopStrategy value, Arena&) {
        switch (value) {
        case LoopStrategy::realtime:
            return ::RFQ_LOOP_STRATEGY_REALTIME;
        case LoopStrategy::unrolled:
            return ::RFQ_LOOP_STRATEGY_UNROLLED;
        }
        throw std::invalid_argument("no value of LoopStrategy is " + std::to_string(static_cast<int>(value)));
    }

    static LoopStrategy from_native(::RfqLoopStrategy native) {
        return static_cast<LoopStrategy>(native);
    }
};

/// A setting of a module that is one number. The index says which output, input or oscillator.
enum class ModuleParameter {
    /// Decibels, a whole even number. RF modules only.
    output_attenuation = 1,
    /// Decibels, a whole even number. RF readout modules only.
    input_attenuation = 2,
    /// Decibels, a whole number. Baseband readout modules only.
    input_gain = 3,
    /// Volts, on a baseband module's output.
    dac_offset = 4,
    /// Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
    output_amplifier_offset = 5,
    /// Volts, on a readout module's input.
    input_offset = 6,
    /// Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
    /// and 1 for output 1; a readout module has only oscillator 1.
    lo_frequency = 7,
    /// 1 if the local oscillator is on, else 0. RF modules only.
    lo_enabled = 8,
};

template <>
struct Convert<ModuleParameter> {
    using Native = ::RfqModuleParameter;

    static ::RfqModuleParameter to_native(ModuleParameter value, Arena&) {
        switch (value) {
        case ModuleParameter::output_attenuation:
            return ::RFQ_OUTPUT_ATTENUATION;
        case ModuleParameter::input_attenuation:
            return ::RFQ_INPUT_ATTENUATION;
        case ModuleParameter::input_gain:
            return ::RFQ_INPUT_GAIN;
        case ModuleParameter::dac_offset:
            return ::RFQ_DAC_OFFSET;
        case ModuleParameter::output_amplifier_offset:
            return ::RFQ_OUTPUT_AMPLIFIER_OFFSET;
        case ModuleParameter::input_offset:
            return ::RFQ_INPUT_OFFSET;
        case ModuleParameter::lo_frequency:
            return ::RFQ_LO_FREQUENCY;
        case ModuleParameter::lo_enabled:
            return ::RFQ_LO_ENABLED;
        }
        throw std::invalid_argument("no value of ModuleParameter is " + std::to_string(static_cast<int>(value)));
    }

    static ModuleParameter from_native(::RfqModuleParameter native) {
        return static_cast<ModuleParameter>(native);
    }
};

/// The type an `output` is declared with, or the type of its elements.
enum class OutputType {
    bool_ = 0,
    int_ = 1,
    uint = 2,
    float_ = 3,
    /// In radians.
    angle = 4,
    bit = 5,
};

template <>
struct Convert<OutputType> {
    using Native = ::RfqOutputType;

    static ::RfqOutputType to_native(OutputType value, Arena&) {
        switch (value) {
        case OutputType::bool_:
            return ::RFQ_OUTPUT_BOOL;
        case OutputType::int_:
            return ::RFQ_OUTPUT_INT;
        case OutputType::uint:
            return ::RFQ_OUTPUT_UINT;
        case OutputType::float_:
            return ::RFQ_OUTPUT_FLOAT;
        case OutputType::angle:
            return ::RFQ_OUTPUT_ANGLE;
        case OutputType::bit:
            return ::RFQ_OUTPUT_BIT;
        }
        throw std::invalid_argument("no value of OutputType is " + std::to_string(static_cast<int>(value)));
    }

    static OutputType from_native(::RfqOutputType native) {
        return static_cast<OutputType>(native);
    }
};

/// What a device override is.
enum class OverrideKind {
    /// `number`.
    number = 1,
    /// `text`.
    text = 2,
    /// `flag`.
    flag = 3,
};

template <>
struct Convert<OverrideKind> {
    using Native = ::RfqOverrideKind;

    static ::RfqOverrideKind to_native(OverrideKind value, Arena&) {
        switch (value) {
        case OverrideKind::number:
            return ::RFQ_OVERRIDE_NUMBER;
        case OverrideKind::text:
            return ::RFQ_OVERRIDE_TEXT;
        case OverrideKind::flag:
            return ::RFQ_OVERRIDE_FLAG;
        }
        throw std::invalid_argument("no value of OverrideKind is " + std::to_string(static_cast<int>(value)));
    }

    static OverrideKind from_native(::RfqOverrideKind native) {
        return static_cast<OverrideKind>(native);
    }
};

/// A point of an operation that another is placed against. 0 is the default.
enum class ReferencePoint {
    start = 1,
    center = 2,
    end = 3,
};

template <>
struct Convert<ReferencePoint> {
    using Native = ::RfqReferencePoint;

    static ::RfqReferencePoint to_native(ReferencePoint value, Arena&) {
        switch (value) {
        case ReferencePoint::start:
            return ::RFQ_REFERENCE_POINT_START;
        case ReferencePoint::center:
            return ::RFQ_REFERENCE_POINT_CENTER;
        case ReferencePoint::end:
            return ::RFQ_REFERENCE_POINT_END;
        }
        throw std::invalid_argument("no value of ReferencePoint is " + std::to_string(static_cast<int>(value)));
    }

    static ReferencePoint from_native(::RfqReferencePoint native) {
        return static_cast<ReferencePoint>(native);
    }
};

/// Where a sequencer is in a run.
enum class SequencerStates {
    idle = 0,
    armed = 1,
    running = 2,
    /// The program has ended; the real-time part is still finishing.
    q1_stopped = 3,
    stopped = 4,
};

template <>
struct Convert<SequencerStates> {
    using Native = ::RfqSequencerStates;

    static ::RfqSequencerStates to_native(SequencerStates value, Arena&) {
        switch (value) {
        case SequencerStates::idle:
            return ::RFQ_SEQUENCER_STATE_IDLE;
        case SequencerStates::armed:
            return ::RFQ_SEQUENCER_STATE_ARMED;
        case SequencerStates::running:
            return ::RFQ_SEQUENCER_STATE_RUNNING;
        case SequencerStates::q1_stopped:
            return ::RFQ_SEQUENCER_STATE_Q1_STOPPED;
        case SequencerStates::stopped:
            return ::RFQ_SEQUENCER_STATE_STOPPED;
        }
        throw std::invalid_argument("no value of SequencerStates is " + std::to_string(static_cast<int>(value)));
    }

    static SequencerStates from_native(::RfqSequencerStates native) {
        return static_cast<SequencerStates>(native);
    }
};

/// How bad a sequencer's flags are.
enum class SequencerStatuses {
    okay = 0,
    warning = 1,
    error = 2,
};

template <>
struct Convert<SequencerStatuses> {
    using Native = ::RfqSequencerStatuses;

    static ::RfqSequencerStatuses to_native(SequencerStatuses value, Arena&) {
        switch (value) {
        case SequencerStatuses::okay:
            return ::RFQ_SEQUENCER_STATUS_OKAY;
        case SequencerStatuses::warning:
            return ::RFQ_SEQUENCER_STATUS_WARNING;
        case SequencerStatuses::error:
            return ::RFQ_SEQUENCER_STATUS_ERROR;
        }
        throw std::invalid_argument("no value of SequencerStatuses is " + std::to_string(static_cast<int>(value)));
    }

    static SequencerStatuses from_native(::RfqSequencerStatuses native) {
        return static_cast<SequencerStatuses>(native);
    }
};

/// The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
/// steps.
enum class Span {
    /// 0 to 50 mA, on an S4g.
    span_max_uni = 0,
    /// -50 to 50 mA, on an S4g.
    span_max_bi = 1,
    /// -25 to 25 mA, on an S4g.
    span_min_bi = 2,
    /// 0 to 4 V, on a D5a.
    span_4v_uni = 3,
    /// -4 to 4 V, on a D5a.
    span_4v_bi = 4,
    /// 0 to 8 V, on a D5a.
    span_8v_uni = 5,
    /// -8 to 8 V, on a D5a.
    span_8v_bi = 6,
    /// -2 to 2 V, on a D5a.
    span_2v_bi = 7,
};

template <>
struct Convert<Span> {
    using Native = ::RfqSpan;

    static ::RfqSpan to_native(Span value, Arena&) {
        switch (value) {
        case Span::span_max_uni:
            return ::RFQ_SPAN_MAX_UNI;
        case Span::span_max_bi:
            return ::RFQ_SPAN_MAX_BI;
        case Span::span_min_bi:
            return ::RFQ_SPAN_MIN_BI;
        case Span::span_4v_uni:
            return ::RFQ_SPAN_4V_UNI;
        case Span::span_4v_bi:
            return ::RFQ_SPAN_4V_BI;
        case Span::span_8v_uni:
            return ::RFQ_SPAN_8V_UNI;
        case Span::span_8v_bi:
            return ::RFQ_SPAN_8V_BI;
        case Span::span_2v_bi:
            return ::RFQ_SPAN_2V_BI;
        }
        throw std::invalid_argument("no value of Span is " + std::to_string(static_cast<int>(value)));
    }

    static Span from_native(::RfqSpan native) {
        return static_cast<Span>(native);
    }
};

/// The type of a module of an SPI rack.
enum class SpiModuleType {
    /// Four current sources.
    s4g = 0,
    /// Sixteen voltage sources.
    d5a = 1,
};

template <>
struct Convert<SpiModuleType> {
    using Native = ::RfqSpiModuleType;

    static ::RfqSpiModuleType to_native(SpiModuleType value, Arena&) {
        switch (value) {
        case SpiModuleType::s4g:
            return ::RFQ_SPI_S4G;
        case SpiModuleType::d5a:
            return ::RFQ_SPI_D5A;
        }
        throw std::invalid_argument("no value of SpiModuleType is " + std::to_string(static_cast<int>(value)));
    }

    static SpiModuleType from_native(::RfqSpiModuleType native) {
        return static_cast<SpiModuleType>(native);
    }
};

/// What a call came to. Anything but `RFQ_OK` is a failure.
enum class Status {
    ok = 0,
    /// The instrument could not be reached, or the connection broke.
    connection_error = 1,
    /// The instrument did not answer in time.
    timeout = 2,
    /// The instrument answered with something its protocol does not allow.
    protocol_error = 3,
    /// The instrument reported an error of its own.
    instrument_error = 4,
    /// The instrument, or something asked of it, is not supported.
    unsupported = 5,
    /// The caller passed a value that cannot be used.
    invalid_input = 6,
    /// A fault in rfqontrol itself.
    internal_error = 7,
    /// The caller stopped what was being done before it was done.
    stopped = 8,
};

template <>
struct Convert<Status> {
    using Native = ::RfqStatus;

    static ::RfqStatus to_native(Status value, Arena&) {
        switch (value) {
        case Status::ok:
            return ::RFQ_OK;
        case Status::connection_error:
            return ::RFQ_CONNECTION_ERROR;
        case Status::timeout:
            return ::RFQ_TIMEOUT;
        case Status::protocol_error:
            return ::RFQ_PROTOCOL_ERROR;
        case Status::instrument_error:
            return ::RFQ_INSTRUMENT_ERROR;
        case Status::unsupported:
            return ::RFQ_UNSUPPORTED;
        case Status::invalid_input:
            return ::RFQ_INVALID_INPUT;
        case Status::internal_error:
            return ::RFQ_INTERNAL_ERROR;
        case Status::stopped:
            return ::RFQ_STOPPED;
        }
        throw std::invalid_argument("no value of Status is " + std::to_string(static_cast<int>(value)));
    }

    static Status from_native(::RfqStatus native) {
        return static_cast<Status>(native);
    }
};

/// What the time of a time tag is counted from. 0 is `RFQ_TIME_REF_START`.
enum class TimeRef {
    start = 1,
    end = 2,
    first = 3,
    timestamp = 4,
    /// The first trigger on `time_ref_port`.
    port = 5,
};

template <>
struct Convert<TimeRef> {
    using Native = ::RfqTimeRef;

    static ::RfqTimeRef to_native(TimeRef value, Arena&) {
        switch (value) {
        case TimeRef::start:
            return ::RFQ_TIME_REF_START;
        case TimeRef::end:
            return ::RFQ_TIME_REF_END;
        case TimeRef::first:
            return ::RFQ_TIME_REF_FIRST;
        case TimeRef::timestamp:
            return ::RFQ_TIME_REF_TIMESTAMP;
        case TimeRef::port:
            return ::RFQ_TIME_REF_PORT;
        }
        throw std::invalid_argument("no value of TimeRef is " + std::to_string(static_cast<int>(value)));
    }

    static TimeRef from_native(::RfqTimeRef native) {
        return static_cast<TimeRef>(native);
    }
};

/// The trigger of a window whose time a time tag is. 0 is `RFQ_TIME_SOURCE_FIRST`.
enum class TimeSource {
    first = 1,
    second = 2,
    last = 3,
};

template <>
struct Convert<TimeSource> {
    using Native = ::RfqTimeSource;

    static ::RfqTimeSource to_native(TimeSource value, Arena&) {
        switch (value) {
        case TimeSource::first:
            return ::RFQ_TIME_SOURCE_FIRST;
        case TimeSource::second:
            return ::RFQ_TIME_SOURCE_SECOND;
        case TimeSource::last:
            return ::RFQ_TIME_SOURCE_LAST;
        }
        throw std::invalid_argument("no value of TimeSource is " + std::to_string(static_cast<int>(value)));
    }

    static TimeSource from_native(::RfqTimeSource native) {
        return static_cast<TimeSource>(native);
    }
};

/// The counts of triggers a thresholded count is 1 for. 0 is
/// `RFQ_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO`.
enum class TriggerCondition {
    less_than = 1,
    greater_than_equal_to = 2,
};

template <>
struct Convert<TriggerCondition> {
    using Native = ::RfqTriggerCondition;

    static ::RfqTriggerCondition to_native(TriggerCondition value, Arena&) {
        switch (value) {
        case TriggerCondition::less_than:
            return ::RFQ_TRIGGER_CONDITION_LESS_THAN;
        case TriggerCondition::greater_than_equal_to:
            return ::RFQ_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO;
        }
        throw std::invalid_argument("no value of TriggerCondition is " + std::to_string(static_cast<int>(value)));
    }

    static TriggerCondition from_native(::RfqTriggerCondition native) {
        return static_cast<TriggerCondition>(native);
    }
};

/// Which of the measurements a conditional operation is on came to 1 for it to be done. 0 is
/// `RFQ_TRIGGER_OPERATOR_OR`.
enum class TriggerOperator {
    or_ = 1,
    nor = 2,
    and_ = 3,
    nand = 4,
    xor_ = 5,
    xnor = 6,
};

template <>
struct Convert<TriggerOperator> {
    using Native = ::RfqTriggerOperator;

    static ::RfqTriggerOperator to_native(TriggerOperator value, Arena&) {
        switch (value) {
        case TriggerOperator::or_:
            return ::RFQ_TRIGGER_OPERATOR_OR;
        case TriggerOperator::nor:
            return ::RFQ_TRIGGER_OPERATOR_NOR;
        case TriggerOperator::and_:
            return ::RFQ_TRIGGER_OPERATOR_AND;
        case TriggerOperator::nand:
            return ::RFQ_TRIGGER_OPERATOR_NAND;
        case TriggerOperator::xor_:
            return ::RFQ_TRIGGER_OPERATOR_XOR;
        case TriggerOperator::xnor:
            return ::RFQ_TRIGGER_OPERATOR_XNOR;
        }
        throw std::invalid_argument("no value of TriggerOperator is " + std::to_string(static_cast<int>(value)));
    }

    static TriggerOperator from_native(::RfqTriggerOperator native) {
        return static_cast<TriggerOperator>(native);
    }
};

/// Which arrays of an `RfqAcquisitionResult` hold its values.
enum class ValuesKind {
    /// Points in the IQ plane: `values` is I and `imaginary` is Q.
    iq = 0,
    /// 0 or 1 per value, or the fraction that were 1: `values`.
    thresholded = 1,
    /// Counts of triggers: `values`.
    counts = 2,
    /// How many repetitions had each count of triggers: `counts` and `occurrences`.
    distribution = 3,
    /// Times of time tags, in nanoseconds: `values`.
    times = 4,
    /// The times of the triggers of each window, in nanoseconds, one after the other in
    /// `values`: window `k` ends before `trace_ends[k]`.
    time_traces = 5,
};

template <>
struct Convert<ValuesKind> {
    using Native = ::RfqValuesKind;

    static ::RfqValuesKind to_native(ValuesKind value, Arena&) {
        switch (value) {
        case ValuesKind::iq:
            return ::RFQ_VALUES_IQ;
        case ValuesKind::thresholded:
            return ::RFQ_VALUES_THRESHOLDED;
        case ValuesKind::counts:
            return ::RFQ_VALUES_COUNTS;
        case ValuesKind::distribution:
            return ::RFQ_VALUES_DISTRIBUTION;
        case ValuesKind::times:
            return ::RFQ_VALUES_TIMES;
        case ValuesKind::time_traces:
            return ::RFQ_VALUES_TIME_TRACES;
        }
        throw std::invalid_argument("no value of ValuesKind is " + std::to_string(static_cast<int>(value)));
    }

    static ValuesKind from_native(::RfqValuesKind native) {
        return static_cast<ValuesKind>(native);
    }
};

}  // namespace rfqontrol::generated
