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

module Alqontrol
  # What a simulation measured.
  class SimulationResult
    # How many times the circuit was run.
    attr_reader :shots
    # What the random numbers started from: given again, it gives the same counts again.
    attr_reader :seed

    def initialize(handle) # :nodoc:
      @shots = AlqontrolLayer.simulation_result_get_shots(handle)
      @seed = AlqontrolLayer.simulation_result_get_seed(handle)
      @counts = Counts.read(AlqontrolLayer.simulation_result_get_counts(handle)).freeze
    end

    # Gives how many shots measured each value of the bits, in the order of the values. A key has a character a bit, the
    # first bit last: a circuit that flips qubit 0 of two and measures both counts `01`.
    def get_counts = @counts
  end

  # Runs a circuit some times and counts what its bits were at the end of each.
  #
  # `shots` is how many times it is run: 1024 if left out. The same `seed` gives the same counts. `max_qubits` is the
  # most qubits a circuit may use, unless its gates are Clifford gates alone: 28 if left out, whose state takes 4 GiB.
  #
  # `noise` says what goes wrong with the qubits, and how often: `{ bit_flip: 0.01 }`. Without it, gates and
  # measurements are exact. Each of these is a chance from 0 to 1, and 0 if left out:
  #
  # * `bit_flip`, that a gate flips a qubit it is on, and `phase_flip`, that it flips the phase of one.
  # * `depolarizing`, that a gate on one qubit is followed by an X, a Y or a Z, each as likely, and
  #   `depolarizing_two_qubit`, the same for each qubit of a gate on more.
  # * `depolarizing_pair`, that a gate on two qubits is followed by an error on the pair, each of the 15 as likely.
  # * `readout_0_as_1` and `readout_1_as_0`, that a qubit is read as what it is not.
  #
  # With `relaxation: { t1: 50e-6, t2: 70e-6, gate_seconds: 20e-9 }` a qubit also loses its state as time passes: `t1`
  # is how many seconds one at 1 takes to fall to 0, and `t2`, at most twice that, how many its phase takes to fade.
  #
  # `local` lists the gates and qubits with noise of their own, in place of the rest: `{ gate: 'cx', qubits: [0, 1],
  # noise: { depolarizing_pair: 0.05 } }`. Without a `gate` it is for every gate, and for qubits that wait or are read.
  # `qubits` has none for every qubit, one for that qubit, and several for the gates on exactly those. Of several that
  # fit, the last counts.
  def self.simulate(circuit, shots: nil, seed: nil, max_qubits: nil, noise: nil)
    options = write_simulation_options(shots, seed, max_qubits, noise)
    use_copy(circuit) { |handle| SimulationResult.new(AlqontrolLayer.simulate(handle, options)) }
  end

  # Gives the state a circuit that neither measures nor resets leaves, with exact gates: 28 qubits at most.
  def self.get_statevector(circuit)
    use_copy(circuit) { |handle| Statevector.new(AlqontrolLayer.get_statevector(handle)) }
  end

  # Works out what an observable is expected to measure of the state a circuit leaves: its mean over many shots,
  # exactly.
  #
  # The circuit neither measures nor resets, and uses 28 qubits at most, or 10,000 if its gates are Clifford gates
  # alone, as `h`, `s` and `cx` are.
  def self.get_expectation_value(circuit, observable)
    use_copy(circuit) { |handle| AlqontrolLayer.get_expectation_value(handle, observable.handle) }
  end

  # Works out what an observable is expected to measure on noisy qubits: the mean of what the state of each shot is
  # expected to, which is as close as the shots are many. The options are those of `simulate`.
  #
  # The circuit may measure and reset as it goes, and what it leaves is then the state after that.
  def self.estimate_expectation_value(circuit, observable, shots: nil, seed: nil, max_qubits: nil, noise: nil)
    options = write_simulation_options(shots, seed, max_qubits, noise)
    use_copy(circuit) do |handle|
      AlqontrolLayer.estimate_expectation_value(handle, observable.handle, options)
    end
  end

  # Works out how fast the value of an observable that a circuit is expected to measure grows with each of its
  # parameters, where they have these values: a number a parameter, in the order of `circuit.parameters`.
  #
  # The circuit neither measures nor resets, and is run once forward and once back however many parameters it has.
  def self.get_gradient(circuit, values, observable)
    names = values.keys.map(&:to_s)
    use_copy(circuit) do |handle|
      gradient = AlqontrolLayer.get_gradient(handle, names, values.values, observable.handle)
      AlqontrolLayer.gradient_get_values(gradient)
    end
  end

  # Copies what is asked of a simulation into the library.
  def self.write_simulation_options(shots, seed, max_qubits, noise)
    options = AlqontrolLayer.simulation_options_new
    AlqontrolLayer.simulation_options_set_shots(options, shots) unless shots.nil?
    AlqontrolLayer.simulation_options_set_seed(options, seed) unless seed.nil?
    AlqontrolLayer.simulation_options_set_max_qubits(options, max_qubits) unless max_qubits.nil?
    AlqontrolLayer.simulation_options_set_noise(options, write_noise(**noise)) unless noise.nil?
    options
  end

  # Gives a block a copy of a circuit for a call that may take long. A circuit is used by one call at a time, so that
  # another thread would wait for the call to end.
  def self.use_copy(circuit)
    copy = circuit.copy
    yield copy.handle
  ensure
    copy&.close
  end

  # Makes what the library has for a noise model.
  def self.write_noise(
    bit_flip: 0,
    phase_flip: 0,
    depolarizing: 0,
    depolarizing_two_qubit: 0,
    depolarizing_pair: 0,
    readout_0_as_1: 0,
    readout_1_as_0: 0,
    relaxation: nil,
    local: []
  )
    model = AlqontrolLayer.noise_model_new
    AlqontrolLayer.noise_model_set_bit_flip(model, bit_flip)
    AlqontrolLayer.noise_model_set_phase_flip(model, phase_flip)
    AlqontrolLayer.noise_model_set_depolarizing(model, depolarizing)
    AlqontrolLayer.noise_model_set_depolarizing_two_qubit(model, depolarizing_two_qubit)
    AlqontrolLayer.noise_model_set_depolarizing_pair(model, depolarizing_pair)
    AlqontrolLayer.noise_model_set_readout_0_as_1(model, readout_0_as_1)
    AlqontrolLayer.noise_model_set_readout_1_as_0(model, readout_1_as_0)
    write_relaxation(model, **relaxation) unless relaxation.nil?
    local.each { |part| add_local_noise(model, **part) }
    model
  end

  # Sets how the qubits of a noise model lose their state.
  def self.write_relaxation(model, t1:, t2:, gate_seconds:)
    AlqontrolLayer.noise_model_set_relaxation(model, t1, t2, gate_seconds)
  end

  # Gives some gates or qubits of a noise model noise of their own.
  def self.add_local_noise(model, noise:, gate: nil, qubits: [])
    AlqontrolLayer.noise_model_add_local(model, gate, Array(qubits), write_noise(**noise))
  end

  private_class_method :write_noise, :write_relaxation, :add_local_noise
end
