# This code is part of alqontrol.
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

require_relative 'utils/circuits'

class SimulationTest < Minitest::Test
  # Its state is expected to measure `cos(a) * cos(b)` of ZZ.
  TWO_ANGLES = 'input float a; input float b; qubit[2] q; rx(a) q[0]; ry(b) q[1];'
  MIB = 1024 * 1024

  def test_a_bell_pair_is_measured_alike_and_a_seed_gives_the_same_counts_again
    circuit = Circuits.make_bell_pair

    result = Alqontrol.simulate(circuit, shots: 1000)
    counts = result.get_counts

    assert_equal %w[00 11], counts.keys
    assert_equal [1000, 1000], [counts.values.sum, result.shots]
    assert_equal counts, Alqontrol.simulate(circuit, shots: 1000, seed: result.seed).get_counts
  end

  def test_what_is_left_out_is_as_the_library_has_it
    assert_equal 1024, Alqontrol.simulate(Circuits.make_bell_pair).shots
  end

  def test_any_seed_there_is_can_be_given
    seed = 2**64 - 1

    assert_equal seed, Alqontrol.simulate(Circuits.make_bell_pair, seed: seed).seed
  end

  def test_what_a_simulation_refuses_is_an_error_that_says_why
    circuit = Alqontrol::QuantumCircuit.new(2).t(0).cx(0, 1).measure_all

    refusals = {
      { shots: 0 } => [:invalid_input, 'needs 1 shot or more'],
      { noise: { bit_flip: 2 } } => [:invalid_input, 'from 0 to 1, and not 2'],
      { max_qubits: 1 } => [:unsupported, 'qubits'],
    }
    refusals.each do |options, (kind, words)|
      error = assert_raises(Alqontrol::Error) { Alqontrol.simulate(circuit, **options) }
      assert_equal kind, error.kind
      assert_includes error.message, words
    end
  end

  def test_other_threads_use_what_a_long_call_works_on
    ansatz = Alqontrol.real_amplitudes(20, :reverse_linear, 10)
    observable = Alqontrol::SparsePauliOp.from_list([['Z' * 20, 1]])
    values = ansatz.parameters.to_h { |name| [name, 0.1] }
    is_done = false
    call = Thread.new { Alqontrol.get_gradient(ansatz, values, observable).tap { is_done = true } }

    # The call has begun, and is far from its end.
    sleep(0.2)
    num_qubits = [ansatz.num_qubits, observable.num_qubits]

    refute is_done
    assert_equal [20, 20], num_qubits
    assert_equal ansatz.parameters.length, call.value.length
  end

  def test_a_circuit_may_be_changed_while_a_long_call_works_on_it
    circuit = make_long_circuit(10)
    observable = Alqontrol::SparsePauliOp.from_list([['X' * 20, 1]])
    line = Alqontrol::Target.new(20, (0...19).map { |qubit| [qubit, qubit + 1] }, %w[rx ry rz cz])

    assert_may_be_changed(circuit) { Alqontrol.get_statevector(circuit) }
    assert_may_be_changed(circuit) { Alqontrol.get_expectation_value(circuit, observable) }
    circuit.measure_all
    assert_may_be_changed(circuit) { Alqontrol.simulate(circuit) }
    long_circuit = make_long_circuit(200)
    assert_may_be_changed(long_circuit) { Alqontrol.transpile(long_circuit, line, optimization_level: 3) }
  end

  def test_an_observable_is_estimated_on_noisy_qubits
    circuit = Alqontrol::QuantumCircuit.new(1).h(0)
    observable = Alqontrol::SparsePauliOp.from_list([['X', 1]])

    value = Alqontrol.estimate_expectation_value(circuit, observable, shots: 10, noise: { phase_flip: 1 })

    assert_in_delta(-1, value)
  end

  def test_some_gates_and_qubits_have_noise_of_their_own
    circuit = Alqontrol::QuantumCircuit.new(2).x(0).x(1).cx(0, 1).measure_all
    flip = { gate: 'x', qubits: [0], noise: { bit_flip: 1 } }
    pair = { qubits: [1, 0], noise: { depolarizing_pair: 1 } }

    flipped = Alqontrol.simulate(circuit, shots: 100, noise: { local: [flip] })
    mixed = Alqontrol.simulate(circuit, shots: 100, noise: { local: [flip, pair] })

    assert_equal({ '10' => 100 }, flipped.get_counts)
    assert_equal 4, mixed.get_counts.size
  end

  def test_a_state_gives_its_amplitudes_and_probabilities
    state = Alqontrol.get_statevector(Alqontrol::QuantumCircuit.new(2).x(0))

    assert_equal 2, state.num_qubits
    assert_equal [0, 1, 0, 0], state.amplitudes
    assert_equal Complex(1, 0), state.amplitude(1)
    assert_equal [0, 1, 0, 0], state.probabilities
    assert_equal({ '01' => 1 }, state.probabilities_dict)
    error = assert_raises(Alqontrol::Error) { state.amplitude(4) }
    assert_includes error.message, 'there is no amplitude 4: the state has 4'
  end

  def test_a_state_goes_on_from_a_label_and_is_measured
    bell = Alqontrol::Statevector.from_label('+0').evolve(Alqontrol::QuantumCircuit.new(2).cx(1, 0))

    counts = bell.sample_counts(1000, seed: 7)
    value, after = bell.measure([1], seed: 3)

    assert_equal %w[00 11], counts.keys
    assert_equal 1000, counts.values.sum
    assert_equal counts, bell.sample_counts(1000, seed: 7)
    assert_equal [value * 2], after.probabilities_dict.keys
    assert_equal value * 2, after.measure.first
    assert_equal 2, bell.probabilities_dict.size
    error = assert_raises(Alqontrol::Error) { Alqontrol::Statevector.from_label('0x') }
    assert_includes error.message, "'0x' has 'x'"
  end

  def test_a_state_of_many_qubits_gives_what_fits_in_memory_and_refuses_the_rest
    state = Alqontrol.get_statevector(Alqontrol::QuantumCircuit.new(21).x(20))

    assert_equal 1 << 20, state.probabilities.index(1)
    assert_equal 1, state.amplitude(1 << 20)
    %i[amplitudes probabilities_dict].each do |method|
      error = assert_raises(Alqontrol::Error) { state.public_send(method) }
      assert_equal :unsupported, error.kind
      assert_includes error.message, 'for 20 qubits at most, and the state has 21'
    end
  end

  def test_the_memory_of_a_state_is_given_back_once_it_is_closed
    circuit = Alqontrol::QuantumCircuit.new(20).h(0)
    start = read_memory

    # Each state takes 16 MiB, so all of them 1600 MiB.
    100.times { Alqontrol.get_statevector(circuit).close }

    assert_operator read_memory - start, :<, 200 * MIB
  end

  def test_an_observable_is_asked_of_a_state_and_of_counts
    state = Alqontrol.get_statevector(Alqontrol::QuantumCircuit.new(2).h(0).cx(0, 1))
    observable = Alqontrol::SparsePauliOp.from_list([['ZZ', 1], ['XX', 0.5]])
    parity = Alqontrol::SparsePauliOp.from_list({ 'ZZ' => 1 })
    counts = { '00' => 60, '01' => 10, '11' => 30 }

    assert_equal [['ZZ', 1], ['XX', 0.5]], observable.to_list
    assert_in_delta 1.5, state.expectation_value(observable)
    assert_in_delta 0.8, Alqontrol.get_expectation_value_of_counts(counts, parity)
  end

  def test_a_gradient_has_a_number_a_parameter_in_the_order_of_the_circuit
    circuit = Alqontrol::QuantumCircuit.from_qasm(TWO_ANGLES)
    energy = Alqontrol::SparsePauliOp.from_list([['ZZ', 2]])

    gradient = Alqontrol.get_gradient(circuit, { b: 0.3, a: 0.7 }, energy)

    assert_equal 2, gradient.length
    assert_in_delta(-2 * Math.sin(0.7) * Math.cos(0.3), gradient[0], 1e-8)
    assert_in_delta(-2 * Math.cos(0.7) * Math.sin(0.3), gradient[1], 1e-8)
    error = assert_raises(Alqontrol::Error) { Alqontrol.get_gradient(circuit, { a: 0.7 }, energy) }
    assert_equal :invalid_input, error.kind
  end

  def test_shots_are_counted_under_the_keys_of_a_simulation
    circuit = Circuits.make_bell_pair

    counts = Alqontrol.get_counts_of_shots(circuit, { 'c[0]' => [0, 1, 1], 'c[1]' => [0, 1, 0] })
    of_range = Alqontrol.get_counts_of_shots(Alqontrol::QuantumCircuit.new(1, 1).measure(0, 0), { 'c[0]' => 0..1 })

    assert_equal({ '00' => 1, '01' => 1, '11' => 1 }, counts)
    assert_equal({ '0' => 1, '1' => 1 }, of_range)
    error = assert_raises(Alqontrol::Error) do
      Alqontrol.get_counts_of_shots(circuit, { 'c[0]' => [Float::NAN], 'c[1]' => [0] })
    end
    assert_includes error.message, "the bit 'c[0]' has the value NaN"
  end

  private

  def make_long_circuit(reps)
    ansatz = Alqontrol.real_amplitudes(20, :full, reps)
    ansatz.assign_parameters(ansatz.parameters.to_h { |name| [name, 0.1] })
  end

  # Checks that a circuit is changed at once while a call that takes much longer runs on another thread.
  def assert_may_be_changed(circuit, &call)
    size = circuit.size
    thread = Thread.new(&call)
    sleep(0.1)

    start = Process.clock_gettime(Process::CLOCK_MONOTONIC)
    circuit.x(0)
    seconds = Process.clock_gettime(Process::CLOCK_MONOTONIC) - start

    assert_operator seconds, :<, 0.1, 'the change waited for the call'
    assert_predicate thread, :alive?, 'the call was done before the circuit was changed'
    assert_equal size + 1, circuit.size
    thread.join
  end

  # Reads how many bytes of memory the process has.
  def read_memory = Integer(`ps -o rss= -p #{Process.pid}`) * 1024
end
