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

#include <memory>

#include <rfqontrol.h>

namespace rfqontrol::generated {

struct FreeAcquisitions {
    void operator()(::RfqAcquisitions* pointer) const {
        ::rfq_acquisitions_free(pointer);
    }
};

/// What a sequencer acquired, by name, from `rfq_qblox_get_acquisitions`.
using Acquisitions = std::unique_ptr<::RfqAcquisitions, FreeAcquisitions>;

struct FreeChannels {
    void operator()(::RfqChannels* pointer) const {
        ::rfq_channels_free(pointer);
    }
};

/// A channel map a cluster answered with, from `rfq_qblox_get_channel_map`.
using Channels = std::unique_ptr<::RfqChannels, FreeChannels>;

struct FreeClusterInstructions {
    void operator()(::RfqClusterInstructions* pointer) const {
        ::rfq_cluster_instructions_free(pointer);
    }
};

/// What one cluster runs.
using ClusterInstructions = std::unique_ptr<::RfqClusterInstructions, FreeClusterInstructions>;

struct FreeCompiledInstructions {
    void operator()(::RfqCompiledInstructions* pointer) const {
        ::rfq_compiled_instructions_free(pointer);
    }
};

/// The instructions of each cluster, by name, and the settings of the instruments outside them.
using CompiledInstructions = std::unique_ptr<::RfqCompiledInstructions, FreeCompiledInstructions>;

struct FreeConversionOptions {
    void operator()(::RfqConversionOptions* pointer) const {
        ::rfq_conversion_options_free(pointer);
    }
};

/// What an OpenQASM 3 program is given when it is converted: the values of its inputs, the files
/// it includes, how long `1dt` is and the device whose gates are timed.
using ConversionOptions = std::unique_ptr<::RfqConversionOptions, FreeConversionOptions>;

struct FreeDeviceConfig {
    void operator()(::RfqDeviceConfig* pointer) const {
        ::rfq_device_config_free(pointer);
    }
};

/// A qblox-scheduler device configuration, checked.
using DeviceConfig = std::unique_ptr<::RfqDeviceConfig, FreeDeviceConfig>;

struct FreeHardwareConfig {
    void operator()(::RfqHardwareConfig* pointer) const {
        ::rfq_hardware_config_free(pointer);
    }
};

/// A qblox-scheduler hardware configuration, checked.
using HardwareConfig = std::unique_ptr<::RfqHardwareConfig, FreeHardwareConfig>;

struct FreeNumbers {
    void operator()(::RfqNumbers* pointer) const {
        ::rfq_numbers_free(pointer);
    }
};

/// The numbers `rfq_qblox_join_bits` made.
using Numbers = std::unique_ptr<::RfqNumbers, FreeNumbers>;

struct FreeOperation {
    void operator()(::RfqOperation* pointer) const {
        ::rfq_operation_free(pointer);
    }
};

/// An operation of a schedule, checked.
using Operation = std::unique_ptr<::RfqOperation, FreeOperation>;

struct FreeOutputs {
    void operator()(::RfqOutputs* pointer) const {
        ::rfq_outputs_free(pointer);
    }
};

/// The outputs of a program, by name, from `rfq_compute_outputs`.
using Outputs = std::unique_ptr<::RfqOutputs, FreeOutputs>;

struct FreeQbloxCluster {
    void operator()(::RfqQbloxCluster* pointer) const {
        ::rfq_qblox_close(pointer);
    }
};

/// An open connection to a Qblox cluster. Use it from one thread at a time.
using QbloxCluster = std::unique_ptr<::RfqQbloxCluster, FreeQbloxCluster>;

struct FreeRampControl {
    void operator()(::RfqRampControl* pointer) const {
        ::rfq_ramp_control_free(pointer);
    }
};

/// What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
/// from any thread, also while another uses the rack, and after the rack is closed.
using RampControl = std::unique_ptr<::RfqRampControl, FreeRampControl>;

struct FreeResults {
    void operator()(::RfqResults* pointer) const {
        ::rfq_results_free(pointer);
    }
};

/// What a run measured, by acquisition label, from `rfq_qblox_get_results`.
using Results = std::unique_ptr<::RfqResults, FreeResults>;

struct FreeSchedule {
    void operator()(::RfqSchedule* pointer) const {
        ::rfq_schedule_free(pointer);
    }
};

/// A schedule of gates and pulse-level operations, checked.
using Schedule = std::unique_ptr<::RfqSchedule, FreeSchedule>;

struct FreeScheduleBuilder {
    void operator()(::RfqScheduleBuilder* pointer) const {
        ::rfq_schedule_builder_free(pointer);
    }
};

/// A schedule being built: operations are added to it one by one.
using ScheduleBuilder = std::unique_ptr<::RfqScheduleBuilder, FreeScheduleBuilder>;

struct FreeSequence {
    void operator()(::RfqSequence* pointer) const {
        ::rfq_sequence_free(pointer);
    }
};

/// What one sequencer runs, checked.
using Sequence = std::unique_ptr<::RfqSequence, FreeSequence>;

struct FreeSequencerReport {
    void operator()(::RfqSequencerReport* pointer) const {
        ::rfq_sequencer_report_free(pointer);
    }
};

/// What a sequencer answered, from `rfq_qblox_get_sequencer_status`.
using SequencerReport = std::unique_ptr<::RfqSequencerReport, FreeSequencerReport>;

struct FreeSpiRack {
    void operator()(::RfqSpiRack* pointer) const {
        ::rfq_spi_rack_close(pointer);
    }
};

/// An open connection to an SPI rack. It is used by one thread at a time.
using SpiRack = std::unique_ptr<::RfqSpiRack, FreeSpiRack>;

struct FreeTimedSchedule {
    void operator()(::RfqTimedSchedule* pointer) const {
        ::rfq_timed_schedule_free(pointer);
    }
};

/// A schedule whose operations each have a time, checked.
using TimedSchedule = std::unique_ptr<::RfqTimedSchedule, FreeTimedSchedule>;

}  // namespace rfqontrol::generated
