# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

module Rfqontrol
  # What is read from the text of a document, and written as JSON. The classes below are each one kind.
  class Document
    # The format of a file, by the end of its name.
    FORMATS = { '.json' => :json, '.toml' => :toml, '.yaml' => :yaml, '.yml' => :yaml }.freeze
    private_constant :FORMATS

    # Reads a file whose name ends in `.json`, `.yaml` or `.yml`, or in `.toml` for a chip and its wiring.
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
  end

  # The configuration of a device: its qubits, and how each gate is played on them.
  class DeviceConfig < Document
    # Reads the text of YAML.
    def self.from_yaml(text) = new(read(text, :yaml))

    def self.read(text, format) = RfqontrolLayer.device_config_read(text, format)
    private_class_method :read

    # Gives the configuration as the text of JSON.
    def to_json(*) = RfqontrolLayer.device_config_to_json(handle)
  end

  # The configuration of the hardware: its clusters, and what each of their ports is wired to.
  class HardwareConfig < Document
    # Reads the text of YAML.
    def self.from_yaml(text) = new(read(text, :yaml))

    def self.read(text, format) = RfqontrolLayer.hardware_config_read(text, format)
    private_class_method :read

    # Gives the configuration as the text of JSON.
    def to_json(*) = RfqontrolLayer.hardware_config_to_json(handle)
  end

  # What one cluster does to run a program: its settings, and what each of its sequencers plays. Another process than
  # compiled it reads it with `from_json`.
  class ClusterInstructions < Document
    def self.read(text, format) = RfqontrolLayer.cluster_instructions_read(text, format)
    private_class_method :read

    # Gives the instructions as the text of JSON.
    def to_json(*) = RfqontrolLayer.cluster_instructions_to_json(handle)
  end

  # The chip a twin plays: its transmons, resonators and couplers.
  #
  # It is read, or made of values: `Chip.new(transmons: { 'q0' => Transmon.new(...) }, resonators: { ... })`, with
  # `couplers`, `static_zz`, `noise_seed` and `flux_phase_bins` as wanted.
  class Chip < Document
    # Reads the text of TOML.
    def self.from_toml(text) = new(read(text, :toml))

    def self.read(text, format) = RfqontrolTwinLayer.chip_read(text, format)
    private_class_method :read

    def initialize(handle = nil, **values) # :nodoc:
      super(handle || RfqontrolTwinLayer.chip_new(TwinValues.make_chip(**values)))
    end

    # Gives the chip as the text of JSON.
    def to_json(*) = RfqontrolTwinLayer.chip_to_json(handle)
  end

  # What each line of a chip is wired to.
  #
  # It is read, or made of values: `Wiring.new(drives: { 'q0' => Connector.new(...) }, feedlines: [...])`, with
  # `fluxes` and `biases` by coupler, `crosstalk` and `synq` as wanted.
  class Wiring < Document
    # Reads the text of TOML.
    def self.from_toml(text) = new(read(text, :toml))

    def self.read(text, format) = RfqontrolTwinLayer.wiring_read(text, format)
    private_class_method :read

    def initialize(handle = nil, **values) # :nodoc:
      super(handle || RfqontrolTwinLayer.wiring_new(TwinValues.make_wiring(**values)))
    end

    # Gives the wiring as the text of JSON.
    def to_json(*) = RfqontrolTwinLayer.wiring_to_json(handle)
  end
end
