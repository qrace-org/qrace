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
#
# Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

require_relative 'enums'
require_relative 'runtime'

module RfqontrolTwinLayer
  # Where a twin's instruments listen, which a program connects to as to real instruments.
  Addresses = Struct.new(
    # The cluster's, as `HOST:PORT`.
    :cluster,
    # `rack_count` racks, in the order of their names.
    :racks,
    # `other_cluster_count` further clusters, in the order of their names.
    :other_clusters,
    keyword_init: true
  )

  # Makes Addresses of the bytes C has for it.
  def self.read_addresses(bytes)
    cluster, racks, rack_count, other_clusters, other_cluster_count = bytes.unpack('JJJJJ')
    Addresses.new(
      cluster: read_text(cluster),
      racks: read_structs(racks, rack_count, 16).map { |value| read_rack(value) },
      other_clusters: read_structs(other_clusters, other_cluster_count, 16).map { |value| read_cluster_address(value) },
    )
  end

  # A coupler's DC bias: an output of a module of an SPI rack.
  BiasLine = Struct.new(
    :coupler,
    # The name of the rack.
    :component,
    # The module's address in the rack, from 1 to 15.
    :module,
    # The output's index on the module.
    :dac,
    # The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
    :resistance,
    keyword_init: true
  )

  # What C has for BiasLine, as bytes.
  def self.pack_bias_line(item, arena)
    item ||= BiasLine.new
    raise TypeError, "expected BiasLine, not #{item.class}" unless item.is_a?(BiasLine)

    [
      arena.copy_text(item.coupler),
      arena.copy_text(item.component),
      check_range((item.module || 0), 0, 0xFF, 'module'),
      check_range((item.dac || 0), 0, 0xFF, 'dac'),
      arena.copy_numbers([item.resistance].compact, 'd') { |value| check_number(value, 'resistance') },
    ].pack('JJCCx6J')
  end

  # Makes BiasLine of the bytes C has for it.
  def self.read_bias_line(bytes)
    coupler, component, module_, dac, resistance = bytes.unpack('JJCCx6J')
    BiasLine.new(
      coupler: read_text(coupler),
      component: read_text(component),
      module: module_,
      dac: dac,
      resistance: read_numbers(resistance, 1, 8, 'd').first,
    )
  end

  # A chip: each array holds its count of values, and is null if that is 0. A number that may be
  # left out is null if it is.
  ChipValues = Struct.new(
    :transmons,
    :resonators,
    :couplers,
    # Whether two driven transmons pick up the static ZZ of the parked coupler between them;
    # true if null.
    :static_zz,
    # What seeds the noise; fresh for each twin if null.
    :noise_seed,
    # How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
    :flux_phase_bins,
    keyword_init: true
  )

  # What C has for ChipValues, as bytes.
  def self.pack_chip_values(item, arena)
    item ||= ChipValues.new
    raise TypeError, "expected ChipValues, not #{item.class}" unless item.is_a?(ChipValues)

    [
      arena.copy_structs((item.transmons || [])) { |value| pack_transmon(value, arena) },
      get_length('transmon_count', item.transmons),
      arena.copy_structs((item.resonators || [])) { |value| pack_resonator(value, arena) },
      get_length('resonator_count', item.resonators),
      arena.copy_structs((item.couplers || [])) { |value| pack_coupler(value, arena) },
      get_length('coupler_count', item.couplers),
      arena.copy_numbers([item.static_zz].compact, 'C') { |value| (value ? 1 : 0) },
      arena.copy_numbers([item.noise_seed].compact, 'Q') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'noise_seed') },
      arena.copy_numbers([item.flux_phase_bins].compact, 'L') { |value| check_range(value, 0, 0xFFFF_FFFF, 'flux_phase_bins') },
    ].pack('JJJJJJJJJ')
  end

  # Makes ChipValues of the bytes C has for it.
  def self.read_chip_values(bytes)
    transmons, transmon_count, resonators, resonator_count, couplers, coupler_count, static_zz, noise_seed, flux_phase_bins = bytes.unpack('JJJJJJJJJ')
    ChipValues.new(
      transmons: read_structs(transmons, transmon_count, 72).map { |value| read_transmon(value) },
      resonators: read_structs(resonators, resonator_count, 56).map { |value| read_resonator(value) },
      couplers: read_structs(couplers, coupler_count, 112).map { |value| read_coupler(value) },
      static_zz: read_numbers(static_zz, 1, 1, 'C').map { |value| (value != 0) }.first,
      noise_seed: read_numbers(noise_seed, 1, 8, 'Q').first,
      flux_phase_bins: read_numbers(flux_phase_bins, 1, 4, 'L').first,
    )
  end

  # A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
  Cluster = Struct.new(
    # The name the wiring gives it.
    :name,
    # Its local port; 0 picks a free one.
    :port,
    # `module_count` modules, as those of `RfqTwinOptions`.
    :modules,
    keyword_init: true
  )

  # What C has for Cluster, as bytes.
  def self.pack_cluster(item, arena)
    item ||= Cluster.new
    raise TypeError, "expected Cluster, not #{item.class}" unless item.is_a?(Cluster)

    [
      arena.copy_text(item.name),
      check_range((item.port || 0), 0, 0xFFFF, 'port'),
      arena.copy_structs((item.modules || [])) { |value| pack_module(value, arena) },
      get_length('module_count', item.modules),
    ].pack('JSx6JJ')
  end

  # Where a further cluster of a twin of several listens.
  ClusterAddress = Struct.new(
    :name,
    # `HOST:PORT`.
    :address,
    keyword_init: true
  )

  # Makes ClusterAddress of the bytes C has for it.
  def self.read_cluster_address(bytes)
    name_, address = bytes.unpack('JJ')
    ClusterAddress.new(
      name: read_text(name_),
      address: read_text(address),
    )
  end

  # An RF output or input of a module of a cluster, and the gain of the cable on it.
  Connector = Struct.new(
    # The name of the cluster.
    :component,
    # The module's slot, from 1.
    :slot,
    :index,
    # In dB, attenuators and amplifiers together.
    :gain,
    keyword_init: true
  )

  # What C has for Connector, as bytes.
  def self.pack_connector(item, arena)
    item ||= Connector.new
    raise TypeError, "expected Connector, not #{item.class}" unless item.is_a?(Connector)

    [
      arena.copy_text(item.component),
      check_range((item.slot || 0), 0, 0xFFFF_FFFF, 'slot'),
      check_range((item.index || 0), 0, 0xFFFF_FFFF, 'index'),
      check_number((item.gain || 0), 'gain'),
    ].pack('JLLd')
  end

  # Makes Connector of the bytes C has for it.
  def self.read_connector(bytes)
    component, slot, index, gain = bytes.unpack('JLLd')
    Connector.new(
      component: read_text(component),
      slot: slot,
      index: index,
      gain: gain,
    )
  end

  # A flux-tunable coupler, by its name. A number that may be left out is null if it is.
  Coupler = Struct.new(
    :name,
    # The names of the transmons it couples.
    :transmons,
    # Of its transition from |0> to |1> at zero flux, in Hz.
    :max_frequency,
    # The part of its Josephson energy left at half a flux quantum, from 0 to 1.
    :asymmetry,
    # In Hz; below 0.
    :anharmonicity,
    # Its exchange coupling to each of its transmons, in their order, in Hz.
    :couplings,
    # The exchange coupling between its transmons themselves, in Hz.
    :direct_coupling,
    # Its relaxation time, in seconds; null if it does not decay.
    :t1,
    # Its dephasing time, in seconds; given with `t1`.
    :t2,
    # Its flux, in flux quanta, without a current or a pulse.
    :flux_offset,
    # The flux, in flux quanta, of an ampere of DC current.
    :flux_per_current,
    # The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
    :flux_per_amplitude,
    keyword_init: true
  )

  # What C has for Coupler, as bytes.
  def self.pack_coupler(item, arena)
    item ||= Coupler.new
    raise TypeError, "expected Coupler, not #{item.class}" unless item.is_a?(Coupler)

    [
      arena.copy_text(item.name),
      pack_in_place(item.transmons, 2, 'J', 'transmons', is_whole: true) { |value| arena.copy_text(value) },
      check_number((item.max_frequency || 0), 'max_frequency'),
      check_number((item.asymmetry || 0), 'asymmetry'),
      check_number((item.anharmonicity || 0), 'anharmonicity'),
      pack_in_place(item.couplings, 2, 'd', 'couplings', is_whole: true) { |value| check_number(value, 'couplings') },
      check_number((item.direct_coupling || 0), 'direct_coupling'),
      arena.copy_numbers([item.t1].compact, 'd') { |value| check_number(value, 't1') },
      arena.copy_numbers([item.t2].compact, 'd') { |value| check_number(value, 't2') },
      check_number((item.flux_offset || 0), 'flux_offset'),
      check_number((item.flux_per_current || 0), 'flux_per_current'),
      check_number((item.flux_per_amplitude || 0), 'flux_per_amplitude'),
    ].pack('Ja16ddda16dJJddd')
  end

  # Makes Coupler of the bytes C has for it.
  def self.read_coupler(bytes)
    name_, transmons, max_frequency, asymmetry, anharmonicity, couplings, direct_coupling, t1, t2, flux_offset, flux_per_current, flux_per_amplitude = bytes.unpack('Ja16ddda16dJJddd')
    Coupler.new(
      name: read_text(name_),
      transmons: transmons.unpack('J' * 2).map { |value| read_text(value) },
      max_frequency: max_frequency,
      asymmetry: asymmetry,
      anharmonicity: anharmonicity,
      couplings: couplings.unpack('d' * 2).map { |value| value },
      direct_coupling: direct_coupling,
      t1: read_numbers(t1, 1, 8, 'd').first,
      t2: read_numbers(t2, 1, 8, 'd').first,
      flux_offset: flux_offset,
      flux_per_current: flux_per_current,
      flux_per_amplitude: flux_per_amplitude,
    )
  end

  # What a transmon's drive line plays that also reaches another transmon.
  Crosstalk = Struct.new(
    # The transmon whose drive line it is.
    :line,
    # The transmon it also reaches.
    :transmon,
    # Its amplitude at that transmon, against the line's at its own.
    :gain,
    # How far its carrier is ahead there of the line's at its own, in degrees.
    :phase,
    keyword_init: true
  )

  # What C has for Crosstalk, as bytes.
  def self.pack_crosstalk(item, arena)
    item ||= Crosstalk.new
    raise TypeError, "expected Crosstalk, not #{item.class}" unless item.is_a?(Crosstalk)

    [
      arena.copy_text(item.line),
      arena.copy_text(item.transmon),
      check_number((item.gain || 0), 'gain'),
      check_number((item.phase || 0), 'phase'),
    ].pack('JJdd')
  end

  # Makes Crosstalk of the bytes C has for it.
  def self.read_crosstalk(bytes)
    line, transmon, gain, phase = bytes.unpack('JJdd')
    Crosstalk.new(
      line: read_text(line),
      transmon: read_text(transmon),
      gain: gain,
      phase: phase,
    )
  end

  # The drive line of a transmon.
  Drive = Struct.new(
    :transmon,
    :connector,
    keyword_init: true
  )

  # What C has for Drive, as bytes.
  def self.pack_drive(item, arena)
    item ||= Drive.new
    raise TypeError, "expected Drive, not #{item.class}" unless item.is_a?(Drive)

    [
      arena.copy_text(item.transmon),
      pack_connector(item.connector, arena),
    ].pack('Ja24')
  end

  # Makes Drive of the bytes C has for it.
  def self.read_drive(bytes)
    transmon, connector = bytes.unpack('Ja24')
    Drive.new(
      transmon: read_text(transmon),
      connector: read_connector(connector),
    )
  end

  # A readout feedline: the resonators hanging on it, and where it meets the cluster.
  Feedline = Struct.new(
    # The names of the `transmon_count` transmons whose resonators hang on it.
    :transmons,
    # The output that drives it.
    :source,
    # The input it reaches.
    :sink,
    # The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale
    # units.
    :noise,
    # The time of flight from its output to its input, in ns.
    :delay,
    keyword_init: true
  )

  # What C has for Feedline, as bytes.
  def self.pack_feedline(item, arena)
    item ||= Feedline.new
    raise TypeError, "expected Feedline, not #{item.class}" unless item.is_a?(Feedline)

    [
      arena.copy_numbers((item.transmons || []), 'J') { |value| arena.copy_text(value) },
      get_length('transmon_count', item.transmons),
      pack_connector(item.source, arena),
      pack_connector(item.sink, arena),
      check_number((item.noise || 0), 'noise'),
      check_range((item.delay || 0), -0x8000_0000_0000_0000, 0x7FFF_FFFF_FFFF_FFFF, 'delay'),
    ].pack('JJa24a24dq')
  end

  # Makes Feedline of the bytes C has for it.
  def self.read_feedline(bytes)
    transmons, transmon_count, source, sink, noise, delay = bytes.unpack('JJa24a24dq')
    Feedline.new(
      transmons: read_numbers(transmons, transmon_count, 8, 'J').map { |value| read_text(value) },
      source: read_connector(source),
      sink: read_connector(sink),
      noise: noise,
      delay: delay,
    )
  end

  # A coupler's flux line.
  FluxLine = Struct.new(
    :coupler,
    :port,
    # The frequency of the local oscillator that mixes an RF output down, in Hz; null for a
    # baseband output.
    :mixer_frequency,
    keyword_init: true
  )

  # What C has for FluxLine, as bytes.
  def self.pack_flux_line(item, arena)
    item ||= FluxLine.new
    raise TypeError, "expected FluxLine, not #{item.class}" unless item.is_a?(FluxLine)

    [
      arena.copy_text(item.coupler),
      pack_connector(item.port, arena),
      arena.copy_numbers([item.mixer_frequency].compact, 'd') { |value| check_number(value, 'mixer_frequency') },
    ].pack('Ja24J')
  end

  # Makes FluxLine of the bytes C has for it.
  def self.read_flux_line(bytes)
    coupler, port, mixer_frequency = bytes.unpack('Ja24J')
    FluxLine.new(
      coupler: read_text(coupler),
      port: read_connector(port),
      mixer_frequency: read_numbers(mixer_frequency, 1, 8, 'd').first,
    )
  end

  # A module of a twin's cluster, in a slot.
  Module_ = Struct.new(
    :slot,
    :module_type,
    keyword_init: true
  )

  # What C has for Module_, as bytes.
  def self.pack_module(item, arena)
    item ||= Module_.new
    raise TypeError, "expected Module_, not #{item.class}" unless item.is_a?(Module_)

    [
      check_range((item.slot || 0), 0, 0xFFFF_FFFF, 'slot'),
      get_number(MODULE_TYPE, (item.module_type || :qcm), 'module_type'),
    ].pack('Ll')
  end

  # How a twin is started. Zeros and nulls are the defaults.
  Options = Struct.new(
    # The name the wiring gives the cluster; `cluster` if null.
    :cluster,
    # The cluster's local port; 0 picks a free one.
    :port,
    # What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
    :seed,
    # `module_count` modules, each in a slot the wiring would give another module. Each other
    # slot the wiring names gets the module it needs.
    :modules,
    # The answer to `*IDN?`; that of a cluster if null.
    :idn,
    # `other_cluster_count` further clusters, besides `cluster`; none if 0.
    :other_clusters,
    keyword_init: true
  )

  # What C has for Options, as bytes.
  def self.pack_options(item, arena)
    item ||= Options.new
    raise TypeError, "expected Options, not #{item.class}" unless item.is_a?(Options)

    [
      arena.copy_text(item.cluster),
      check_range((item.port || 0), 0, 0xFFFF, 'port'),
      arena.copy_numbers([item.seed].compact, 'Q') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'seed') },
      arena.copy_structs((item.modules || [])) { |value| pack_module(value, arena) },
      get_length('module_count', item.modules),
      arena.copy_text(item.idn),
      arena.copy_structs((item.other_clusters || [])) { |value| pack_cluster(value, arena) },
      get_length('other_cluster_count', item.other_clusters),
    ].pack('JSx6JJJJJJ')
  end

  # Where an SPI rack of a twin listens.
  Rack = Struct.new(
    :name,
    # `socket://HOST:PORT`.
    :address,
    keyword_init: true
  )

  # Makes Rack of the bytes C has for it.
  def self.read_rack(bytes)
    name_, address = bytes.unpack('JJ')
    Rack.new(
      name: read_text(name_),
      address: read_text(address),
    )
  end

  # A transmon's readout resonator, by the name of its transmon.
  Resonator = Struct.new(
    :name,
    # Of its dip with its transmon in |0>, at a weak readout, in Hz.
    :frequency,
    # The shift of its dip, in Hz, with its transmon in |1>; not 0.
    :dispersive_shift,
    # Of its dip at a readout too strong for the transmon to shift it, in Hz.
    :bare_frequency,
    # The amplitude at the chip at which its dip is half way to its bare frequency.
    :critical_amplitude,
    :internal_quality,
    :coupling_quality,
    keyword_init: true
  )

  # What C has for Resonator, as bytes.
  def self.pack_resonator(item, arena)
    item ||= Resonator.new
    raise TypeError, "expected Resonator, not #{item.class}" unless item.is_a?(Resonator)

    [
      arena.copy_text(item.name),
      check_number((item.frequency || 0), 'frequency'),
      check_number((item.dispersive_shift || 0), 'dispersive_shift'),
      check_number((item.bare_frequency || 0), 'bare_frequency'),
      check_number((item.critical_amplitude || 0), 'critical_amplitude'),
      check_number((item.internal_quality || 0), 'internal_quality'),
      check_number((item.coupling_quality || 0), 'coupling_quality'),
    ].pack('Jdddddd')
  end

  # Makes Resonator of the bytes C has for it.
  def self.read_resonator(bytes)
    name_, frequency, dispersive_shift, bare_frequency, critical_amplitude, internal_quality, coupling_quality = bytes.unpack('Jdddddd')
    Resonator.new(
      name: read_text(name_),
      frequency: frequency,
      dispersive_shift: dispersive_shift,
      bare_frequency: bare_frequency,
      critical_amplitude: critical_amplitude,
      internal_quality: internal_quality,
      coupling_quality: coupling_quality,
    )
  end

  # A fixed-frequency transmon of a chip, by its name.
  Transmon = Struct.new(
    :name,
    # Of the transition from |0> to |1>, in Hz.
    :frequency,
    # The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
    :anharmonicity,
    # The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
    :rabi_frequency,
    # The relaxation time, in seconds.
    :t1,
    # The dephasing time, in seconds: at most twice `t1`.
    :t2,
    :phase_direction,
    # The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5.
    :residual_population,
    # How far its frequency wanders, in Hz over the square root of a second the chip plays.
    :frequency_drift,
    keyword_init: true
  )

  # What C has for Transmon, as bytes.
  def self.pack_transmon(item, arena)
    item ||= Transmon.new
    raise TypeError, "expected Transmon, not #{item.class}" unless item.is_a?(Transmon)

    [
      arena.copy_text(item.name),
      check_number((item.frequency || 0), 'frequency'),
      check_number((item.anharmonicity || 0), 'anharmonicity'),
      check_number((item.rabi_frequency || 0), 'rabi_frequency'),
      check_number((item.t1 || 0), 't1'),
      check_number((item.t2 || 0), 't2'),
      get_number(PHASE_DIRECTION, (item.phase_direction || :behind), 'phase_direction'),
      check_number((item.residual_population || 0), 'residual_population'),
      check_number((item.frequency_drift || 0), 'frequency_drift'),
    ].pack('Jdddddlx4dd')
  end

  # Makes Transmon of the bytes C has for it.
  def self.read_transmon(bytes)
    name_, frequency, anharmonicity, rabi_frequency, t1, t2, phase_direction, residual_population, frequency_drift = bytes.unpack('Jdddddlx4dd')
    Transmon.new(
      name: read_text(name_),
      frequency: frequency,
      anharmonicity: anharmonicity,
      rabi_frequency: rabi_frequency,
      t1: t1,
      t2: t2,
      phase_direction: get_choice(PHASE_DIRECTION, phase_direction),
      residual_population: residual_population,
      frequency_drift: frequency_drift,
    )
  end

  # A wiring: each array holds its count of values, and is null if that is 0.
  WiringValues = Struct.new(
    :drives,
    :feedlines,
    :fluxes,
    :biases,
    :crosstalk,
    # The names of the clusters that SYNQ joins, which share their reference.
    :synq,
    keyword_init: true
  )

  # What C has for WiringValues, as bytes.
  def self.pack_wiring_values(item, arena)
    item ||= WiringValues.new
    raise TypeError, "expected WiringValues, not #{item.class}" unless item.is_a?(WiringValues)

    [
      arena.copy_structs((item.drives || [])) { |value| pack_drive(value, arena) },
      get_length('drive_count', item.drives),
      arena.copy_structs((item.feedlines || [])) { |value| pack_feedline(value, arena) },
      get_length('feedline_count', item.feedlines),
      arena.copy_structs((item.fluxes || [])) { |value| pack_flux_line(value, arena) },
      get_length('flux_count', item.fluxes),
      arena.copy_structs((item.biases || [])) { |value| pack_bias_line(value, arena) },
      get_length('bias_count', item.biases),
      arena.copy_structs((item.crosstalk || [])) { |value| pack_crosstalk(value, arena) },
      get_length('crosstalk_count', item.crosstalk),
      arena.copy_numbers((item.synq || []), 'J') { |value| arena.copy_text(value) },
      get_length('synq_count', item.synq),
    ].pack('JJJJJJJJJJJJ')
  end

  # Makes WiringValues of the bytes C has for it.
  def self.read_wiring_values(bytes)
    drives, drive_count, feedlines, feedline_count, fluxes, flux_count, biases, bias_count, crosstalk, crosstalk_count, synq, synq_count = bytes.unpack('JJJJJJJJJJJJ')
    WiringValues.new(
      drives: read_structs(drives, drive_count, 32).map { |value| read_drive(value) },
      feedlines: read_structs(feedlines, feedline_count, 80).map { |value| read_feedline(value) },
      fluxes: read_structs(fluxes, flux_count, 40).map { |value| read_flux_line(value) },
      biases: read_structs(biases, bias_count, 32).map { |value| read_bias_line(value) },
      crosstalk: read_structs(crosstalk, crosstalk_count, 32).map { |value| read_crosstalk(value) },
      synq: read_numbers(synq, synq_count, 8, 'J').map { |value| read_text(value) },
    )
  end
end
