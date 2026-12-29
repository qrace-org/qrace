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
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

#pragma once

#include <stdexcept>

#include <qrace_twin.h>

#include "runtime.hpp"

namespace qrace_twin::generated {

/// How the text of a chip or a wiring is written. Defined alike in `qrace_control.h`.
enum class QraceControlFormat {
    json = 0,
    yaml = 1,
    toml = 2,
};

template <>
struct Convert<QraceControlFormat> {
    using Native = ::QraceControlFormat;

    static ::QraceControlFormat to_native(QraceControlFormat value, Arena&) {
        switch (value) {
        case QraceControlFormat::json:
            return ::QRACE_CONTROL_FORMAT_JSON;
        case QraceControlFormat::yaml:
            return ::QRACE_CONTROL_FORMAT_YAML;
        case QraceControlFormat::toml:
            return ::QRACE_CONTROL_FORMAT_TOML;
        }
        throw std::invalid_argument("no value of QraceControlFormat is " + std::to_string(static_cast<int>(value)));
    }

    static QraceControlFormat from_native(::QraceControlFormat native) {
        return static_cast<QraceControlFormat>(native);
    }
};

/// The type of a module of a twin's cluster.
enum class ModuleType {
    qcm = 0,
    qcm_rf = 1,
    qrm = 2,
    qrm_rf = 3,
    qtm = 4,
};

template <>
struct Convert<ModuleType> {
    using Native = ::QraceTwinModuleType;

    static ::QraceTwinModuleType to_native(ModuleType value, Arena&) {
        switch (value) {
        case ModuleType::qcm:
            return ::QRACE_TWIN_QCM;
        case ModuleType::qcm_rf:
            return ::QRACE_TWIN_QCM_RF;
        case ModuleType::qrm:
            return ::QRACE_TWIN_QRM;
        case ModuleType::qrm_rf:
            return ::QRACE_TWIN_QRM_RF;
        case ModuleType::qtm:
            return ::QRACE_TWIN_QTM;
        }
        throw std::invalid_argument("no value of ModuleType is " + std::to_string(static_cast<int>(value)));
    }

    static ModuleType from_native(::QraceTwinModuleType native) {
        return static_cast<ModuleType>(native);
    }
};

/// Where a drive's carrier goes by a positive phase shift.
enum class PhaseDirection {
    /// Behind, as the `Rz` of `qblox-scheduler` needs. It is the default.
    behind = 0,
    /// Ahead, as Qblox documents.
    ahead = 1,
};

template <>
struct Convert<PhaseDirection> {
    using Native = ::QraceTwinPhaseDirection;

    static ::QraceTwinPhaseDirection to_native(PhaseDirection value, Arena&) {
        switch (value) {
        case PhaseDirection::behind:
            return ::QRACE_TWIN_PHASE_BEHIND;
        case PhaseDirection::ahead:
            return ::QRACE_TWIN_PHASE_AHEAD;
        }
        throw std::invalid_argument("no value of PhaseDirection is " + std::to_string(static_cast<int>(value)));
    }

    static PhaseDirection from_native(::QraceTwinPhaseDirection native) {
        return static_cast<PhaseDirection>(native);
    }
};

/// What a call came to. Anything but `QRACE_TWIN_OK` is a failure.
enum class Status {
    ok = 0,
    /// The caller passed a value that cannot be used: a chip, a wiring or an option the twin
    /// refuses, or a null pointer.
    invalid_input = 1,
    /// An instrument of the twin could not listen on a port.
    listen_error = 2,
    /// A fault in the twin itself.
    internal_error = 3,
};

template <>
struct Convert<Status> {
    using Native = ::QraceTwinStatus;

    static ::QraceTwinStatus to_native(Status value, Arena&) {
        switch (value) {
        case Status::ok:
            return ::QRACE_TWIN_OK;
        case Status::invalid_input:
            return ::QRACE_TWIN_INVALID_INPUT;
        case Status::listen_error:
            return ::QRACE_TWIN_LISTEN_ERROR;
        case Status::internal_error:
            return ::QRACE_TWIN_INTERNAL_ERROR;
        }
        throw std::invalid_argument("no value of Status is " + std::to_string(static_cast<int>(value)));
    }

    static Status from_native(::QraceTwinStatus native) {
        return static_cast<Status>(native);
    }
};

}  // namespace qrace_twin::generated
