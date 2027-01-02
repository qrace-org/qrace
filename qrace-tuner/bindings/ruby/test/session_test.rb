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

require 'tmpdir'
require 'utils/two_transmons'

# Sessions on a twin of a chip.
class SessionTest < Minitest::Test
  RESONATOR = 'resonator_spectroscopy'.freeze
  RABI_NODES = [RESONATOR, 'qubit_01_spectroscopy', 'rabi_oscillations'].freeze

  def test_a_qubit_is_tuned_and_each_node_is_told_as_it_starts_and_ends
    told = []

    TwoTransmons.open_session do |session|
      runs = session.tune('rabi_oscillations') do |progress|
        assert_equal ['q06'], progress.elements
        told << [progress.finished?, progress.node]
      end

      assert_equal RABI_NODES, runs.map(&:node)
      assert_equal RABI_NODES.flat_map { |node| [[false, node], [true, node]] }, told
      assert_in_delta 4.8e9, runs[1].fits['q06']['frequency'].value, 1e6
      assert_equal 'calibrated', session.device_state.to_h['cs']['q06']['rabi_oscillations']
      assert_includes session.device_file, 'defcal'
    end
  end

  def test_what_a_node_measured_is_complex_with_a_value_for_each_point_of_its_axes
    TwoTransmons.open_session do |session|
      variable = session.run_node(RESONATOR).dataset.variables['yq06']

      assert_kind_of Complex, variable.values.first
      assert_equal variable.shape.reduce(:*), variable.values.length
      assert_equal variable.axes.length, variable.shape.length
    end
  end

  def test_what_a_session_records_is_analysed_to_the_same_fits
    Dir.mktmpdir do |output|
      run = TwoTransmons.open_session(output: output) { |session| session.run_node(RESONATOR) }

      folder = File.dirname(Dir.glob("#{output}/**/dataset.json").fetch(0))
      assert_equal run.dataset, Qrace::Tuner.read_dataset(folder)
      assert_equal run.fits['q06'], Qrace::Tuner.analyse(RESONATOR, folder, 'q06')
    end
  end

  def test_a_session_starts_from_what_an_earlier_one_found
    state = TwoTransmons.open_session do |session|
      session.tune(RESONATOR)
      session.device_state
    end

    runs = TwoTransmons.open_session(start: state) { |session| session.tune('qubit_01_spectroscopy') }

    assert_equal ['qubit_01_spectroscopy'], runs.map(&:node)
  end

  def test_nodes_run_in_the_order_given
    nodes = [RESONATOR, 'qubit_01_spectroscopy', RESONATOR]

    runs = TwoTransmons.open_session { |session| session.run_nodes(nodes) }

    assert_equal nodes, runs.map(&:node)
  end

  def test_a_stopped_tune_raises_and_the_session_goes_on
    TwoTransmons.open_session do |session|
      error = assert_raises(Qrace::Tuner::Error) do
        session.tune('rabi_oscillations') { |progress| session.stop if progress.finished? }
      end

      assert_equal :stopped, error.kind
      assert_includes session.run_node(RESONATOR).fits, 'q06'
    end
  end

  def test_what_a_block_raises_and_its_break_end_the_tune
    TwoTransmons.open_session do |session|
      assert_raises(IndexError) { session.tune('rabi_oscillations') { raise IndexError } }
      assert_equal(:enough, session.tune('rabi_oscillations') { break :enough })

      assert_includes session.run_node(RESONATOR).fits, 'q06'
    end
  end

  def test_a_close_from_the_block_stops_the_tune
    nodes = []
    TwoTransmons.open_session do |session|
      error = assert_raises(Qrace::Tuner::Error) do
        session.tune('rabi_oscillations') do |progress|
          nodes << progress.node
          session.close
        end
      end

      assert_equal :stopped, error.kind
    end
    assert_equal [RESONATOR], nodes.uniq
  end

  def test_other_threads_run_while_a_node_does_and_a_call_of_theirs_waits_for_it
    TwoTransmons.open_session do |session|
      tick_count = 0
      ticker = Thread.new { loop { sleep(0.001) && (tick_count += 1) } }

      runs = Array.new(2) { Thread.new { session.run_node(RESONATOR) } }.map(&:value)

      assert_equal [RESONATOR, RESONATOR], runs.map(&:node)
      # A Mac may sleep for ten times as long as it is told.
      assert_operator tick_count, :>, 5
    ensure
      ticker&.kill
    end
  end

  def test_a_node_that_is_not_known_is_refused
    TwoTransmons.open_session do |session|
      error = assert_raises(Qrace::Tuner::Error) { session.tune('rabi') }

      assert_equal :invalid_input, error.kind
      assert_includes error.message, 'rabi'
    end
  end

  def test_a_cluster_that_is_not_there_is_a_connection_error
    error = assert_raises(Qrace::Tuner::Error) { TwoTransmons.open_on('127.0.0.1:1') }

    assert_equal :connection, error.kind
  end

  def test_a_closed_session_is_refused
    escaped = TwoTransmons.open_session { |session| session }

    assert_raises(IOError) { escaped.run_node(RESONATOR) }
    assert_nil escaped.close
  end

  def test_an_spi_configuration_without_its_port_and_a_wrong_timeout_are_refused
    spi_config = Qrace::Tuner::SpiConfig.from_file('spi_config.toml')

    assert_raises(ArgumentError) { TwoTransmons.open_on('127.0.0.1:1', spi_config: spi_config) }
    assert_raises(ArgumentError) { TwoTransmons.open_on('127.0.0.1:1', timeout: 0) }
    assert_raises(ArgumentError) { TwoTransmons.open_on('127.0.0.1:1', timeout: Float::INFINITY) }
  end

  def test_a_cz_is_tuned_and_the_seed_file_of_the_backend_holds_it
    options = {
      couplers: ['q06_q07'],
      spi_config: Qrace::Tuner::SpiConfig.from_file('spi_config.toml'),
      spi_port: ->(twin) { twin.rack_addresses.fetch('spi') },
    }

    TwoTransmons.open_session(qubits: %w[q06 q07], **options) do |session|
      runs = session.tune('cz_local_phases')

      assert_equal 'cz_local_phases', runs.last.node
      assert_equal 'calibrated', session.device_state.to_h['cs']['q06_q07']['cz_local_phases']
      assert_includes session.device_file, 'defcal cz'
      assert_match(/full_name = "q06_q07"[^\[]*cz_pulse_duration_constant = /, session.device_state.to_calibration_seed)
    end
  end

  def test_a_program_and_a_current_beyond_a_limit_fail_before_they_are_played_or_set
    within = run_limited('readout = 1.0', 'readout = 1.0', RESONATOR)
    program = assert_raises(Qrace::Tuner::Error) { run_limited('readout = 1.0', 'readout = 0.01', RESONATOR) }
    current = assert_raises(Qrace::Tuner::Error) do
      run_limited('max_current = 3e-3', 'max_current = 1e-6', 'resonator_spectroscopy_vs_current')
    end

    assert_empty within.failures
    assert_equal :invalid_input, program.kind
    assert_includes program.message, 'max_amplitude'
    assert_equal :invalid_input, current.kind
    assert_includes current.message, 'max_current'
  end

  private

  # Runs a node on the chip's limits, with one of them replaced by a lower one.
  def run_limited(limit, lower, node)
    options = {
      couplers: ['q06_q07'],
      spi_config: Qrace::Tuner::SpiConfig.from_file('spi_config.toml'),
      spi_port: ->(twin) { twin.rack_addresses.fetch('spi') },
      limits: Qrace::Tuner::Limits.from_toml(File.read('limits.toml').sub(limit, lower)),
    }
    TwoTransmons.open_session(qubits: %w[q06 q07], **options) { |session| session.run_node(node) }
  end
end
