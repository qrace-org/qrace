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

require 'minitest/autorun'
require 'qrace'
require 'qrace/control'

# A circuit gives the same counts simulated and on qrace-control's twin of a chip.
class TwinTest < Minitest::Test
  SHOTS = 500
  # The most shots that may differ: the gates and the readout are as good as a chip's.
  MAX_DIFFERENCE = SHOTS / 10
  FOLDER = File.expand_path('../../../examples/twin', __dir__)

  {
    'bell pair' => 'h q[0]; cx q[0], q[1]; c = measure q;',
    'bell pair on the x axis' => 'h q[0]; cx q[0], q[1]; h q; c = measure q;',
    'search' => 'h q; x q[0]; cz q[0], q[1]; x q[0]; h q; x q; cz q[0], q[1]; x q; h q; c = measure q;',
    'gate on a measured bit' => 'h q[0]; c[0] = measure q[0]; if (c[0]) { x q[1]; } c[1] = measure q[1];',
  }.each do |name, statements|
    define_method("test_a_#{name.tr(' ', '_')}_is_counted_as_it_is_simulated") do
      program = "include \"stdgates.inc\"; qubit[2] q; bit[2] c; #{statements}"
      circuit = Qrace::QuantumCircuit.from_qasm(program)

      simulated = Qrace.simulate(circuit, shots: SHOTS, seed: 1).get_counts
      measured = run_on_twin(circuit)

      assert_operator count_differing_shots(simulated, measured), :<=, MAX_DIFFERENCE
    end
  end

  private

  # Fits a circuit to the chip, runs it there, and counts what it measured.
  def run_on_twin(circuit)
    target = Qrace::Target.from_device_config(File.read("#{FOLDER}/device.json"))
    fitted = Qrace.transpile(circuit, target).circuit

    device = Qrace::Control::DeviceConfig.from_file("#{FOLDER}/device.json")
    hardware = Qrace::Control::HardwareConfig.from_file("#{FOLDER}/hardware.json")
    compiled = Qrace::Control.compile(fitted.to_qasm, device: device, hardware: hardware, repetitions: SHOTS)

    results = connect_to_twin { |cluster| cluster.run(compiled.clusters['cluster']) }
    Qrace.get_counts_of_shots(fitted, results.transform_values { |result| result.values.bits })
  end

  def connect_to_twin(&)
    chip = Qrace::Control::Chip.from_file("#{FOLDER}/chip.toml")
    wiring = Qrace::Control::Wiring.from_file("#{FOLDER}/wiring.toml")
    Qrace::Control::Twin.start(chip, wiring, seed: 7) { |twin| Qrace::Control::Cluster.connect(twin.cluster_address, &) }
  end

  # Counts the shots of one run that would need another value for its counts to be the other's.
  def count_differing_shots(counts, others)
    counts.sum { |bits, count| [count - others.fetch(bits, 0), 0].max }
  end
end
