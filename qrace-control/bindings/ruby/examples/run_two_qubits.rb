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


# Sets the flux bias of each qubit on an SPI rack, then runs an OpenQASM 3 program on a cluster and counts what each
# bit measured.
#
#   ruby examples/run_two_qubits.rb ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...
#
# The arguments are the address of the cluster, the serial port of the rack, the address of its S4g module, the three
# files, such as the two_qubits ones of crates/interface/rust/examples/data, and a current in amperes for each DAC of
# the module from 0 up: the bias of the flux line of each qubit.

require 'qrace/control'

SHOTS = 1024
# A flux bias goes to its value at 10 mA a second, in steps of 0.1 mA.
RAMP = Qrace::Control::Ramp.new(rate: 10e-3, max_step: 0.1e-3)
USAGE = 'usage: run_two_qubits.rb ADDRESS PORT S4G PROGRAM DEVICE HARDWARE CURRENT...'

# Ramps each DAC of an S4g to its current. If one cannot be set, those before it are ramped back to what they were.
def set_biases(port, address, currents)
  Qrace::Control::SpiRack.connect(port) do |rack|
    rack.add_spi_module(address, :s4g)
    previous = []
    begin
      currents.each_with_index do |current, dac|
        rack.set_ramp(address, dac, RAMP)
        previous << rack.get_current(address, dac)
        rack.set_current(address, dac, current)
      end
    rescue Qrace::Control::Error
      previous.each_with_index { |current, dac| rack.set_current(address, dac, current) }
      raise
    end
    currents.length.times { |dac| puts "flux bias #{dac}: #{rack.get_current(address, dac)} A" }
  end
end

abort USAGE unless ARGV.length.between?(7, 10)
address, port, module_address, program_path, device_path, hardware_path, *currents = ARGV
module_address = Integer(module_address)
currents = currents.map { |current| Float(current) }

# Compile first: a program that cannot run changes no bias.
compiled = Qrace::Control.compile(
  File.read(program_path),
  device: Qrace::Control::DeviceConfig.from_file(device_path),
  hardware: Qrace::Control::HardwareConfig.from_file(hardware_path),
  repetitions: SHOTS
)
abort 'this example runs a program that uses exactly one cluster' unless compiled.clusters.length == 1
name, instructions = compiled.clusters.first

# Reach the cluster next: one that is not there changes no bias either.
Qrace::Control::Cluster.connect(address) do |cluster|
  set_biases(port, module_address, currents)
  puts "#{SHOTS} shots on #{name}"
  cluster.run(instructions).each do |label, result|
    next puts "#{label}: not a bit" unless result.protocol == :thresholded_iq_integration

    zeros = result.values.bits.count(0.0)
    ones = result.values.bits.count(1.0)
    puts "#{label}: #{zeros} zeros, #{ones} ones, #{result.values.bits.length - zeros - ones} not measured"
  end
end
