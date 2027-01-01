# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

require_relative 'native'
require_relative 'runtime'

module QraceControlLayer
  # What a sequencer acquired, by name, from `qrace_control_qblox_get_acquisitions`.
  class Acquisitions < NativeHandle
    FREE = Native::ACQUISITIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A channel map a cluster answered with, from `qrace_control_qblox_get_channel_map`.
  class Channels < NativeHandle
    FREE = Native::CHANNELS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What one cluster runs.
  class ClusterInstructions < NativeHandle
    FREE = Native::CLUSTER_INSTRUCTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # The instructions of each cluster, by name, and the settings of the instruments outside them.
  class CompiledInstructions < NativeHandle
    FREE = Native::COMPILED_INSTRUCTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What an OpenQASM 3 program is given when it is converted: the values of its inputs, the files
  # it includes, how long `1dt` is and the device whose gates are timed.
  class ConversionOptions < NativeHandle
    FREE = Native::CONVERSION_OPTIONS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A qblox-scheduler device configuration, checked.
  class DeviceConfig < NativeHandle
    FREE = Native::DEVICE_CONFIG_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # A qblox-scheduler hardware configuration, checked.
  class HardwareConfig < NativeHandle
    FREE = Native::HARDWARE_CONFIG_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # The numbers `qrace_control_qblox_join_bits` made.
  class Numbers < NativeHandle
    FREE = Native::NUMBERS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # An operation of a schedule, checked.
  class Operation < NativeHandle
    FREE = Native::OPERATION_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # The outputs of a program, by name, from `qrace_control_compute_outputs`.
  class Outputs < NativeHandle
    FREE = Native::OUTPUTS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # An open connection to a Qblox cluster. Use it from one thread at a time.
  class QbloxCluster < NativeHandle
    FREE = Native::QBLOX_CLOSE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What stops the ramps of an SPI rack, and tells whether one is under way. It may be used
  # from any thread, also while another uses the rack, and after the rack is closed.
  class RampControl < NativeHandle
    FREE = Native::RAMP_CONTROL_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What a run measured, by acquisition label, from `qrace_control_qblox_get_results`.
  class Results < NativeHandle
    FREE = Native::RESULTS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What stops the run of a cluster. It may be used from any thread, also while another uses the
  # cluster, and after the cluster is closed.
  class RunControl < NativeHandle
    FREE = Native::RUN_CONTROL_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A schedule of gates and pulse-level operations, checked.
  class Schedule < NativeHandle
    FREE = Native::SCHEDULE_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A schedule being built: operations are added to it one by one.
  class ScheduleBuilder < NativeHandle
    FREE = Native::SCHEDULE_BUILDER_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What one sequencer runs, checked.
  class Sequence < NativeHandle
    FREE = Native::SEQUENCE_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # What a sequencer answered, from `qrace_control_qblox_get_sequencer_status`.
  class SequencerReport < NativeHandle
    FREE = Native::SEQUENCER_REPORT_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # An open connection to an SPI rack. It is used by one thread at a time.
  class SpiRack < NativeHandle
    FREE = Native::SPI_RACK_CLOSE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A schedule whose operations each have a time, checked.
  class TimedSchedule < NativeHandle
    FREE = Native::TIMED_SCHEDULE_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end
end
