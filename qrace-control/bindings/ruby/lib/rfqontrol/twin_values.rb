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
  # A transmon of a chip: frequencies in hertz, times in seconds. `phase_direction` is `:behind` or `:ahead`.
  Transmon = Data.define(:frequency, :anharmonicity, :rabi_frequency, :t1, :t2, :phase_direction,
                         :residual_population, :frequency_drift) do
    def initialize(frequency:, anharmonicity:, rabi_frequency:, t1:, t2:, phase_direction: :behind,
                   residual_population: 0, frequency_drift: 0)
      super
    end
  end

  # The readout resonator of a transmon.
  Resonator = Data.define(:frequency, :dispersive_shift, :bare_frequency, :critical_amplitude, :internal_quality,
                          :coupling_quality)

  # A flux-tunable coupler of two `transmons`.
  Coupler = Data.define(:transmons, :max_frequency, :anharmonicity, :couplings, :flux_per_amplitude, :asymmetry,
                        :direct_coupling, :t1, :t2, :flux_offset, :flux_per_current) do
    def initialize(transmons:, max_frequency:, anharmonicity:, couplings:, flux_per_amplitude:, asymmetry: 0,
                   direct_coupling: 0, t1: nil, t2: nil, flux_offset: 0, flux_per_current: 0)
      super
    end
  end

  # An RF output or input of a module of the cluster `component`, and the gain of its cable, in dB.
  Connector = Data.define(:component, :slot, :index, :gain) do
    def initialize(component:, slot:, index:, gain: 0) = super
  end

  # The line that the resonators of some transmons hang on, from the output `source` to the input `sink`.
  Feedline = Data.define(:transmons, :source, :sink, :noise, :delay) do
    def initialize(transmons:, source:, sink:, noise: 0, delay: 0) = super
  end

  # The flux line of a coupler, on the output `port`.
  FluxLine = Data.define(:port, :mixer_frequency) do
    def initialize(port:, mixer_frequency: nil) = super
  end

  # The DC bias of a coupler: the output `dac` of the module at `module` of an SPI rack.
  BiasLine = Data.define(:component, :module, :dac, :resistance) do
    def initialize(component:, module:, dac:, resistance: nil) = super
  end

  # What the drive line of the transmon `line` plays that also reaches `transmon`.
  Crosstalk = Data.define(:line, :transmon, :gain, :phase) do
    def initialize(line:, transmon:, gain:, phase: 0) = super
  end

  # A further cluster of a twin: the port it listens on, or a free one, and its modules by slot, as for `Twin.start`.
  OtherCluster = Data.define(:port, :modules) do
    def initialize(port: nil, modules: {}) = super
  end

  # Makes what the library takes for the values of a chip and of its wiring.
  module TwinValues # :nodoc:
    def self.make_chip(transmons:, resonators:, couplers: {}, static_zz: true, noise_seed: nil, flux_phase_bins: nil)
      RfqontrolTwinLayer::ChipValues.new(
        transmons: make_named(RfqontrolTwinLayer::Transmon, transmons),
        resonators: make_named(RfqontrolTwinLayer::Resonator, resonators),
        couplers: make_named(RfqontrolTwinLayer::Coupler, couplers),
        static_zz: static_zz, noise_seed: noise_seed, flux_phase_bins: flux_phase_bins
      )
    end

    def self.make_wiring(drives:, feedlines:, fluxes: {}, biases: {}, crosstalk: [], synq: [])
      RfqontrolTwinLayer::WiringValues.new(
        drives: drives.map do |transmon, connector|
          RfqontrolTwinLayer::Drive.new(transmon: transmon.to_s, connector: make_connector(connector))
        end,
        feedlines: feedlines.map { |feedline| make_feedline(feedline) },
        fluxes: fluxes.map do |coupler, line|
          RfqontrolTwinLayer::FluxLine.new(
            coupler: coupler.to_s, port: make_connector(line.port), mixer_frequency: line.mixer_frequency
          )
        end,
        biases: biases.map { |coupler, line| RfqontrolTwinLayer::BiasLine.new(coupler: coupler.to_s, **line.to_h) },
        crosstalk: crosstalk.map { |one| RfqontrolTwinLayer::Crosstalk.new(**one.to_h) },
        synq: synq
      )
    end

    def self.make_modules(modules)
      modules.map { |slot, type| RfqontrolTwinLayer::Module_.new(slot: slot, module_type: type) }
    end

    def self.make_cluster(name, cluster)
      RfqontrolTwinLayer::Cluster.new(name: name.to_s, port: cluster.port, modules: make_modules(cluster.modules))
    end

    # Each struct of a Hash by name, with the name in it.
    def self.make_named(struct, values)
      values.map { |name, value| struct.new(name: name.to_s, **value.to_h) }
    end

    def self.make_connector(connector) = RfqontrolTwinLayer::Connector.new(**connector.to_h)

    def self.make_feedline(feedline)
      RfqontrolTwinLayer::Feedline.new(
        **feedline.to_h, source: make_connector(feedline.source), sink: make_connector(feedline.sink)
      )
    end

    private_class_method :make_named, :make_connector, :make_feedline
  end
  private_constant :TwinValues
end
