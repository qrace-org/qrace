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
# Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

require_relative 'native'
require_relative 'runtime'

module QraceTunerLayer
  # What a node measured: its axes and variables by name, and what it was run with.
  class Dataset < NativeHandle
    FREE = Native::DATASET_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # tergite-tuner's `device_config.toml`, checked.
  class DeviceConfig < NativeHandle
    FREE = Native::DEVICE_CONFIG_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # The device state, as tergite-tuner's `results.json`: each element's values, and its status per node.
  class DeviceState < NativeHandle
    FREE = Native::DEVICE_STATE_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # The values an analysis found of one element, by name.
  class Fits < NativeHandle
    FREE = Native::FITS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # A qblox-scheduler hardware configuration, checked as qrace-control checks it.
  class HardwareConfig < NativeHandle
    FREE = Native::HARDWARE_CONFIG_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How far a session may go, checked.
  class Limits < NativeHandle
    FREE = Native::LIMITS_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # tergite-tuner's `node_config.toml`, checked.
  class NodeConfig < NativeHandle
    FREE = Native::NODE_CONFIG_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # What a node found of each element, and what it measured, from `qrace_tuner_run_node` or a tune.
  class Run < NativeHandle
    FREE = Native::RUN_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # A calibration session: the device state, and the clusters it opened.
  class Session < NativeHandle
    FREE = Native::CLOSE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # What a session is opened with: the qubits, the configurations, and where the instruments are. It is set up
  # by one thread at a time.
  class SessionConfig < NativeHandle
    FREE = Native::SESSION_CONFIG_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # tergite-tuner's `spi_config.toml`, checked.
  class SpiConfig < NativeHandle
    FREE = Native::SPI_CONFIG_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # A tune of a session, or nodes of it run in order, as it goes from event to event. It is used by one thread at a
  # time.
  class Tune < NativeHandle
    FREE = Native::TUNE_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end
end
