# This code is part of rfqontrol.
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


require 'open3'
require 'rbconfig'
require 'utils/two_qubits'

# The examples, run as a user runs them, on the emulator.
class ExamplesTest < Minitest::Test
  DATA = File.expand_path('../../../crates/interface/rust/examples/data', __dir__)

  def test_the_examples_that_use_a_cluster_run
    Emulator.start('qblox', '--port', '0', '--module', '2=qcm-rf', '--module', '4=qrm-rf') do |address|
      assert_match(/: \[/, run_example('run_schedule', address, "#{DATA}/gates.json", "#{DATA}/hardware_config.json",
                                       "#{DATA}/device_config.yaml"))
    end
    Emulator.start('qblox', '--port', '0') do |address|
      assert_match(/Sequencer 0 in slot 4: stopped/,
                   run_example('run_sequence', address, '4', '0', "#{DATA}/sequence.json"))
    end
  end

  def test_the_example_that_sets_a_rack_runs
    Emulator.start('spirack', '--module', '2=s4g') do |port|
      assert_match(/dac 0 of module 2: 0\.0 A -> 0\.001(5|4999)/,
                   run_example('set_spi_rack', port, '2', 'S4g', '0', '1.5e-3'))
    end
  end

  def test_the_example_that_uses_a_rack_and_a_cluster_runs
    cluster = ['qblox', '--port', '0', '--module', '2=qcm-rf', '--module', '4=qrm-rf', '--module', '6=qcm']
    Emulator.start('spirack', '--module', '2=s4g') do |port|
      Emulator.start(*cluster) do |address|
        files = %w[two_qubits.qasm two_qubits_device_config.json two_qubits_hardware_config.json]
        paths = files.map { |file| "#{DATA}/#{file}" }
        assert_match(/1024 shots/, run_example('run_two_qubits', address, port, '2', *paths, '1.5e-3'))
      end
    end
  end

  private

  def run_example(name, *arguments)
    path = File.expand_path("../examples/#{name}.rb", __dir__)
    output, status = Open3.capture2e(RbConfig.ruby, '-w', "-I#{File.expand_path('../lib', __dir__)}", path, *arguments)
    assert_predicate status, :success?, output
    output.force_encoding(Encoding::UTF_8)
  end
end
