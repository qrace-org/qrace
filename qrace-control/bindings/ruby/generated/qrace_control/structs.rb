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

require_relative 'enums'
require_relative 'runtime'

module QraceControlLayer
  # One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
  # into an `QraceControlAcquisitions`, and valid until that is freed; an empty array is null, with a length
  # of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
  Acquisition = Struct.new(
    # Zero-terminated.
    :name,
    :index,
    :scope_path0,
    :scope_path1,
    # The integrated input of each path, one value per bin.
    :integration_path0,
    :integration_path1,
    :threshold,
    :avg_cnt,
    keyword_init: true
  )

  # Makes Acquisition of the bytes C has for it.
  def self.read_acquisition(bytes)
    name_, index, scope_path0, scope_path1, integration_path0, integration_path0_length, integration_path1, integration_path1_length, threshold, threshold_length, avg_cnt, avg_cnt_length = bytes.unpack('JLx4a24a24JJJJJJJJ')
    Acquisition.new(
      name: read_text(name_),
      index: index,
      scope_path0: read_scope_path(scope_path0),
      scope_path1: read_scope_path(scope_path1),
      integration_path0: read_numbers(integration_path0, integration_path0_length, 8, 'd'),
      integration_path1: read_numbers(integration_path1, integration_path1_length, 8, 'd'),
      threshold: read_numbers(threshold, threshold_length, 8, 'd'),
      avg_cnt: read_numbers(avg_cnt, avg_cnt_length, 4, 'L'),
    )
  end

  # What one acquisition label measured. Its pointers are into an `QraceControlResults`, and valid until
  # that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
  # value nothing was acquired for is NaN.
  AcquisitionResult = Struct.new(
    # The acquisition label, zero-terminated.
    :label,
    :protocol,
    :bin_mode,
    # How many repetitions the values hold: 1 if they were averaged into one.
    :repetitions,
    :kind,
    # The values, or the I of points in the IQ plane.
    :values,
    # The Q of points in the IQ plane, as many as `values`.
    :imaginary,
    # Of a distribution: each count of triggers, and how many repetitions had it.
    :counts,
    :occurrences,
    # Of time traces: where each window's times end in `values`.
    :trace_ends,
    keyword_init: true
  )

  # What C has for AcquisitionResult, as bytes.
  def self.pack_acquisition_result(item, arena)
    item ||= AcquisitionResult.new
    raise TypeError, "expected AcquisitionResult, not #{item.class}" unless item.is_a?(AcquisitionResult)

    [
      arena.copy_text(item.label),
      get_number(ACQUISITION_PROTOCOL, (item.protocol || :ssb_integration_complex), 'protocol'),
      get_number(BIN_MODE, (item.bin_mode || :average), 'bin_mode'),
      check_range((item.repetitions || 0), 0, 0xFFFF_FFFF, 'repetitions'),
      get_number(VALUES_KIND, (item.kind || :iq), 'kind'),
      arena.copy_numbers((item.values || []), 'd') { |value| check_number(value, 'values') },
      arena.copy_numbers((item.imaginary || []), 'd') { |value| check_number(value, 'imaginary') },
      get_length('length', item.values, item.imaginary),
      arena.copy_numbers((item.counts || []), 'L') { |value| check_range(value, 0, 0xFFFF_FFFF, 'counts') },
      arena.copy_numbers((item.occurrences || []), 'L') { |value| check_range(value, 0, 0xFFFF_FFFF, 'occurrences') },
      get_length('distribution_length', item.counts, item.occurrences),
      arena.copy_numbers((item.trace_ends || []), 'J') { |value| check_range(value, 0, 0xFFFF_FFFF_FFFF_FFFF, 'trace_ends') },
      get_length('trace_count', item.trace_ends),
    ].pack('JllLlJJJJJJJJ')
  end

  # Makes AcquisitionResult of the bytes C has for it.
  def self.read_acquisition_result(bytes)
    label, protocol, bin_mode, repetitions, kind, values, imaginary, length, counts, occurrences, distribution_length, trace_ends, trace_count = bytes.unpack('JllLlJJJJJJJJ')
    AcquisitionResult.new(
      label: read_text(label),
      protocol: get_choice(ACQUISITION_PROTOCOL, protocol),
      bin_mode: get_choice(BIN_MODE, bin_mode),
      repetitions: repetitions,
      kind: get_choice(VALUES_KIND, kind),
      values: read_numbers(values, length, 8, 'd'),
      imaginary: read_numbers(imaginary, length, 8, 'd'),
      counts: read_numbers(counts, distribution_length, 4, 'L'),
      occurrences: read_numbers(occurrences, distribution_length, 4, 'L'),
      trace_ends: read_numbers(trace_ends, trace_count, 8, 'J'),
    )
  end

  # Room for what a program acquires, by name.
  AcquisitionSpec = Struct.new(
    # Zero-terminated.
    :name,
    :num_bins,
    # The number the program refers to it by, or null for the cluster to pick one.
    :index,
    keyword_init: true
  )

  # What C has for AcquisitionSpec, as bytes.
  def self.pack_acquisition_spec(item, arena)
    item ||= AcquisitionSpec.new
    raise TypeError, "expected AcquisitionSpec, not #{item.class}" unless item.is_a?(AcquisitionSpec)

    [
      arena.copy_text(item.name),
      check_range((item.num_bins || 0), 0, 0xFFFF_FFFF, 'num_bins'),
      arena.copy_numbers([item.index].compact, 'L') { |value| check_range(value, 0, 0xFFFF_FFFF, 'index') },
    ].pack('JLx4J')
  end

  # The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
  # those of path 1 (Q). A list of none may be null, with a length of 0.
  ChannelMap = Struct.new(
    :path0,
    :path1,
    keyword_init: true
  )

  # What C has for ChannelMap, as bytes.
  def self.pack_channel_map(item, arena)
    item ||= ChannelMap.new
    raise TypeError, "expected ChannelMap, not #{item.class}" unless item.is_a?(ChannelMap)

    [
      arena.copy_numbers((item.path0 || []), 'L') { |value| check_range(value, 0, 0xFFFF_FFFF, 'path0') },
      get_length('path0_length', item.path0),
      arena.copy_numbers((item.path1 || []), 'L') { |value| check_range(value, 0, 0xFFFF_FFFF, 'path1') },
      get_length('path1_length', item.path1),
    ].pack('JJJJ')
  end

  # Makes ChannelMap of the bytes C has for it.
  def self.read_channel_map(bytes)
    path0, path0_length, path1, path1_length = bytes.unpack('JJJJ')
    ChannelMap.new(
      path0: read_numbers(path0, path0_length, 4, 'L'),
      path1: read_numbers(path1, path1_length, 4, 'L'),
    )
  end

  # A complex number.
  Complex = Struct.new(
    :re,
    :im,
    keyword_init: true
  )

  # What C has for Complex, as bytes.
  def self.pack_complex(item, arena)
    item ||= Complex.new
    raise TypeError, "expected Complex, not #{item.class}" unless item.is_a?(Complex)

    [
      check_number((item.re || 0), 're'),
      check_number((item.im || 0), 'im'),
    ].pack('dd')
  end

  # A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
  # such as `amp180`. `kind`, an `QraceControlOverrideKind`, says which of the values it is.
  DeviceOverride = Struct.new(
    # Zero-terminated.
    :name,
    :kind,
    :number,
    # Zero-terminated, or null if `kind` is not `QRACE_CONTROL_OVERRIDE_TEXT`.
    :text,
    :flag,
    keyword_init: true
  )

  # What C has for DeviceOverride, as bytes.
  def self.pack_device_override(item, arena)
    item ||= DeviceOverride.new
    raise TypeError, "expected DeviceOverride, not #{item.class}" unless item.is_a?(DeviceOverride)

    [
      arena.copy_text(item.name),
      check_range((item.kind || 0), 0, 0xFFFF_FFFF, 'kind'),
      check_number((item.number || 0), 'number'),
      arena.copy_text(item.text),
      (item.flag ? 1 : 0),
    ].pack('JLx4dJCx7')
  end

  # A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
  Identity = Struct.new(
    :manufacturer,
    :model,
    # Null if the cluster did not report it.
    :serial,
    # Null if the cluster did not report it.
    :firmware_version,
    # The version of the SCPI command set the firmware speaks.
    :scpi_major,
    :scpi_minor,
    keyword_init: true
  )

  # Makes Identity of the bytes C has for it.
  def self.read_identity(bytes)
    manufacturer, model, serial, firmware_version, scpi_major, scpi_minor = bytes.unpack('JJJJLL')
    Identity.new(
      manufacturer: read_text(manufacturer),
      model: read_text(model),
      serial: read_text(serial),
      firmware_version: read_text(firmware_version),
      scpi_major: scpi_major,
      scpi_minor: scpi_minor,
    )
  end

  # A module in one of a cluster's slots.
  Module_ = Struct.new(
    :slot,
    # As the cluster names it, e.g. `cluster_qcm`; the cluster handle's, valid until it is closed.
    :model,
    :is_rf,
    keyword_init: true
  )

  # Makes Module_ of the bytes C has for it.
  def self.read_module(bytes)
    slot, model, is_rf = bytes.unpack('Lx4JCx7')
    Module_.new(
      slot: slot,
      model: read_text(model),
      is_rf: (is_rf != 0),
    )
  end

  # What one `output` is in each repetition. Its pointers are into an `QraceControlOutputs`, and valid
  # until that is freed.
  Output = Struct.new(
    # The name of the variable, zero-terminated.
    :name,
    :output_type,
    # The width in bits an int or a uint is declared with; 0 if none.
    :width,
    # None for one value; the size of a register of bits, or the dimensions of an array.
    :shape,
    # The values repetition by repetition, elements in the order of their indexes, the last
    # changing first. One of these is set, by the type: `bools` for bool and bit, `integers`
    # for int and uint, `floats` for float and angle. The others are null.
    :bools,
    :integers,
    :floats,
    keyword_init: true
  )

  # Makes Output of the bytes C has for it.
  def self.read_output(bytes)
    name_, output_type, width, shape, dimension_count, length, bools, integers, floats = bytes.unpack('JlLJJJJJJ')
    Output.new(
      name: read_text(name_),
      output_type: get_choice(OUTPUT_TYPE, output_type),
      width: width,
      shape: read_numbers(shape, dimension_count, 8, 'J'),
      bools: read_numbers(bools, length, 1, 'C').map { |value| (value != 0) },
      integers: read_numbers(integers, length, 8, 'q'),
      floats: read_numbers(floats, length, 8, 'd'),
    )
  end

  # Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
  # labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
  # before it ends, or at the start of the schedule for the first.
  Placement = Struct.new(
    # The name others refer to it by, or null.
    :label,
    :rel_time,
    # The label of the operation it is placed against, or null for the one before it.
    :ref_op,
    # An `QraceControlReferencePoint`, or 0 for the end.
    :ref_pt,
    # An `QraceControlReferencePoint`, or 0 for the start.
    :ref_pt_new,
    keyword_init: true
  )

  # What C has for Placement, as bytes.
  def self.pack_placement(item, arena)
    item ||= Placement.new
    raise TypeError, "expected Placement, not #{item.class}" unless item.is_a?(Placement)

    [
      arena.copy_text(item.label),
      check_number((item.rel_time || 0), 'rel_time'),
      arena.copy_text(item.ref_op),
      check_range((item.ref_pt || 0), 0, 0xFFFF_FFFF, 'ref_pt'),
      check_range((item.ref_pt_new || 0), 0, 0xFFFF_FFFF, 'ref_pt_new'),
    ].pack('JdJLL')
  end

  # The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
  ScopePath = Struct.new(
    :data,
    :is_out_of_range,
    :avg_cnt,
    keyword_init: true
  )

  # Makes ScopePath of the bytes C has for it.
  def self.read_scope_path(bytes)
    data, length, is_out_of_range, avg_cnt = bytes.unpack('JJCx3L')
    ScopePath.new(
      data: read_numbers(data, length, 8, 'd'),
      is_out_of_range: (is_out_of_range != 0),
      avg_cnt: avg_cnt,
    )
  end

  # A sequencer's status. Its pointers are into an `QraceControlSequencerReport`, and valid until that is
  # freed; a list of no flags is null, with a count of 0.
  SequencerStatus = Struct.new(
    :status,
    :state,
    # Zero on firmware that reports none.
    :exit_code,
    :info_flags,
    :warn_flags,
    :err_flags,
    # Zero-terminated, and empty if there is nothing in it.
    :log,
    keyword_init: true
  )

  # Makes SequencerStatus of the bytes C has for it.
  def self.read_sequencer_status(bytes)
    status, state, exit_code, info_flags, info_flag_count, warn_flags, warn_flag_count, err_flags, err_flag_count, log = bytes.unpack('lllx4JJJJJJJ')
    SequencerStatus.new(
      status: get_choice(SEQUENCER_STATUSES, status),
      state: get_choice(SEQUENCER_STATES, state),
      exit_code: exit_code,
      info_flags: read_numbers(info_flags, info_flag_count, 8, 'J').map { |value| read_text(value) },
      warn_flags: read_numbers(warn_flags, warn_flag_count, 8, 'J').map { |value| read_text(value) },
      err_flags: read_numbers(err_flags, err_flag_count, 8, 'J').map { |value| read_text(value) },
      log: read_text(log),
    )
  end

  # A module that was added to an SPI rack, at its address.
  SpiModule = Struct.new(
    :address,
    :module_type,
    keyword_init: true
  )

  # Makes SpiModule of the bytes C has for it.
  def self.read_spi_module(bytes)
    address, module_type = bytes.unpack('Cx3l')
    SpiModule.new(
      address: address,
      module_type: get_choice(SPI_MODULE_TYPE, module_type),
    )
  end

  # The modules that were added to an SPI rack: the first `count` of `modules`, in the order of
  # their addresses.
  SpiModules = Struct.new(
    :modules,
    keyword_init: true
  )

  # Makes SpiModules of the bytes C has for it.
  def self.read_spi_modules(bytes)
    count, modules = bytes.unpack('Ja120')
    SpiModules.new(
      modules: modules.unpack('a8' * 15).first(count).map { |value| read_spi_module(value) },
    )
  end

  # One more place an operation may go: as `QraceControlPlacement`, from the operation labelled
  # `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
  # the latest of its places.
  TimingConstraint = Struct.new(
    :rel_time,
    :ref_schedulable,
    :ref_pt,
    :ref_pt_new,
    keyword_init: true
  )

  # What C has for TimingConstraint, as bytes.
  def self.pack_timing_constraint(item, arena)
    item ||= TimingConstraint.new
    raise TypeError, "expected TimingConstraint, not #{item.class}" unless item.is_a?(TimingConstraint)

    [
      check_number((item.rel_time || 0), 'rel_time'),
      arena.copy_text(item.ref_schedulable),
      check_range((item.ref_pt || 0), 0, 0xFFFF_FFFF, 'ref_pt'),
      check_range((item.ref_pt_new || 0), 0, 0xFFFF_FFFF, 'ref_pt_new'),
    ].pack('dJLL')
  end

  # A waveform or a weight of a sequence, by name.
  Waveform = Struct.new(
    # Zero-terminated.
    :name,
    # The samples, each between -1 and 1; null if `length` is 0.
    :data,
    # The number the program refers to it by, or null for the cluster to pick one.
    :index,
    keyword_init: true
  )

  # What C has for Waveform, as bytes.
  def self.pack_waveform(item, arena)
    item ||= Waveform.new
    raise TypeError, "expected Waveform, not #{item.class}" unless item.is_a?(Waveform)

    [
      arena.copy_text(item.name),
      arena.copy_numbers((item.data || []), 'd') { |value| check_number(value, 'data') },
      get_length('length', item.data),
      arena.copy_numbers([item.index].compact, 'L') { |value| check_range(value, 0, 0xFFFF_FFFF, 'index') },
    ].pack('JJJJ')
  end
end
