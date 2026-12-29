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

# Entangles two qubits of a chip that the twin plays, so that it needs no hardware. The files it reads are in
# crates/twin/twin/examples/data, and are looked for where it is run.

require 'qrace/control'

PROGRAM = <<~QASM
  include "stdgates.inc";
  qubit[2] q;
  bit[2] c;
  reset q;
  h q[0];
  cx q[0], q[1];
  c = measure q;
QASM

device = Qrace::Control::DeviceConfig.from_file('device.json')
hardware = Qrace::Control::HardwareConfig.from_file('hardware.json')
compiled = Qrace::Control.compile(PROGRAM, device: device, hardware: hardware, repetitions: 200)

chip = Qrace::Control::Chip.from_file('chip.toml')
wiring = Qrace::Control::Wiring.from_file('wiring.toml')
results = Qrace::Control::Twin.start(chip, wiring, seed: 7) do |twin|
  Qrace::Control::Cluster.connect(twin.cluster_address) do |cluster|
    cluster.run(compiled.clusters['cluster'])
  end
end

results.each do |bit, result|
  puts "#{bit} was 1 in #{result.values.bits.count(1)} of #{result.repetitions} runs"
end
