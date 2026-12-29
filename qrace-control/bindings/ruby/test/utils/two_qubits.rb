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
require 'qrace/control'
require 'utils/emulator'

# A chip of two transmons, with what goes with it.
module TwoQubits
  FOLDER = File.expand_path('../../../../crates/twin/twin/examples/data', __dir__)
  DEVICE = Qrace::Control::DeviceConfig.from_file("#{FOLDER}/device.json")
  HARDWARE = Qrace::Control::HardwareConfig.from_file("#{FOLDER}/hardware.json")

  # Puts a qubit in 1 and reads it.
  ONE = <<~QASM
    OPENQASM 3;
    include "stdgates.inc";
    qubit q;
    bit c;
    reset q;
    x q;
    c = measure q;
  QASM

  # Gives the path of a file of the example the chip is from.
  def self.get_path(file) = "#{FOLDER}/#{file}"

  # Compiles a program into the instructions of its only cluster.
  def self.compile(program, **options)
    Qrace::Control.compile(program, device: DEVICE, hardware: HARDWARE, **options).clusters.fetch('cluster')
  end

  # Starts a twin of the chip.
  def self.start_twin(**options, &)
    chip = Qrace::Control::Chip.from_file(get_path('chip.toml'))
    wiring = Qrace::Control::Wiring.from_file(get_path('wiring.toml'))
    Qrace::Control::Twin.start(chip, wiring, **options, &)
  end

  # Starts a twin, and connects to its cluster until the block is done.
  def self.connect(**options, &)
    start_twin(**options) { |twin| Qrace::Control::Cluster.connect(twin.cluster_address, &) }
  end

  # Runs a program on a twin of its own.
  def self.run(program, repetitions)
    instructions = compile(program, repetitions: repetitions)
    connect(seed: 7) { |cluster| cluster.run(instructions) }
  end
end
