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
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

#pragma once

#include <memory>

#include <qrace_control.h>

namespace qrace_control::generated {

struct FreeAcquisitions {
    void operator()(::QraceControlAcquisitions* pointer) const {
        ::qrace_control_acquisitions_free(pointer);
    }
};

/// What a sequencer acquired, by name, from `qrace_control_qblox_get_acquisitions`.
using Acquisitions = std::unique_ptr<::QraceControlAcquisitions, FreeAcquisitions>;

struct FreeChannels {
    void operator()(::QraceControlChannels* pointer) const {
        ::qrace_control_channels_free(pointer);
    }
};

/// A channel map a cluster answered with, from `qrace_control_qblox_get_channel_map`.
using Channels = std::unique_ptr<::QraceControlChannels, FreeChannels>;

struct FreeClusterInstructions {
    void operator()(::QraceControlClusterInstructions* pointer) const {
        ::qrace_control_cluster_instructions_free(pointer);
    }
};

/// What one cluster runs.
using ClusterInstructions = std::unique_ptr<::QraceControlClusterInstructions, FreeClusterInstructions>;

struct FreeCompiledInstructions {
    void operator()(::QraceControlCompiledInstructions* pointer) const {
        ::qrace_control_compiled_instructions_free(pointer);
    }
};

/// The instructions of each cluster, by name, and the settings of the instruments outside them.
using CompiledInstructions = std::unique_ptr<::QraceControlCompiledInstructions, FreeCompiledInstructions>;

struct FreeConversionOptions {
    void operator()(::QraceControlConversionOptions* pointer) const {
        ::qrace_control_conversion_options_free(pointer);
    }
};

/// What an OpenQASM 3 program is given when it is converted: the values of its inputs, the files
/// it includes, how long `1dt` is and the device whose gates are timed.
using ConversionOptions = std::unique_ptr<::QraceControlConversionOptions, FreeConversionOptions>;

struct FreeDeviceConfig {
    void operator()(::QraceControlDeviceConfig* pointer) const {
        ::qrace_control_device_config_free(pointer);
    }
};

/// A qblox-scheduler device configuration, checked.
using DeviceConfig = std::unique_ptr<::QraceControlDeviceConfig, FreeDeviceConfig>;

struct FreeHardwareConfig {
    void operator()(::QraceControlHardwareConfig* pointer) const {
        ::qrace_control_hardware_config_free(pointer);
    }
};

/// A qblox-scheduler hardware configuration, checked.
using HardwareConfig = std::unique_ptr<::QraceControlHardwareConfig, FreeHardwareConfig>;

struct FreeNumbers {
    void operator()(::QraceControlNumbers* pointer) const {
        ::qrace_control_numbers_free(pointer);
    }
};

/// The numbers `qrace_control_qblox_join_bits` made.
using Numbers = std::unique_ptr<::QraceControlNumbers, FreeNumbers>;

struct FreeOperation {
    void operator()(::QraceControlOperation* pointer) const {
        ::qrace_control_operation_free(pointer);
    }
};

/// An operation of a schedule, checked.
using Operation = std::unique_ptr<::QraceControlOperation, FreeOperation>;

struct FreeOutputs {
    void operator()(::QraceControlOutputs* pointer) const {
        ::qrace_control_outputs_free(pointer);
    }
};

/// The outputs of a program, by name, from `qrace_control_compute_outputs`.
using Outputs = std::unique_ptr<::QraceControlOutputs, FreeOutputs>;

struct FreeQbloxCluster {
    void operator()(::QraceControlQbloxCluster* pointer) const {
        ::qrace_control_qblox_close(pointer);
    }
};

/// An open connection to a Qblox cluster. Use it from one thread at a time.
using QbloxCluster = std::unique_ptr<::QraceControlQbloxCluster, FreeQbloxCluster>;

struct FreeRampControl {
    void operator()(::QraceControlRampControl* pointer) const {
        ::qrace_control_ramp_control_free(pointer);
    }
};

/// What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
/// from any thread, also while another uses the rack, and after the rack is closed.
using RampControl = std::unique_ptr<::QraceControlRampControl, FreeRampControl>;

struct FreeResults {
    void operator()(::QraceControlResults* pointer) const {
        ::qrace_control_results_free(pointer);
    }
};

/// What a run measured, by acquisition label, from `qrace_control_qblox_get_results`.
using Results = std::unique_ptr<::QraceControlResults, FreeResults>;

struct FreeRunControl {
    void operator()(::QraceControlRunControl* pointer) const {
        ::qrace_control_run_control_free(pointer);
    }
};

/// What stops the run of a cluster. It may be used from any thread, also while another uses the
/// cluster, and after the cluster is closed.
using RunControl = std::unique_ptr<::QraceControlRunControl, FreeRunControl>;

struct FreeSchedule {
    void operator()(::QraceControlSchedule* pointer) const {
        ::qrace_control_schedule_free(pointer);
    }
};

/// A schedule of gates and pulse-level operations, checked.
using Schedule = std::unique_ptr<::QraceControlSchedule, FreeSchedule>;

struct FreeScheduleBuilder {
    void operator()(::QraceControlScheduleBuilder* pointer) const {
        ::qrace_control_schedule_builder_free(pointer);
    }
};

/// A schedule being built: operations are added to it one by one.
using ScheduleBuilder = std::unique_ptr<::QraceControlScheduleBuilder, FreeScheduleBuilder>;

struct FreeSequence {
    void operator()(::QraceControlSequence* pointer) const {
        ::qrace_control_sequence_free(pointer);
    }
};

/// What one sequencer runs, checked.
using Sequence = std::unique_ptr<::QraceControlSequence, FreeSequence>;

struct FreeSequencerReport {
    void operator()(::QraceControlSequencerReport* pointer) const {
        ::qrace_control_sequencer_report_free(pointer);
    }
};

/// What a sequencer answered, from `qrace_control_qblox_get_sequencer_status`.
using SequencerReport = std::unique_ptr<::QraceControlSequencerReport, FreeSequencerReport>;

struct FreeSpiRack {
    void operator()(::QraceControlSpiRack* pointer) const {
        ::qrace_control_spi_rack_close(pointer);
    }
};

/// An open connection to an SPI rack. It is used by one thread at a time.
using SpiRack = std::unique_ptr<::QraceControlSpiRack, FreeSpiRack>;

struct FreeTimedSchedule {
    void operator()(::QraceControlTimedSchedule* pointer) const {
        ::qrace_control_timed_schedule_free(pointer);
    }
};

/// A schedule whose operations each have a time, checked.
using TimedSchedule = std::unique_ptr<::QraceControlTimedSchedule, FreeTimedSchedule>;

}  // namespace qrace_control::generated
