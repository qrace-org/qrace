// This code is part of rfqontrol-tuner.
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
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

#pragma once

#include <memory>

#include <rfqontrol_tuner.h>

namespace rfqontrol_tuner::generated {

struct FreeDataset {
    void operator()(::RfqTunerDataset* pointer) const {
        ::rfq_tuner_dataset_free(pointer);
    }
};

/// What a node measured: its axes and variables by name, and what it was run with.
using Dataset = std::unique_ptr<::RfqTunerDataset, FreeDataset>;

struct FreeDeviceConfig {
    void operator()(::RfqTunerDeviceConfig* pointer) const {
        ::rfq_tuner_device_config_free(pointer);
    }
};

/// tergite-tuner's `device_config.toml`, checked.
using DeviceConfig = std::unique_ptr<::RfqTunerDeviceConfig, FreeDeviceConfig>;

struct FreeDeviceState {
    void operator()(::RfqTunerDeviceState* pointer) const {
        ::rfq_tuner_device_state_free(pointer);
    }
};

/// The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
using DeviceState = std::unique_ptr<::RfqTunerDeviceState, FreeDeviceState>;

struct FreeFits {
    void operator()(::RfqTunerFits* pointer) const {
        ::rfq_tuner_fits_free(pointer);
    }
};

/// The values an analysis found of one element, by name.
using Fits = std::unique_ptr<::RfqTunerFits, FreeFits>;

struct FreeHardwareConfig {
    void operator()(::RfqTunerHardwareConfig* pointer) const {
        ::rfq_tuner_hardware_config_free(pointer);
    }
};

/// A qblox-scheduler hardware configuration, checked as rfqontrol checks it.
using HardwareConfig = std::unique_ptr<::RfqTunerHardwareConfig, FreeHardwareConfig>;

struct FreeNodeConfig {
    void operator()(::RfqTunerNodeConfig* pointer) const {
        ::rfq_tuner_node_config_free(pointer);
    }
};

/// tergite-tuner's `node_config.toml`, checked.
using NodeConfig = std::unique_ptr<::RfqTunerNodeConfig, FreeNodeConfig>;

struct FreeRun {
    void operator()(::RfqTunerRun* pointer) const {
        ::rfq_tuner_run_free(pointer);
    }
};

/// What a node found of each element, and what it measured, from `rfq_tuner_run_node` or a tune.
using Run = std::unique_ptr<::RfqTunerRun, FreeRun>;

struct FreeSession {
    void operator()(::RfqTunerSession* pointer) const {
        ::rfq_tuner_close(pointer);
    }
};

/// A calibration session: the device state, and the clusters it opened.
using Session = std::unique_ptr<::RfqTunerSession, FreeSession>;

struct FreeSessionConfig {
    void operator()(::RfqTunerSessionConfig* pointer) const {
        ::rfq_tuner_session_config_free(pointer);
    }
};

/// What a session is opened with: the qubits, the configurations, and where the instruments are. It is set up
/// by one thread at a time.
using SessionConfig = std::unique_ptr<::RfqTunerSessionConfig, FreeSessionConfig>;

struct FreeSpiConfig {
    void operator()(::RfqTunerSpiConfig* pointer) const {
        ::rfq_tuner_spi_config_free(pointer);
    }
};

/// tergite-tuner's `spi_config.toml`, checked.
using SpiConfig = std::unique_ptr<::RfqTunerSpiConfig, FreeSpiConfig>;

struct FreeTune {
    void operator()(::RfqTunerTune* pointer) const {
        ::rfq_tuner_tune_free(pointer);
    }
};

/// A tune of a session, or nodes of it run in order, as it goes from event to event. It is used by one thread at a
/// time.
using Tune = std::unique_ptr<::RfqTunerTune, FreeTune>;

}  // namespace rfqontrol_tuner::generated
