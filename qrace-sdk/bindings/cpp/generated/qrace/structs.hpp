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

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include <qrace.h>

#include "enums.hpp"
#include "runtime.hpp"

namespace qrace::generated {

/// What a server says of a quantum computer.
struct BackendInfo {
    /// Zero-terminated text the backend owns, valid until it is freed, as are the two below.
    std::optional<std::string> name{};
    std::optional<std::string> version_{};
    /// What its owners say of it, or empty text.
    std::optional<std::string> description{};
    std::size_t num_qubits{};
    bool is_online{};
    bool is_simulator{};
};

template <>
struct Convert<BackendInfo> {
    using Native = ::QraceBackendInfo;

    static BackendInfo from_native(const Native& native) {
        BackendInfo value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.version_ = generated::from_native<std::optional<std::string>>(native.version);
        value.description = generated::from_native<std::optional<std::string>>(native.description);
        value.num_qubits = generated::from_native<std::size_t>(native.num_qubits);
        value.is_online = generated::from_native<bool>(native.is_online);
        value.is_simulator = generated::from_native<bool>(native.is_simulator);
        return value;
    }
};

/// A time in which a quantum computer runs the jobs of one user.
struct Booking {
    /// Zero-terminated text the bookings own, valid until they are freed, as is the one below.
    std::optional<std::string> id{};
    /// Whose it is, or empty text: only they and administrators are told.
    std::optional<std::string> user_id{};
    /// In seconds since 1970, in UTC, as is the one below.
    double starts_at{};
    double ends_at{};
};

template <>
struct Convert<Booking> {
    using Native = ::QraceBooking;

    static Booking from_native(const Native& native) {
        Booking value;
        value.id = generated::from_native<std::optional<std::string>>(native.id);
        value.user_id = generated::from_native<std::optional<std::string>>(native.user_id);
        value.starts_at = generated::from_native<double>(native.starts_at);
        value.ends_at = generated::from_native<double>(native.ends_at);
        return value;
    }
};

/// What a quantum computer allows in a booking.
struct BookingRules {
    /// In seconds, as is the one below.
    double min_length{};
    double max_length{};
    /// The bookings of one user that may start on a day, in UTC.
    std::uint64_t max_per_day{};
    /// How many seconds the user may run nothing before jobs of others are run meanwhile.
    double max_idle_time{};
    /// How far ahead a booking may start, in days.
    std::uint64_t max_days_ahead{};
};

template <>
struct Convert<BookingRules> {
    using Native = ::QraceBookingRules;

    static BookingRules from_native(const Native& native) {
        BookingRules value;
        value.min_length = generated::from_native<double>(native.min_length);
        value.max_length = generated::from_native<double>(native.max_length);
        value.max_per_day = generated::from_native<std::uint64_t>(native.max_per_day);
        value.max_idle_time = generated::from_native<double>(native.max_idle_time);
        value.max_days_ahead = generated::from_native<std::uint64_t>(native.max_days_ahead);
        return value;
    }
};

/// A complex number: a real and an imaginary part.
struct Complex {
    double re{};
    double im{};
};

template <>
struct Convert<Complex> {
    using Native = ::QraceComplex;

    static Native to_native(const Complex& value, Arena& arena) {
        Native native{};
        native.re = generated::to_native(value.re, arena);
        native.im = generated::to_native(value.im, arena);
        return native;
    }

    static Complex from_native(const Native& native) {
        Complex value;
        value.re = generated::from_native<double>(native.re);
        value.im = generated::from_native<double>(native.im);
        return value;
    }
};

/// One key and its count: a value of the bits and how many shots measured it, or the name of
/// an operation and how many of it a circuit has.
struct Count {
    /// A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
    /// a register last, and the registers apart by a space, the first register last.
    /// Zero-terminated text the counts own, valid until the counts are freed.
    std::optional<std::string> key{};
    std::uint64_t count{};
};

template <>
struct Convert<Count> {
    using Native = ::QraceCount;

    static Count from_native(const Native& native) {
        Count value;
        value.key = generated::from_native<std::optional<std::string>>(native.key);
        value.count = generated::from_native<std::uint64_t>(native.count);
        return value;
    }
};

/// Two qubits of a device that a gate can be on, whichever is the first.
struct Coupling {
    std::size_t qubit1{};
    std::size_t qubit2{};
};

template <>
struct Convert<Coupling> {
    using Native = ::QraceCoupling;

    static Native to_native(const Coupling& value, Arena& arena) {
        Native native{};
        native.qubit1 = generated::to_native(value.qubit1, arena);
        native.qubit2 = generated::to_native(value.qubit2, arena);
        return native;
    }

    static Coupling from_native(const Native& native) {
        Coupling value;
        value.qubit1 = generated::from_native<std::size_t>(native.qubit1);
        value.qubit2 = generated::from_native<std::size_t>(native.qubit2);
        return value;
    }
};

/// How a job was measured.
struct JobDataInfo {
    /// Zero-terminated text the data own, valid until they are freed.
    std::optional<std::string> job_id{};
    MeasLevel meas_level{};
    MeasReturnType meas_return{};
    /// How many times each circuit was run.
    std::uint64_t shots{};
    std::size_t measurement_count{};
};

template <>
struct Convert<JobDataInfo> {
    using Native = ::QraceJobDataInfo;

    static JobDataInfo from_native(const Native& native) {
        JobDataInfo value;
        value.job_id = generated::from_native<std::optional<std::string>>(native.job_id);
        value.meas_level = generated::from_native<MeasLevel>(native.meas_level);
        value.meas_return = generated::from_native<MeasReturnType>(native.meas_return);
        value.shots = generated::from_native<std::uint64_t>(native.shots);
        value.measurement_count = generated::from_native<std::size_t>(native.measurement_count);
        return value;
    }
};

/// One measurement of a circuit.
struct Measurement {
    /// The place of the circuit in the job, from 0.
    std::size_t circuit{};
    /// The number that the backend's owners know the qubit by, as 12 of `q12`.
    std::int64_t qubit{};
    /// The bit of the circuit that it was measured into.
    std::size_t clbit{};
    /// At `QRACE_MEAS_RAW`, the frequency that the signal is still at, in Hz; 0 at the others.
    double frequency{};
    /// At `QRACE_MEAS_RAW`, the seconds from where the phase of that frequency is zero to the
    /// first point; 0 at the others.
    double start{};
};

template <>
struct Convert<Measurement> {
    using Native = ::QraceMeasurement;

    static Measurement from_native(const Native& native) {
        Measurement value;
        value.circuit = generated::from_native<std::size_t>(native.circuit);
        value.qubit = generated::from_native<std::int64_t>(native.qubit);
        value.clbit = generated::from_native<std::size_t>(native.clbit);
        value.frequency = generated::from_native<double>(native.frequency);
        value.start = generated::from_native<double>(native.start);
        return value;
    }
};

/// One Pauli string of an observable, and the number it is multiplied by.
struct PauliTerm {
    /// Zero-terminated text the observable owns, valid until the observable is freed.
    std::optional<std::string> label{};
    double coefficient{};
};

template <>
struct Convert<PauliTerm> {
    using Native = ::QracePauliTerm;

    static PauliTerm from_native(const Native& native) {
        PauliTerm value;
        value.label = generated::from_native<std::optional<std::string>>(native.label);
        value.coefficient = generated::from_native<double>(native.coefficient);
        return value;
    }
};

/// A group of users with time on the backends of a cloud.
struct Project {
    /// Zero-terminated text the projects own, valid until they are freed, as are the two below.
    std::optional<std::string> id{};
    std::optional<std::string> name{};
    /// It may be empty text.
    std::optional<std::string> description{};
    /// Whether it is the one that a user has to themselves.
    bool is_personal{};
    /// Whether it may run jobs.
    bool is_active{};
    /// Whether its jobs may have pulses of their own.
    bool is_pulse_allowed{};
    /// The seconds left on the backends, which its last job may have made negative.
    double qpu_seconds{};
};

template <>
struct Convert<Project> {
    using Native = ::QraceProject;

    static Project from_native(const Native& native) {
        Project value;
        value.id = generated::from_native<std::optional<std::string>>(native.id);
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.description = generated::from_native<std::optional<std::string>>(native.description);
        value.is_personal = generated::from_native<bool>(native.is_personal);
        value.is_active = generated::from_native<bool>(native.is_active);
        value.is_pulse_allowed = generated::from_native<bool>(native.is_pulse_allowed);
        value.qpu_seconds = generated::from_native<double>(native.qpu_seconds);
        return value;
    }
};

/// Qubits or bits declared under one name.
struct Register {
    /// Zero-terminated text the circuit owns, valid until the circuit is freed.
    std::optional<std::string> name{};
    std::size_t size{};
    /// Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
    /// `q[1]`. One declared without, as `qubit q;`, is `q`.
    bool is_indexed{};
};

template <>
struct Convert<Register> {
    using Native = ::QraceRegister;

    static Register from_native(const Native& native) {
        Register value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.size = generated::from_native<std::size_t>(native.size);
        value.is_indexed = generated::from_native<bool>(native.is_indexed);
        return value;
    }
};

/// What a user asked a cloud for, and what became of it.
struct Request {
    /// Zero-terminated text the requests own, valid until they are freed, as is each below.
    std::optional<std::string> id{};
    /// What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
    std::optional<std::string> kind{};
    /// The name of the project it is about.
    std::optional<std::string> project_name{};
    /// The seconds that it asks for, or 0 if it is for something else.
    double qpu_seconds{};
    /// Why, as its user said.
    std::optional<std::string> reason{};
    RequestStatus status{};
    /// What the one who decided had to say, or empty text.
    std::optional<std::string> answer{};
    /// The seconds that it was granted, or 0.
    double granted_qpu_seconds{};
    /// In seconds since 1970, in UTC.
    double created_at{};
};

template <>
struct Convert<Request> {
    using Native = ::QraceRequest;

    static Request from_native(const Native& native) {
        Request value;
        value.id = generated::from_native<std::optional<std::string>>(native.id);
        value.kind = generated::from_native<std::optional<std::string>>(native.kind);
        value.project_name = generated::from_native<std::optional<std::string>>(native.project_name);
        value.qpu_seconds = generated::from_native<double>(native.qpu_seconds);
        value.reason = generated::from_native<std::optional<std::string>>(native.reason);
        value.status = generated::from_native<RequestStatus>(native.status);
        value.answer = generated::from_native<std::optional<std::string>>(native.answer);
        value.granted_qpu_seconds = generated::from_native<double>(native.granted_qpu_seconds);
        value.created_at = generated::from_native<double>(native.created_at);
        return value;
    }
};

}  // namespace qrace::generated
