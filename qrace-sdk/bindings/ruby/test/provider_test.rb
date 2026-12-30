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

require 'timeout'
require 'tmpdir'

require_relative 'utils/circuits'
require_relative 'utils/stand_in'

class ProviderTest < Minitest::Test
  POINTS_OF_TWO_SHOTS = [0.5, 1.5].map { |im| [Complex(-1, im), Complex(1, im)] }.freeze
  SIGNALS = [0.5, 1.5].map { |im| Array.new(4) { |re| Complex(re, im) } }.freeze

  def setup
    @provider = Qrace::Provider.new(StandIn.url, token: StandIn::TOKEN)
    @backend = @provider.get_backend('sim_3q')
  end

  def test_the_backends_are_listed_with_what_they_are
    backends = @provider.backends

    assert_equal %w[sim_3q offline], backends.map(&:name)
    assert_equal [true, false], backends.map(&:online?)
    simulator = backends.first
    assert_equal [3, true], [simulator.num_qubits, simulator.simulator?]
    assert_equal ['2027.1.0-rc.5', 'Three qubits in a row'], [simulator.version, simulator.description]
    assert_equal '#<Qrace::Backend sim_3q>', simulator.inspect
  end

  def test_a_circuit_fitted_to_a_backend_is_run_on_it
    fitted = Qrace.transpile(Circuits.make_bell_pair, @backend.target)

    job = @backend.run(fitted.circuit, shots: 100)

    assert_equal :done, job.wait
    result = job.result
    assert_equal 100, result.shots
    assert_equal({ '00' => 50, '11' => 50 }, result.get_counts)
  end

  def test_a_client_with_a_key_sends_jobs_for_its_users
    backend_itself = Qrace::Provider.with_key(StandIn.url, client: 'lab', key_file: StandIn::CLIENT_KEY)
    of_ada = backend_itself.for_user('ada')

    job = of_ada.get_backend('sim_3q').run(Circuits.make_bell_pair, shots: 10)

    assert_equal({ '00' => 5, '11' => 5 }, of_ada.job(job.job_id).result.get_counts)
    assert_raises(Qrace::Error) { backend_itself.for_user('bob').job(job.job_id) }
  end

  def test_a_key_that_cannot_be_read_is_refused
    refused = assert_raises(Qrace::Error) do
      Qrace::Provider.with_key(StandIn.url, client: 'lab', key_file: 'missing.key')
    end

    assert_includes refused.message, 'missing.key'
  end

  def test_the_circuits_of_a_job_have_counts_of_their_own
    bell = Circuits.make_bell_pair

    result = @backend.run([bell, bell.copy.measure_all]).result

    assert_equal 1024, result.shots
    assert_equal({ '00 00' => 512, '11 11' => 512 }, result.get_counts(1))
    assert_refused(:invalid_input, 'there is no circuit 2') { result.get_counts(2) }
    assert_raises(RangeError) { result.get_counts(-1) }
  end

  def test_the_bits_of_each_shot_come_in_order
    result = @backend.run(Circuits.make_bell_pair, shots: 3).result

    assert_equal 2, result.meas_level
    assert_equal %w[00 11 00], result.get_memory
    assert_refused(:invalid_input, 'levels 0 and 1 only') { result.get_points }
  end

  def test_the_points_of_each_measured_bit_are_read
    bell = Circuits.make_bell_pair

    single = @backend.run(bell, shots: 2, meas_level: 1).result
    average = @backend.run(bell, shots: 2, meas_level: 1, meas_return: :avg).result

    assert_equal 1, single.meas_level
    assert_equal POINTS_OF_TWO_SHOTS, single.get_points
    assert_equal [[Complex(0, 0.5)], [Complex(0, 1.5)]], average.get_points
    assert_refused(:invalid_input, 'level 2 only') { single.get_counts }
  end

  def test_the_signal_is_read
    result = @backend.run(Circuits.make_bell_pair, shots: 2, meas_level: 0).result

    assert_equal 0, result.meas_level
    assert_equal SIGNALS, result.get_points
  end

  def test_the_data_of_a_job_are_saved_and_read
    job = @backend.run(Circuits.make_bell_pair, shots: 2, meas_level: 0)

    saved = Dir.mktmpdir do |folder|
      job.save_data("#{folder}/job.npz")
      Qrace::JobData.read("#{folder}/job.npz")
    end

    [saved, job.data].each do |data|
      assert_equal [job.job_id, 2, 0, :avg], [data.job_id, data.shots, data.meas_level, data.meas_return]
      assert_equal 2, data.measurements.length
      second = data.measurements[1]
      assert_equal [0, 7, 1], [second.circuit, second.qubit, second.clbit]
      assert_equal [50e6, 2e-6], [second.frequency, second.start]
      assert_equal SIGNALS[1], second.points
    end
  end

  def test_the_points_behind_the_bits_are_in_the_data
    data = @backend.run(Circuits.make_bell_pair, shots: 2).data

    assert_equal 2, data.meas_level
    first = data.measurements.first
    assert_equal POINTS_OF_TWO_SHOTS[0], first.points
    assert_nil first.frequency
    assert_nil first.start
  end

  def test_a_level_or_a_file_that_there_is_not_is_refused
    bell = Circuits.make_bell_pair

    assert_raises(ArgumentError) { @backend.run(bell, meas_level: 3) }
    assert_raises(ArgumentError) { @backend.run(bell, meas_level: 1, meas_return: :mean) }
    assert_refused(:invalid_input, 'mean') { @backend.run(bell, meas_level: 0, meas_return: :single) }
    error = assert_raises(Qrace::Error) { Qrace::JobData.read('nowhere.npz') }
    assert_includes error.message, 'nowhere.npz'
  end

  def test_a_result_and_data_that_are_closed_are_refused
    job = @backend.run(Circuits.make_bell_pair, shots: 2)
    result = job.result
    data = job.data
    first = data.measurements.first

    result.close
    data.close

    assert_raises(IOError) { result.get_counts }
    assert_raises(IOError) { first.points }
  end

  def test_a_job_is_found_by_its_id
    sent = @backend.run(Circuits.make_bell_pair, shots: 10)

    found = @provider.job(sent.job_id)

    assert_equal({ '00' => 5, '11' => 5 }, found.result.get_counts)
  end

  def test_a_cancelled_job_has_no_result
    job = @backend.run(Circuits.make_bell_pair)

    job.cancel

    assert_equal :cancelled, job.status
    error = assert_raises(Qrace::Error) { job.result }
    assert_includes error.message, 'was cancelled'
    assert_equal :backend_error, error.kind
  end

  def test_a_status_is_final_once_the_job_has_ended
    assert_equal [false, false, true, true, true],
                 %i[queued running done cancelled failed].map { |status| Qrace::JobStatus.final?(status) }
  end

  def test_waiting_ends_at_its_timeout
    assert_equal :queued, @provider.job('queued-job').wait(timeout: 0.01)
  end

  def test_waiting_is_cut_short_by_an_interrupt
    job = @provider.job('queued-job')
    signal = Thread.new { sleep(0.2) && Process.kill(:INT, Process.pid) }
    started = Process.clock_gettime(Process::CLOCK_MONOTONIC)

    assert_raises(Interrupt) { job.result }
    assert_operator Process.clock_gettime(Process::CLOCK_MONOTONIC) - started, :<, 10
  ensure
    signal&.join
  end

  def test_waiting_is_cut_short_by_a_timeout_of_ruby
    job = @provider.job('queued-job')

    assert_raises(Timeout::Error) { Timeout.timeout(0.2) { job.wait } }
  end

  def test_a_timeout_that_is_no_time_is_refused
    job = @provider.job('queued-job')

    [-1, Float::NAN].each { |timeout| assert_raises(ArgumentError) { job.wait(timeout: timeout) } }
    assert_raises(TypeError) { job.wait(timeout: '1') }
  end

  def test_what_the_server_refuses_is_raised_with_its_kind
    bell = Circuits.make_bell_pair
    stranger = Qrace::Provider.new(StandIn.url, token: 'another')
    nobody = Qrace::Provider.new('http://127.0.0.1:1')

    assert_refused(:backend_error, 'qubit 0 is not calibrated') { @provider.job('failed-job').result }
    assert_refused(:invalid_input, 'at most 1000000 shots') { @backend.run(bell, shots: 1_000_001) }
    assert_refused(:invalid_input, 'the token is not valid') { stranger.backends }
    assert_refused(:connection_error, '') { nobody.backends }
  end

  private

  def assert_refused(kind, words, &)
    error = assert_raises(Qrace::Error, &)
    assert_equal kind, error.kind
    assert_includes error.message, words
  end
end
