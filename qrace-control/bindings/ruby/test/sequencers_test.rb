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


require 'tempfile'
require 'utils/two_qubits'

# Sequencers run one by one, mirroring tests/test_qblox_cluster.py of the Python package.
class SequencersTest < Minitest::Test
  QCM_SLOT = 2
  QRM_SLOT = 4
  BIN_COUNT = 10
  PROGRAM = <<~Q1ASM
          move    0, R0     # bin
          move    10, R1    # bins left
          move    0, R2     # weight
    shot: play    0, 0, 4
          acquire_weighed 0, R0, R2, R2, 100
          add     R0, 1, R0
          wait    1000
          loop    R1, @shot
          stop
  Q1ASM
  ACQUIRING = Qrace::Control::Sequence.new(
    program: PROGRAM,
    waveforms: { 'block' => Qrace::Control::Waveform.new(data: [0.5] * 4, index: 0) },
    weights: { 'flat' => Qrace::Control::Waveform.new(data: [1.0] * 4, index: 0) },
    acquisitions: {
      'averaged' => Qrace::Control::AcquisitionSpec.new(num_bins: BIN_COUNT, index: 0),
      'single' => Qrace::Control::AcquisitionSpec.new(num_bins: 1, index: 1),
    }
  )

  def test_a_sequence_runs_and_its_acquisitions_come_back
    connect do |cluster|
      cluster.upload_sequence(QRM_SLOT, 0, ACQUIRING)
      cluster.arm_sequencer(QRM_SLOT, 0)
      armed = cluster.get_sequencer_status(QRM_SLOT, 0)
      cluster.start_sequencer(QRM_SLOT, 0)
      stopped = cluster.wait_for_sequencer(QRM_SLOT, 0)
      acquisitions = cluster.get_acquisitions(QRM_SLOT, 0)
      cluster.stop_sequencer(QRM_SLOT, 0)
      cluster.check_error_queue

      assert_equal [:armed, :okay], [armed.state, armed.status]
      assert_equal [:stopped, :okay, []], [stopped.state, stopped.status, stopped.err_flags]
      assert_equal %w[averaged single], acquisitions.keys.sort
      bins = acquisitions['averaged'].acquisition.bins
      assert_equal [BIN_COUNT, BIN_COUNT, [1] * BIN_COUNT],
                   [bins.integration.path0.length, bins.threshold.length, bins.avg_cnt]
      assert_predicate acquisitions['single'].acquisition.bins.integration.path0.first, :nan?
      assert_equal 1, acquisitions['single'].index
    end
  end

  def test_every_sequencer_is_started_and_stopped_and_a_scope_kept
    connect do |cluster|
      cluster.upload_sequence(QRM_SLOT, 0, ACQUIRING)
      cluster.arm_sequencer(QRM_SLOT, 0)
      cluster.start_all_sequencers
      cluster.wait_for_sequencer(QRM_SLOT, 0)
      cluster.store_scope_acquisition(QRM_SLOT, 0, 'single')
      stored = cluster.get_acquisitions(QRM_SLOT, 0)
      cluster.delete_acquisition_data(QRM_SLOT, 0)
      deleted = cluster.get_acquisitions(QRM_SLOT, 0)
      cluster.arm_sequencer(QRM_SLOT, 0)
      cluster.stop_all_sequencers

      assert_equal 16_384, stored['single'].acquisition.scope.path0.data.length
      assert_equal [0] * BIN_COUNT, deleted['averaged'].acquisition.bins.avg_cnt
      assert_equal :stopped, cluster.get_sequencer_status(QRM_SLOT, 0).state
    end
  end

  def test_a_sequence_needs_only_a_program_which_has_to_assemble
    connect do |cluster|
      cluster.upload_sequence(QCM_SLOT, 0, Qrace::Control::Sequence.new(program: "wait 100\nstop"))

      error = assert_raises(Qrace::Control::Error) do
        cluster.upload_sequence(QCM_SLOT, 0, Qrace::Control::Sequence.new(program: "fly R0\nstop"))
      end
      assert_equal :instrument, error.kind
    end
  end

  def test_a_sequence_file_is_read
    Tempfile.create(['sequence', '.json']) do |file|
      file.write('{"program": "stop", "waveforms": {"a": {"data": [0.5, -0.5], "index": 0}},' \
                 ' "weights": {}, "acquisitions": {"m": {"num_bins": 2, "index": 0}}}')
      file.close

      expected = Qrace::Control::Sequence.new(
        program: 'stop',
        waveforms: { 'a' => Qrace::Control::Waveform.new(data: [0.5, -0.5], index: 0) },
        acquisitions: { 'm' => Qrace::Control::AcquisitionSpec.new(num_bins: 2, index: 0) }
      )
      assert_equal expected, Qrace::Control::Sequence.from_file(file.path)
    end
  end

  # The numbers are those of the Python wrapper: a waveform, a weight or a path in the place of another changes them.
  def test_each_path_plays_its_waveform_and_is_weighed_by_its_weight
    sequence = Qrace::Control::Sequence.new(
      program: "set_mrk 15\nplay 0, 1, 4\nacquire_weighed 0, 0, 0, 1, 1000\nstop",
      waveforms: { 'i' => make_constant(0.5, 1200, 0), 'q' => make_constant(0.25, 1200, 1) },
      weights: { 'first' => make_constant(1.0, 600, 0), 'second' => make_constant(0.5, 600, 1) },
      acquisitions: { 'm' => Qrace::Control::AcquisitionSpec.new(num_bins: 1, index: 0) }
    )

    TwoQubits.connect(seed: 7) do |cluster|
      cluster.upload_sequence(QRM_SLOT, 0, sequence)
      cluster.arm_sequencer(QRM_SLOT, 0)
      cluster.start_sequencer(QRM_SLOT, 0)
      cluster.wait_for_sequencer(QRM_SLOT, 0)
      bins = cluster.get_acquisitions(QRM_SLOT, 0)['m'].acquisition.bins

      assert_in_delta 25.323410034179688, bins.integration.path0.first, 1e-4
      assert_in_delta 6.4148454666137695, bins.integration.path1.first, 1e-4
    end
  end

  def test_a_misspelled_key_of_a_sequence_file_is_refused
    text = '{"program": "stop", "weigths": {}}'
    error = assert_raises(Qrace::Control::Error) { Qrace::Control::Sequence.from_json(text) }

    assert_equal :invalid_input, error.kind
    assert_includes error.message, 'weigths'
  end

  def test_a_sequencer_configuration_is_updated_in_part
    connect do |cluster|
      before = cluster.get_sequencer_config(QCM_SLOT, 0)

      cluster.update_sequencer_config(QCM_SLOT, 0, { '/seq_proc/sync_en' => true, '/awg/0/nco/freq_hz' => 50e6 })

      after = cluster.get_sequencer_config(QCM_SLOT, 0)
      assert_equal [true, 50e6], [after['seq_proc']['sync_en'], after['awg'][0]['nco']['freq_hz']]
      assert_equal before['awg'][0]['gain_path'], after['awg'][0]['gain_path']
      assert_raises(Qrace::Control::Error) { cluster.update_sequencer_config(QCM_SLOT, 0, { '/awg/0/nco/x' => 1 }) }
      assert_raises(TypeError) { cluster.update_sequencer_config(QCM_SLOT, 0, [1, 2]) }
    end
  end

  def test_channel_maps_are_set_and_read_back
    connect do |cluster|
      cluster.set_channel_map(QCM_SLOT, 0, [[0], [1]])
      assert_equal [[0], [1]], cluster.get_channel_map(QCM_SLOT, 0)
      cluster.set_channel_map(QCM_SLOT, 0, [[], []])
      assert_equal [[], []], cluster.get_channel_map(QCM_SLOT, 0)
      cluster.set_acquisition_channel_map(QRM_SLOT, 0, [[0], [1]])
      assert_equal [[0], [1]], cluster.get_acquisition_channel_map(QRM_SLOT, 0)
    end
  end

  def test_settings_of_the_modules_are_set_and_read_back
    connect do |cluster|
      cluster.set_module_parameter(QCM_SLOT, :dac_offset, 1, 0.25)
      cluster.update_scope_config(QRM_SLOT, {})
      cluster.set_reference_source(false)

      assert_in_delta 0.25, cluster.get_module_parameter(QCM_SLOT, :dac_offset, 1), 1e-3
      assert_kind_of Hash, cluster.get_scope_config(QRM_SLOT)
      assert_raises(ArgumentError) { cluster.get_module_parameter(QCM_SLOT, :gain, 0) }
    end
  end

  def test_the_channels_of_a_timetag_module_are_set_and_read
    connect('--module', '6=qtm') do |cluster|
      cluster.update_io_channel_config(6, 0, { 'out_mode' => 'high' })

      assert_equal 'high', cluster.get_io_channel_config(6, 0)['out_mode']
      assert_kind_of Array, cluster.get_io_channel_scope_data(6, 0)
    end
  end

  private

  def make_constant(value, length, index) = Qrace::Control::Waveform.new(data: [value] * length, index: index)

  def connect(*arguments, &)
    Emulator.start('qblox', '--port', '0', *arguments) { |address| Qrace::Control::Cluster.connect(address, &) }
  end
end
