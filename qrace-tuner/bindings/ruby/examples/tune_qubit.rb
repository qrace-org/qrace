# This code is part of rfqontrol-tuner.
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

# Tunes a qubit of a chip on rfqontrol's twin, and prints what each node found. It is run in the folder of a test chip,
# crates/tuner/tests/chips/two_transmons.

require 'rfqontrol'
require 'rfqontrol_tuner'

# Prints what a node found of the qubit, or why it is not calibrated.
def print_run(run)
  run.fits.each_value do |fits|
    fits.each { |name, fit| puts "#{run.node}: #{name} = #{fit.value}" }
  end
  run.failures.each { |qubit, error| puts "#{run.node} failed for #{qubit}: #{error.message}" }
end

def tune_qubit(cluster_address)
  RfqontrolTuner::Session.open(
    qubits: ['q06'],
    device_config: RfqontrolTuner::DeviceConfig.from_file('device_config.toml'),
    node_config: RfqontrolTuner::NodeConfig.from_file('node_config.toml'),
    hardware_config: RfqontrolTuner::HardwareConfig.from_file('hardware.json'),
    clusters: { 'cluster0' => cluster_address }
  ) do |session|
    session.tune('rabi_oscillations') { |progress| print_run(progress.run) if progress.finished? }
    puts session.device_file
  end
end

chip = Rfqontrol::Chip.from_file('chip.toml')
wiring = Rfqontrol::Wiring.from_file('wiring.toml')
Rfqontrol::Twin.start(chip, wiring, cluster: 'cluster0') { |twin| tune_qubit(twin.cluster_address) }
