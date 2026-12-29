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

# Tunes a qubit of a chip on qrace-control's twin, and prints what each node found. It is run in the folder of a test chip,
# crates/tuner/tests/chips/two_transmons.

require 'qrace/control'
require 'qrace/tuner'

# Prints what a node found of the qubit, or why it is not calibrated.
def print_run(run)
  run.fits.each_value do |fits|
    fits.each { |name, fit| puts "#{run.node}: #{name} = #{fit.value}" }
  end
  run.failures.each { |qubit, error| puts "#{run.node} failed for #{qubit}: #{error.message}" }
end

def tune_qubit(cluster_address)
  Qrace::Tuner::Session.open(
    qubits: ['q06'],
    device_config: Qrace::Tuner::DeviceConfig.from_file('device_config.toml'),
    node_config: Qrace::Tuner::NodeConfig.from_file('node_config.toml'),
    hardware_config: Qrace::Tuner::HardwareConfig.from_file('hardware.json'),
    clusters: { 'cluster0' => cluster_address }
  ) do |session|
    session.tune('rabi_oscillations') { |progress| print_run(progress.run) if progress.finished? }
    puts session.device_file
  end
end

chip = Qrace::Control::Chip.from_file('chip.toml')
wiring = Qrace::Control::Wiring.from_file('wiring.toml')
Qrace::Control::Twin.start(chip, wiring, cluster: 'cluster0') { |twin| tune_qubit(twin.cluster_address) }
