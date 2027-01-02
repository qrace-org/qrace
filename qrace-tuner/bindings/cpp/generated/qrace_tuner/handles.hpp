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
// Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

#pragma once

#include <memory>

#include <qrace_tuner.h>

namespace qrace_tuner::generated {

struct FreeDataset {
    void operator()(::QraceTunerDataset* pointer) const {
        ::qrace_tuner_dataset_free(pointer);
    }
};

/// What a node measured: its axes and variables by name, and what it was run with.
using Dataset = std::unique_ptr<::QraceTunerDataset, FreeDataset>;

struct FreeDeviceConfig {
    void operator()(::QraceTunerDeviceConfig* pointer) const {
        ::qrace_tuner_device_config_free(pointer);
    }
};

/// tergite-tuner's `device_config.toml`, checked.
using DeviceConfig = std::unique_ptr<::QraceTunerDeviceConfig, FreeDeviceConfig>;

struct FreeDeviceState {
    void operator()(::QraceTunerDeviceState* pointer) const {
        ::qrace_tuner_device_state_free(pointer);
    }
};

/// The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
using DeviceState = std::unique_ptr<::QraceTunerDeviceState, FreeDeviceState>;

struct FreeFits {
    void operator()(::QraceTunerFits* pointer) const {
        ::qrace_tuner_fits_free(pointer);
    }
};

/// The values an analysis found of one element, by name.
using Fits = std::unique_ptr<::QraceTunerFits, FreeFits>;

struct FreeHardwareConfig {
    void operator()(::QraceTunerHardwareConfig* pointer) const {
        ::qrace_tuner_hardware_config_free(pointer);
    }
};

/// A qblox-scheduler hardware configuration, checked as qrace-control checks it.
using HardwareConfig = std::unique_ptr<::QraceTunerHardwareConfig, FreeHardwareConfig>;

struct FreeLimits {
    void operator()(::QraceTunerLimits* pointer) const {
        ::qrace_tuner_limits_free(pointer);
    }
};

/// How far a session may go, checked.
using Limits = std::unique_ptr<::QraceTunerLimits, FreeLimits>;

struct FreeNodeConfig {
    void operator()(::QraceTunerNodeConfig* pointer) const {
        ::qrace_tuner_node_config_free(pointer);
    }
};

/// tergite-tuner's `node_config.toml`, checked.
using NodeConfig = std::unique_ptr<::QraceTunerNodeConfig, FreeNodeConfig>;

struct FreeRun {
    void operator()(::QraceTunerRun* pointer) const {
        ::qrace_tuner_run_free(pointer);
    }
};

/// What a node found of each element, and what it measured, from `qrace_tuner_run_node` or a tune.
using Run = std::unique_ptr<::QraceTunerRun, FreeRun>;

struct FreeSession {
    void operator()(::QraceTunerSession* pointer) const {
        ::qrace_tuner_close(pointer);
    }
};

/// A calibration session: the device state, and the clusters it opened.
using Session = std::unique_ptr<::QraceTunerSession, FreeSession>;

struct FreeSessionConfig {
    void operator()(::QraceTunerSessionConfig* pointer) const {
        ::qrace_tuner_session_config_free(pointer);
    }
};

/// What a session is opened with: the qubits, the configurations, and where the instruments are. It is set up
/// by one thread at a time.
using SessionConfig = std::unique_ptr<::QraceTunerSessionConfig, FreeSessionConfig>;

struct FreeSpiConfig {
    void operator()(::QraceTunerSpiConfig* pointer) const {
        ::qrace_tuner_spi_config_free(pointer);
    }
};

/// tergite-tuner's `spi_config.toml`, checked.
using SpiConfig = std::unique_ptr<::QraceTunerSpiConfig, FreeSpiConfig>;

struct FreeTune {
    void operator()(::QraceTunerTune* pointer) const {
        ::qrace_tuner_tune_free(pointer);
    }
};

/// A tune of a session, or nodes of it run in order, as it goes from event to event. It is used by one thread at a
/// time.
using Tune = std::unique_ptr<::QraceTunerTune, FreeTune>;

}  // namespace qrace_tuner::generated
