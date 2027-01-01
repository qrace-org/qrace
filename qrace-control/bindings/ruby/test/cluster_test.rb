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

require 'socket'
require 'utils/two_qubits'

class ClusterTest < Minitest::Test
  # A pulse that is read as a point of the IQ plane.
  READ_POINT = <<~QASM
    OPENQASM 3;
    defcalgrammar "openpulse";
    bit point;
    cal {
      port q0_res;
      frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
      @qrace.clock q0.ro
      frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
      play(q0_ro, constant(0.05, 1200ns));
      delay[100ns] q0_acquire;
      point = capture_v1(q0_acquire, 1us);
    }
  QASM

  def test_a_cluster_says_what_it_is_and_has
    TwoQubits.connect do |cluster|
      modules = cluster.modules

      assert_equal 'Qblox', cluster.identity.manufacturer
      assert_equal [2, 4, 6], modules.keys
      assert_equal 'cluster_qrm', modules[4].model
      assert_predicate modules[4], :rf?
    end
  end

  def test_a_program_runs_from_its_start_to_its_bits
    results = TwoQubits.run(TwoQubits::ONE, 50)

    result = results.fetch('c')
    assert_equal 1, results.length
    assert_equal [:thresholded_iq_integration, :append, 50], [result.protocol, result.bin_mode, result.repetitions]
    assert_equal [1.0] * 50, result.values.bits
  end

  def test_a_run_is_stopped_while_it_is_waited_for
    TwoQubits.connect do |cluster|
      instructions = start_run_that_waits(cluster)
      stopper = Thread.new { sleep(0.05) && cluster.stop_run }

      error = assert_raises(Qrace::Control::Error) { cluster.wait_until_done(instructions) }
      stopper.join

      assert_equal :stopped, error.kind
      assert_equal ['c'], cluster.run(instructions).keys
    end
  end

  def test_an_interrupt_stops_a_run_and_is_raised
    TwoQubits.connect do |cluster|
      instructions = start_run_that_waits(cluster)
      interrupted = Thread.current
      stopper = Thread.new { sleep(0.05) && interrupted.raise(Interrupt) }

      assert_raises(Interrupt) { cluster.wait_until_done(instructions) }
      stopper.join

      assert_equal :stopped, cluster.get_sequencer_status(2, 0).state
    end
  end

  def test_two_entangled_qubits_measure_the_same_nearly_always
    results = TwoQubits.run(File.read(TwoQubits.get_path('bell.qasm')), 200)

    first = results.fetch('c[0]').values.bits
    second = results.fetch('c[1]').values.bits
    assert_includes 60..140, first.count(1)
    assert_operator first.zip(second).count { |a, b| a == b }, :>=, 170
  end

  def test_points_of_the_iq_plane_are_the_same_on_twins_of_one_seed
    first = TwoQubits.run(READ_POINT, 4).fetch('point').values.points
    second = TwoQubits.run(READ_POINT, 4).fetch('point').values.points

    assert_equal 4, first.length
    assert(first.all? { |point| point.real != 0 && point.imaginary != 0 })
    assert_equal first, second
  end

  def test_no_call_of_another_thread_comes_between_the_steps_of_a_run
    instructions = TwoQubits.compile(TwoQubits::ONE)
    steps = Thread::Queue.new

    TwoQubits.connect do |cluster|
      %i[prepare start get_results].each do |step|
        cluster.define_singleton_method(step) do |prepared|
          steps << step
          sleep(0.005)
          super(prepared)
        end
      end
      Array.new(2) { Thread.new { cluster.run(instructions) } }.each(&:join)
    end

    assert_equal %i[prepare start get_results] * 2, Array.new(6) { steps.pop }
  end

  def test_threads_that_share_a_cluster_each_get_the_results_of_their_own_program
    instructions = [TwoQubits::ONE.sub('x q;', ''), TwoQubits::ONE].map do |program|
      TwoQubits.compile(program, repetitions: 20)
    end

    TwoQubits.connect(seed: 7) do |cluster|
      runs = Array.new(6) { |index| Thread.new { cluster.run(instructions[index % 2]) } }

      runs.each_with_index do |run, index|
        # Now and then a qubit decays while it is read.
        assert_equal index.odd?, run.value.fetch('c').values.bits.sum > 10, "run #{index}"
      end
    end
  end

  def test_other_threads_run_while_one_waits_for_the_cluster
    silent = TCPServer.new('127.0.0.1', 0)
    tick_count = 0
    ticker = Thread.new { loop { sleep(0.001) && (tick_count += 1) } }

    error = assert_raises(Qrace::Control::Error) do
      Qrace::Control::Cluster.connect("127.0.0.1:#{silent.addr[1]}", timeout: 0.2)
    end

    assert_equal :timeout, error.kind
    # A Mac may sleep for ten times as long as it is told.
    assert_operator tick_count, :>, 5
  ensure
    ticker.kill
    silent.close
  end

  def test_a_slot_has_the_module_it_is_told_to
    TwoQubits.connect(modules: { 8 => :qtm }) do |cluster|
      assert_equal 'cluster_qtm', cluster.modules[8].model
    end
    assert_raises(RangeError) { TwoQubits.start_twin(modules: { -1 => :qtm }) }
    assert_raises(ArgumentError) { TwoQubits.start_twin(modules: { 8 => :none }) }
  end

  def test_a_chip_and_its_wiring_are_read_and_written
    assert_includes Qrace::Control::Chip.from_file(TwoQubits.get_path('chip.toml')).to_json, '"transmons"'
    assert_includes Qrace::Control::Wiring.from_file(TwoQubits.get_path('wiring.toml')).to_json, '"drives"'
    error = assert_raises(Qrace::Control::Error) { Qrace::Control::Chip.from_toml('transmons = 3') }
    assert_equal :invalid_input, error.kind
    assert_nil error.line
  end

  def test_a_cluster_that_is_closed_or_not_there_is_refused
    twin = TwoQubits.start_twin
    cluster = Qrace::Control::Cluster.connect(twin.cluster_address)
    2.times { cluster.close }
    assert_raises(IOError) { cluster.identity }

    2.times { twin.stop }
    error = assert_raises(Qrace::Control::Error) { Qrace::Control::Cluster.connect(twin.cluster_address, timeout: 1) }
    assert_equal :connection, error.kind
  end

  def test_a_block_gives_what_it_ends_with_and_closes_its_cluster
    escaped = nil

    given = TwoQubits.connect do |cluster|
      escaped = cluster
      :given
    end

    assert_equal :given, given
    assert_raises(IOError) { escaped.identity }
  end

  def test_a_run_with_a_wrong_timeout_does_not_touch_the_cluster
    instructions = TwoQubits.compile(TwoQubits::ONE)

    TwoQubits.connect do |cluster|
      [0, -1, 50 * 24 * 3600].each do |timeout|
        assert_raises(ArgumentError) { cluster.run(instructions, timeout: timeout) }
      end

      error = assert_raises(Qrace::Control::Error) { cluster.get_results(instructions) }
      assert_includes error.message, 'were the instructions prepared?'
    end
  end

  def test_a_child_process_leaves_the_twin_of_its_parent_running
    TwoQubits.start_twin do |twin|
      Qrace::Control::Cluster.connect(twin.cluster_address) do |cluster|
        _, errors = capture_subprocess_io { Process.wait(fork { twin.stop }) }

        assert_empty errors
        assert_equal 'Qblox', cluster.identity.manufacturer
      end
    end
  end

  private

  # Starts a run that goes on until the sequencer that it synchronizes with, which is not started.
  def start_run_that_waits(cluster)
    instructions = TwoQubits.compile(TwoQubits::ONE)
    cluster.prepare(instructions)
    cluster.arm(instructions)
    cluster.start_sequencer(2, 0)
    instructions
  end
end
