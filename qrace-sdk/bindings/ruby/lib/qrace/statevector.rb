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

module Qrace
  # The state of some qubits, which `Qrace.get_statevector` gives.
  class Statevector
    # The most qubits a state may have for a list of an object for each value: about a million.
    MAX_LISTED_QUBITS = 20
    private_constant :MAX_LISTED_QUBITS

    # What the library knows the state by.
    attr_reader :handle # :nodoc:
    # How many qubits the state is of.
    attr_reader :num_qubits

    def initialize(handle) # :nodoc:
      @handle = handle
      @num_qubits = QraceLayer.statevector_num_qubits(handle)
    end

    # Makes a state with a letter a qubit, qubit 0 last: `0`, `1`, `+` for `h` of a 0, `-` for `h` of a 1, and `r` and
    # `l` for those with an `s` after the `h`.
    def self.from_label(label) = new(QraceLayer.statevector_from_label(label))

    # Lists the amplitude of each value of the qubits, as a Complex, at the index the value is as a number: bit q of the
    # index is qubit q. For a state of 20 qubits at most.
    def amplitudes
      check_is_listed(:amplitudes)
      Qrace.read_complex_numbers(QraceLayer.statevector_get_amplitudes(handle))
    end

    # Gives one amplitude: the one at `index` of `amplitudes`, for a state of any size.
    def amplitude(index)
      amplitude = QraceLayer.statevector_get_amplitude(handle, index)
      Complex(amplitude.re, amplitude.im)
    end

    # Lists how likely each value of the qubits is to be measured, at the index its amplitude has.
    def probabilities = QraceLayer.statevector_get_probabilities(handle)

    # Gives how likely each value of the qubits is to be measured, by the value as a key of counts writes it: qubit 0
    # last. A value that is never measured is left out. For a state of 20 qubits at most.
    def probabilities_dict
      check_is_listed(:probabilities_dict)
      likely = probabilities.each_with_index.select { |probability, _| probability.positive? }
      likely.to_h { |probability, index| [index.to_s(2).rjust(num_qubits, '0'), probability] }
    end

    # Gives what the state is expected to measure of an observable: its mean over many shots.
    def expectation_value(observable)
      QraceLayer.statevector_expectation_value(handle, observable.handle)
    end

    # Gives the state that a circuit leaves of this one, which stays as it is. The circuit is on as many qubits, and
    # neither measures nor resets one.
    def evolve(circuit)
      Qrace.use_copy(circuit) { |copy| Statevector.new(QraceLayer.statevector_evolve(handle, copy)) }
    end

    # Measures every qubit of `shots` copies of the state, and counts what they were. The same `seed` gives the same
    # counts.
    def sample_counts(shots, seed: nil)
      Counts.read(QraceLayer.statevector_sample_counts(handle, shots, seed))
    end

    # Measures some qubits, or every one if none is named. Gives what they were and the state after that, and leaves
    # this one as it is. The value is written as a key of counts is: the first of `qubits` last.
    def measure(qubits = [], seed: nil)
      measured = QraceLayer.statevector_measure(handle, qubits, seed)
      value = QraceLayer.measured_state_get_value(measured)
      [value, Statevector.new(QraceLayer.measured_state_get_statevector(measured))]
    ensure
      measured&.close
    end

    # Gives the memory of the state back now, and not once nothing holds it.
    def close = handle.close

    private

    # Refuses a state whose values, each as an object, would fill the memory.
    def check_is_listed(method)
      return if num_qubits <= MAX_LISTED_QUBITS

      message = "unsupported: #{method} is for #{MAX_LISTED_QUBITS} qubits at most, and the state has #{num_qubits}: " \
                'use probabilities, or amplitude(index) for one'
      raise Error.new(:unsupported, message)
    end
  end

  # Makes numbers of Ruby of those that the library has.
  def self.read_complex_numbers(numbers) # :nodoc:
    numbers.map { |number| Complex(number.re, number.im) }
  end
end
