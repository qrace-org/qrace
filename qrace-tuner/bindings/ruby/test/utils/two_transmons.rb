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
require 'qrace/tuner'

# The test chip, whose folder the tests run in.
module TwoTransmons
  # A dataset that was recorded on a real chip.
  RECORDED = File.expand_path('../../data/resonator_spectroscopy/20240904-151511-375')

  # Opens a session on a twin of the chip, until the block is done, and gives the block both.
  def self.open_session(qubits: ['q06'], **options)
    chip = Qrace::Control::Chip.from_file('chip.toml')
    wiring = Qrace::Control::Wiring.from_file('wiring.toml')
    Qrace::Control::Twin.start(chip, wiring, cluster: 'cluster0') do |twin|
      # What a test says of the twin, as the port of its rack, is known once it runs.
      options = options.transform_values { |value| value.is_a?(Proc) ? value.call(twin) : value }
      open_on(twin.cluster_address, qubits: qubits, **options) { |session| yield session, twin }
    end
  end

  # Opens a session on a cluster at an address.
  def self.open_on(address, qubits: ['q06'], **options, &)
    Qrace::Tuner::Session.open(
      qubits: qubits,
      device_config: Qrace::Tuner::DeviceConfig.from_file('device_config.toml'),
      node_config: Qrace::Tuner::NodeConfig.from_file('node_config.toml'),
      hardware_config: Qrace::Tuner::HardwareConfig.from_file('hardware.json'),
      clusters: { 'cluster0' => address },
      **options,
      &
    )
  end
end
