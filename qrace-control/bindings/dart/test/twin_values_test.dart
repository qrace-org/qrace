// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

import 'dart:convert';

import 'package:qrace_control/qrace_control.dart';

import 'utils/checks.dart';
import 'utils/two_qubits.dart';

Future<void> main() async {
  await test('A chip and a wiring of values are what their JSON says', () async {
    final chip = jsonDecode(_makeChip().toJson()) as Map;
    final json = _makeWiring().toJson();
    final wiring = jsonDecode(json) as Map;

    expect((chip['transmons'] as Map).keys.join(' ') == 'q0 q1');
    expect(((chip['transmons'] as Map)['q0'] as Map)['frequency'] == 4.8e9);
    expect((chip['couplers'] as Map).keys.join() == 'c01');
    expect(((wiring['biases'] as Map)['c01'] as Map)['component'] == 'spi');
    expect(Wiring.fromJson(json).toJson() == json);
    final error = await getThrown<ControlException>(() => Wiring(drives: {}, feedlines: [], synq: ['a']));
    expect(error.kind == ErrorKind.invalidInput, error);
  });

  await test('A program runs on a twin of values', () async {
    final instructions = await compileTwoQubits(one, repetitions: 5);
    final twin = await Twin.start(_makeChip(), _makeWiring(), seed: 7);
    final cluster = await Cluster.connect(twin.clusterAddress);

    final results = await cluster.run(instructions);

    expect(twin.rackAddresses.keys.join() == 'spi');
    expect(results['c']!.repetitions == 5);
    await cluster.close();
    await twin.stop();
  });

  await test('A twin of two clusters listens on each', () async {
    final plain = jsonDecode(Wiring.fromFile(getPath('wiring.toml')).toJson()) as Map<String, Object?>;
    for (final line in plain['feedlines'] as List) {
      ((line as Map)['source'] as Map)['component'] = 'readout';
      (line['sink'] as Map)['component'] = 'readout';
    }
    plain['synq'] = ['cluster', 'readout'];
    final wiring = Wiring.fromJson(jsonEncode(plain));
    final chip = Chip.fromFile(getPath('chip.toml'));

    final twin = await Twin.start(chip, wiring, otherClusters: {'readout': const OtherCluster()});

    expect(twin.otherClusterAddresses.keys.join() == 'readout');
    final drive = await Cluster.connect(twin.clusterAddress);
    final readout = await Cluster.connect(twin.otherClusterAddresses['readout']!);
    expect(!(await drive.getModules()).containsKey(4));
    expect((await readout.getModules()).containsKey(4));
    await drive.close();
    await readout.close();
    await twin.stop();
  });
}

Chip _makeChip() {
  const transmon = (anharmonicity: -230e6, rabi: 25e6, t1: 60e-6, t2: 50e-6);
  Transmon make(double frequency) => Transmon(
    frequency: frequency,
    anharmonicity: transmon.anharmonicity,
    rabiFrequency: transmon.rabi,
    t1: transmon.t1,
    t2: transmon.t2,
  );
  Resonator read(double frequency) => Resonator(
    frequency: frequency,
    bareFrequency: frequency + 2e6,
    dispersiveShift: -1e6,
    criticalAmplitude: 0.5,
    internalQuality: 1e6,
    couplingQuality: 2e4,
  );
  return Chip(
    transmons: {'q0': make(4.8e9), 'q1': make(4.5e9)},
    resonators: {'q0': read(6.5e9), 'q1': read(6.7e9)},
    couplers: {
      'c01': const Coupler(
        transmons: ['q0', 'q1'],
        maxFrequency: 7e9,
        anharmonicity: -100e6,
        couplings: [80e6, 80e6],
        fluxPerAmplitude: 0.25,
        t1: 20e-6,
        t2: 20e-6,
        fluxOffset: 0.2,
        fluxPerCurrent: 20,
      ),
    },
    noiseSeed: 7,
  );
}

Wiring _makeWiring() {
  const readout = Connector(component: 'cluster', slot: 4, index: 0);
  return Wiring(
    drives: {
      'q0': const Connector(component: 'cluster', slot: 2, index: 0),
      'q1': const Connector(component: 'cluster', slot: 2, index: 1),
    },
    feedlines: [
      const Feedline(
        transmons: ['q0', 'q1'],
        source: Connector(component: 'cluster', slot: 4, index: 0, gain: -20),
        sink: readout,
        delay: 100,
        noise: 1e-3,
      ),
    ],
    fluxes: {'c01': const FluxLine(port: Connector(component: 'cluster', slot: 6, index: 0))},
    biases: {'c01': const BiasLine(component: 'spi', module: 4, dac: 1)},
  );
}
