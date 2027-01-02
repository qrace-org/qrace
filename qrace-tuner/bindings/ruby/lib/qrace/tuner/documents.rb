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

require 'json'

module Qrace::Tuner
  # What is read from the text of a document, and checked. The classes below are each one kind.
  class Document
    # The format of a file, by the end of its name.
    FORMATS = { '.json' => :json, '.toml' => :toml, '.yaml' => :yaml, '.yml' => :yaml }.freeze
    private_constant :FORMATS

    # Reads a file by the end of its name: `.json` or `.toml`, and for the hardware `.json`, `.yaml` or `.yml`.
    def self.from_file(path)
      format = FORMATS.fetch(File.extname(path).downcase) do
        raise ArgumentError, "#{path} ends in none of #{FORMATS.keys.join(', ')}"
      end
      # Some editors start a file with a byte order mark.
      new(read(File.read(path, encoding: 'BOM|UTF-8'), format))
    end

    # Reads the text of JSON.
    def self.from_json(text) = new(read(text, :json))

    # What the library knows the document by.
    attr_reader :handle # :nodoc:

    def initialize(handle) # :nodoc:
      @handle = handle
    end

    # Gives what was read as a Hash.
    def to_h = JSON.parse(to_json)
  end

  # What is known of the chip before it is tuned: tergite-tuner's `device_config.toml`.
  class DeviceConfig < Document
    # Reads the text of TOML.
    def self.from_toml(text) = new(read(text, :toml))

    def self.read(text, format) = QraceTunerLayer.device_config_read(text, format)
    private_class_method :read

    # Gives the configuration as the text of JSON.
    def to_json(*) = QraceTunerLayer.device_config_to_json(handle)
  end

  # How each node is run where its defaults do not do: tergite-tuner's `node_config.toml`.
  class NodeConfig < Document
    # Reads the text of TOML.
    def self.from_toml(text) = new(read(text, :toml))

    def self.read(text, format) = QraceTunerLayer.node_config_read(text, format)
    private_class_method :read

    # Gives the configuration as the text of JSON.
    def to_json(*) = QraceTunerLayer.node_config_to_json(handle)
  end

  # The modules of each cluster, and what they are wired to: a hardware configuration of qblox-scheduler.
  class HardwareConfig < Document
    # Reads the text of YAML.
    def self.from_yaml(text) = new(read(text, :yaml))

    def self.read(text, format) = QraceTunerLayer.hardware_config_read(text, format)
    private_class_method :read

    # Gives the configuration as the text of JSON.
    def to_json(*) = QraceTunerLayer.hardware_config_to_json(handle)
  end

  # The DAC that biases each coupler, its ramp and its limit: tergite-tuner's `spi_config.toml`.
  class SpiConfig < Document
    # Reads the text of TOML.
    def self.from_toml(text) = new(read(text, :toml))

    def self.read(text, format) = QraceTunerLayer.spi_config_read(text, format)
    private_class_method :read

    # Gives the configuration as the text of JSON.
    def to_json(*) = QraceTunerLayer.spi_config_to_json(handle)
  end

  # How far a session may go. What is beyond a limit fails its node before it is played or set.
  class Limits < Document
    # Reads the text of TOML.
    def self.from_toml(text) = new(read(text, :toml))

    def self.read(text, format) = QraceTunerLayer.limits_read(text, format)
    private_class_method :read

    # Gives the limits as the text of JSON.
    def to_json(*) = QraceTunerLayer.limits_to_json(handle)
  end

  # What the nodes found of each qubit and coupler, and which of them it is calibrated for: tergite-tuner's
  # `results.json`.
  class DeviceState < Document
    # Reads the text of TOML.
    def self.from_toml(text) = new(read(text, :toml))

    def self.read(text, format) = QraceTunerLayer.device_state_read(text, format)
    private_class_method :read

    # Gives the state as the text of JSON.
    def to_json(*) = QraceTunerLayer.device_state_to_json(handle)

    # Gives the state as the text of a calibration seed file, `calibration.seed.toml`, which qrace-runner starts from.
    def to_calibration_seed = QraceTunerLayer.device_state_to_calibration_seed(handle)
  end
end
