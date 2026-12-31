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
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

#pragma once

#include <stdexcept>

#include <qrace.h>

#include "runtime.hpp"

namespace qrace::generated {

/// Which qubits a layer of an ansatz ties together, each pair with a `cx`.
enum class Entanglement {
    /// Each qubit with the next, the last pair first. It gives the same as
    /// `QRACE_ENTANGLEMENT_FULL`, with fewer gates.
    reverse_linear = 0,
    /// Each qubit with the next, the first pair first.
    linear = 1,
    /// The last qubit with the first, and then as `QRACE_ENTANGLEMENT_LINEAR`.
    circular = 2,
    /// Each qubit with every one after it.
    full = 3,
};

template <>
struct Convert<Entanglement> {
    using Native = ::QraceEntanglement;

    static ::QraceEntanglement to_native(Entanglement value, Arena&) {
        switch (value) {
        case Entanglement::reverse_linear:
            return ::QRACE_ENTANGLEMENT_REVERSE_LINEAR;
        case Entanglement::linear:
            return ::QRACE_ENTANGLEMENT_LINEAR;
        case Entanglement::circular:
            return ::QRACE_ENTANGLEMENT_CIRCULAR;
        case Entanglement::full:
            return ::QRACE_ENTANGLEMENT_FULL;
        }
        throw std::invalid_argument("no value of Entanglement is " + std::to_string(static_cast<int>(value)));
    }

    static Entanglement from_native(::QraceEntanglement native) {
        return static_cast<Entanglement>(native);
    }
};

/// How far a job is.
enum class JobStatus {
    /// It waits for its turn.
    queued = 0,
    running = 1,
    /// It ran, and what it measured can be read.
    done = 2,
    cancelled = 3,
    failed = 4,
};

template <>
struct Convert<JobStatus> {
    using Native = ::QraceJobStatus;

    static ::QraceJobStatus to_native(JobStatus value, Arena&) {
        switch (value) {
        case JobStatus::queued:
            return ::QRACE_JOB_QUEUED;
        case JobStatus::running:
            return ::QRACE_JOB_RUNNING;
        case JobStatus::done:
            return ::QRACE_JOB_DONE;
        case JobStatus::cancelled:
            return ::QRACE_JOB_CANCELLED;
        case JobStatus::failed:
            return ::QRACE_JOB_FAILED;
        }
        throw std::invalid_argument("no value of JobStatus is " + std::to_string(static_cast<int>(value)));
    }

    static JobStatus from_native(::QraceJobStatus native) {
        return static_cast<JobStatus>(native);
    }
};

/// How far a backend works out what it measures, as Qiskit names and numbers it.
enum class MeasLevel {
    /// The signal itself, a complex number for each nanosecond of the readout.
    raw = 0,
    /// The signal of a readout as one point in the IQ plane.
    kerneled = 1,
    /// Whether each point is a 0 or a 1.
    classified = 2,
};

template <>
struct Convert<MeasLevel> {
    using Native = ::QraceMeasLevel;

    static ::QraceMeasLevel to_native(MeasLevel value, Arena&) {
        switch (value) {
        case MeasLevel::raw:
            return ::QRACE_MEAS_RAW;
        case MeasLevel::kerneled:
            return ::QRACE_MEAS_KERNELED;
        case MeasLevel::classified:
            return ::QRACE_MEAS_CLASSIFIED;
        }
        throw std::invalid_argument("no value of MeasLevel is " + std::to_string(static_cast<int>(value)));
    }

    static MeasLevel from_native(::QraceMeasLevel native) {
        return static_cast<MeasLevel>(native);
    }
};

/// Whether a backend sends each shot or their mean.
enum class MeasReturnType {
    /// Each shot.
    single = 0,
    /// The mean of the shots.
    average = 1,
};

template <>
struct Convert<MeasReturnType> {
    using Native = ::QraceMeasReturnType;

    static ::QraceMeasReturnType to_native(MeasReturnType value, Arena&) {
        switch (value) {
        case MeasReturnType::single:
            return ::QRACE_MEAS_SINGLE;
        case MeasReturnType::average:
            return ::QRACE_MEAS_AVERAGE;
        }
        throw std::invalid_argument("no value of MeasReturnType is " + std::to_string(static_cast<int>(value)));
    }

    static MeasReturnType from_native(::QraceMeasReturnType native) {
        return static_cast<MeasReturnType>(native);
    }
};

/// Where a request is.
enum class RequestStatus {
    /// Nobody has decided on it yet.
    pending = 0,
    granted = 1,
    declined = 2,
    /// The one who asked took it back.
    withdrawn = 3,
};

template <>
struct Convert<RequestStatus> {
    using Native = ::QraceRequestStatus;

    static ::QraceRequestStatus to_native(RequestStatus value, Arena&) {
        switch (value) {
        case RequestStatus::pending:
            return ::QRACE_REQUEST_PENDING;
        case RequestStatus::granted:
            return ::QRACE_REQUEST_GRANTED;
        case RequestStatus::declined:
            return ::QRACE_REQUEST_DECLINED;
        case RequestStatus::withdrawn:
            return ::QRACE_REQUEST_WITHDRAWN;
        }
        throw std::invalid_argument("no value of RequestStatus is " + std::to_string(static_cast<int>(value)));
    }

    static RequestStatus from_native(::QraceRequestStatus native) {
        return static_cast<RequestStatus>(native);
    }
};

/// What a call came to. Anything but `QRACE_OK` is a failure.
///
/// The numbers are those of qrace-control's `QraceControlStatus`, which has more of them: qrace has no
/// instrument to fail.
enum class Status {
    ok = 0,
    /// A server could not be reached, or the connection broke.
    connection_error = 1,
    /// A server did not answer in time.
    timeout = 2,
    /// A server or a quantum computer reported a failure of its own, such as a job that failed.
    backend_error = 4,
    /// What is asked is not supported: a statement that is not simulated yet, or a circuit of
    /// more qubits than fit in memory.
    unsupported = 5,
    /// The caller passed a value that cannot be used.
    invalid_input = 6,
    /// A fault in qrace itself.
    internal_error = 7,
};

template <>
struct Convert<Status> {
    using Native = ::QraceStatus;

    static ::QraceStatus to_native(Status value, Arena&) {
        switch (value) {
        case Status::ok:
            return ::QRACE_OK;
        case Status::connection_error:
            return ::QRACE_CONNECTION_ERROR;
        case Status::timeout:
            return ::QRACE_TIMEOUT;
        case Status::backend_error:
            return ::QRACE_BACKEND_ERROR;
        case Status::unsupported:
            return ::QRACE_UNSUPPORTED;
        case Status::invalid_input:
            return ::QRACE_INVALID_INPUT;
        case Status::internal_error:
            return ::QRACE_INTERNAL_ERROR;
        }
        throw std::invalid_argument("no value of Status is " + std::to_string(static_cast<int>(value)));
    }

    static Status from_native(::QraceStatus native) {
        return static_cast<Status>(native);
    }
};

/// The page a drawing is made for.
enum class Theme {
    /// Dark lines on white.
    light = 0,
    /// Light lines on near black.
    dark = 1,
};

template <>
struct Convert<Theme> {
    using Native = ::QraceTheme;

    static ::QraceTheme to_native(Theme value, Arena&) {
        switch (value) {
        case Theme::light:
            return ::QRACE_THEME_LIGHT;
        case Theme::dark:
            return ::QRACE_THEME_DARK;
        }
        throw std::invalid_argument("no value of Theme is " + std::to_string(static_cast<int>(value)));
    }

    static Theme from_native(::QraceTheme native) {
        return static_cast<Theme>(native);
    }
};

}  // namespace qrace::generated
