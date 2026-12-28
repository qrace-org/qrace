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
  # A device, as a circuit is fitted to it: its qubits, its gates and which qubits are coupled.
  class Target
    # Makes the device a device configuration of rfqontrol describes, from the text of its JSON or YAML file. Qubits and
    # couplings that are not calibrated are left out.
    def self.from_device_config(text) = wrap(AlqontrolLayer.target_from_device_config(text))

    # Makes a target of what the library has for one.
    def self.wrap(handle) # :nodoc:
      allocate.tap { |target| target.instance_variable_set(:@handle, handle) }
    end

    # What the library knows the target by.
    attr_reader :handle # :nodoc:

    # Makes a device of qubits counted from 0: `Target.new(3, [[0, 1], [1, 2]], ['rx', 'ry', 'rz', 'cz'])`.
    #
    # `coupling_map` has the pairs of qubits a gate can be on, either way round, and `basis_gates` the gates of the
    # device, by the names `stdgates.inc` has for them.
    def initialize(num_qubits, coupling_map, basis_gates)
      couplings = coupling_map.map { |pair| write_coupling(pair) }
      @handle = AlqontrolLayer.target_new(num_qubits, couplings, basis_gates.map(&:to_s))
    end

    # Lists the numbers of its qubits. One may be missing, as that of a qubit out of use.
    def qubits = AlqontrolLayer.target_get_qubits(handle)

    # Lists the pairs of qubits a gate can be on, either way round.
    def coupling_map
      count = AlqontrolLayer.target_get_coupling_count(handle)
      Array.new(count) { |index| AlqontrolLayer.target_get_coupling(handle, index).to_a }
    end

    # Gives the memory of the target back now, and not once nothing holds it.
    def close = handle.close

    private

    def write_coupling(pair)
      case pair
      in [Integer => qubit1, Integer => qubit2] then AlqontrolLayer::Coupling.new(qubit1: qubit1, qubit2: qubit2)
      else raise ArgumentError, "a coupling is a pair of qubits, not #{pair.inspect}"
      end
    end
  end

  # A circuit fitted to a target: the `circuit`, on the qubits of the target, which it names as hardware qubits, `$3`;
  # `initial_layout`, the qubit of the target that each qubit of the circuit starts on; and `final_layout`, the one it
  # is on at the end, which differs where qubits were swapped to meet.
  FittedCircuit = Data.define(:circuit, :initial_layout, :final_layout)

  # Fits a circuit to a device: gives one that does the same with the gates of the target only, on qubits it couples.
  #
  # `optimization_level` is how much is done to make the circuit short, from 0 to 3: 2 if left out. `initial_layout`
  # is the qubit of the target each qubit of the circuit starts on: chosen if left out. With `should_reset_qubits:
  # false` the circuit does not start by resetting the qubits it uses, which a device starts a shot with as the last
  # one left them.
  def self.transpile(circuit, target, optimization_level: nil, initial_layout: nil, should_reset_qubits: nil)
    options = AlqontrolLayer.transpile_options_new
    unless optimization_level.nil?
      AlqontrolLayer.transpile_options_set_optimization_level(options, optimization_level)
    end
    AlqontrolLayer.transpile_options_set_initial_layout(options, initial_layout.to_a) unless initial_layout.nil?
    unless should_reset_qubits.nil?
      AlqontrolLayer.transpile_options_set_should_reset_qubits(options, should_reset_qubits)
    end

    fitted = use_copy(circuit) { |handle| AlqontrolLayer.transpile(handle, target.handle, options) }
    FittedCircuit.new(
      circuit: QuantumCircuit.wrap(AlqontrolLayer.fitted_circuit_get_circuit(fitted)),
      initial_layout: AlqontrolLayer.fitted_circuit_get_initial_layout(fitted),
      final_layout: AlqontrolLayer.fitted_circuit_get_final_layout(fitted)
    )
  end
end
