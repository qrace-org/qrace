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


# Sets a current or a voltage on an SPI rack and reads it back.
#
#   ruby examples/set_spi_rack.rb PORT ADDRESS S4g|D5a DAC VALUE
#
# The arguments are the serial port, the address of the module, its type, the DAC and the value: amperes for an S4g,
# volts for a D5a.

require 'qrace/control'

usage = 'usage: set_spi_rack.rb PORT ADDRESS S4g|D5a DAC VALUE'
module_type = { 'S4g' => :s4g, 'D5a' => :d5a }[ARGV[2]]
abort usage unless ARGV.length == 5 && module_type
port = ARGV[0]
address = Integer(ARGV[1])
dac = Integer(ARGV[3])
value = Float(ARGV[4])

Qrace::Control::SpiRack.connect(port) do |rack|
  puts "firmware #{rack.get_firmware_version}, #{rack.get_temperature} °C"
  rack.add_spi_module(address, module_type)
  unit = module_type == :s4g ? 'A' : 'V'
  get = module_type == :s4g ? :get_current : :get_voltage
  set = module_type == :s4g ? :set_current : :set_voltage
  puts "span #{rack.get_span(address, dac)}, in steps of #{rack.get_stepsize(address, dac)} #{unit}"
  before = rack.public_send(get, address, dac)
  rack.public_send(set, address, dac, value)
  puts "dac #{dac} of module #{address}: #{before} #{unit} -> #{rack.public_send(get, address, dac)} #{unit}"
end
