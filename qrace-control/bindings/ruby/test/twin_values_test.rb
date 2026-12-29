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


require 'json'
require 'utils/two_qubits'

# A chip and a wiring made of values, and a twin of several clusters, mirroring tests/test_twin.py of the Python
# package.
class TwinValuesTest < Minitest::Test
  def test_a_chip_and_a_wiring_of_values_are_those_of_their_files
    chip = JSON.parse(make_chip.to_json)
    wiring = JSON.parse(make_wiring.to_json)

    assert_equal ['q0', 'q1'], chip['transmons'].keys
    assert_equal 4.8e9, chip['transmons']['q0']['frequency']
    assert_equal ['c01'], chip['couplers'].keys
    assert_equal 'spi', wiring['biases']['c01']['component']
    assert_equal wiring, JSON.parse(Qrace::Control::Wiring.from_json(JSON.generate(wiring)).to_json)
    error = assert_raises(Qrace::Control::Error) { Qrace::Control::Wiring.new(drives: {}, feedlines: [], synq: ['a']) }
    assert_equal :invalid_input, error.kind
    assert_raises(ArgumentError) { Qrace::Control::Chip.new(transmons: {}) }
  end

  def test_a_program_runs_on_a_twin_of_values
    instructions = TwoQubits.compile(TwoQubits::ONE, repetitions: 5)

    results = Qrace::Control::Twin.start(make_chip, make_wiring, seed: 7) do |twin|
      assert_equal ['spi'], twin.rack_addresses.keys
      Qrace::Control::Cluster.connect(twin.cluster_address) { |cluster| cluster.run(instructions) }
    end

    assert_equal 5, results['c'].repetitions
  end

  def test_a_twin_of_two_clusters_listens_on_each
    plain = JSON.parse(Qrace::Control::Wiring.from_file(TwoQubits.get_path('wiring.toml')).to_json)
    plain['feedlines'].each { |line| line['source']['component'] = line['sink']['component'] = 'readout' }
    wiring = Qrace::Control::Wiring.from_json(JSON.generate(plain.merge('synq' => %w[cluster readout])))
    chip = Qrace::Control::Chip.from_file(TwoQubits.get_path('chip.toml'))

    Qrace::Control::Twin.start(chip, wiring, other_clusters: { 'readout' => Qrace::Control::OtherCluster.new }) do |twin|
      assert_equal ['readout'], twin.other_cluster_addresses.keys
      Qrace::Control::Cluster.connect(twin.cluster_address) { |cluster| refute_includes cluster.modules.keys, 4 }
      Qrace::Control::Cluster.connect(twin.other_cluster_addresses['readout']) do |cluster|
        assert_includes cluster.modules.keys, 4
      end
    end
  end

  private

  def make_chip
    transmon = { anharmonicity: -230e6, rabi_frequency: 25e6, t1: 60e-6, t2: 50e-6 }
    resonator = { dispersive_shift: -1e6, critical_amplitude: 0.5, internal_quality: 1e6, coupling_quality: 2e4 }
    Qrace::Control::Chip.new(
      transmons: {
        'q0' => Qrace::Control::Transmon.new(frequency: 4.8e9, **transmon),
        'q1' => Qrace::Control::Transmon.new(frequency: 4.5e9, **transmon),
      },
      resonators: {
        'q0' => Qrace::Control::Resonator.new(frequency: 6.5e9, bare_frequency: 6.502e9, **resonator),
        'q1' => Qrace::Control::Resonator.new(frequency: 6.7e9, bare_frequency: 6.702e9, **resonator),
      },
      couplers: {
        'c01' => Qrace::Control::Coupler.new(
          transmons: %w[q0 q1], max_frequency: 7e9, anharmonicity: -100e6, couplings: [80e6, 80e6],
          flux_per_amplitude: 0.25, t1: 20e-6, t2: 20e-6, flux_offset: 0.2, flux_per_current: 20
        ),
      },
      noise_seed: 7
    )
  end

  def make_wiring
    readout = Qrace::Control::Connector.new(component: 'cluster', slot: 4, index: 0)
    Qrace::Control::Wiring.new(
      drives: {
        'q0' => Qrace::Control::Connector.new(component: 'cluster', slot: 2, index: 0),
        'q1' => Qrace::Control::Connector.new(component: 'cluster', slot: 2, index: 1),
      },
      feedlines: [
        Qrace::Control::Feedline.new(transmons: %w[q0 q1], source: readout.with(gain: -20), sink: readout, delay: 100,
                                noise: 1e-3),
      ],
      fluxes: { 'c01' => Qrace::Control::FluxLine.new(port: Qrace::Control::Connector.new(component: 'cluster', slot: 6,
                                                                                index: 0)) },
      biases: { 'c01' => Qrace::Control::BiasLine.new(component: 'spi', module: 4, dac: 1) }
    )
  end
end
