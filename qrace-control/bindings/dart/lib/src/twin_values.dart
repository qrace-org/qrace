// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

import 'generated/rfqontrol_twin/enums.dart';
import 'generated/rfqontrol_twin/structs.dart' as structs;

/// A transmon of a chip: frequencies in hertz, times in seconds.
final class Transmon {
  const Transmon({
    required this.frequency,
    required this.anharmonicity,
    required this.rabiFrequency,
    required this.t1,
    required this.t2,
    this.phaseDirection = PhaseDirection.behind,
    this.residualPopulation = 0,
    this.frequencyDrift = 0,
  });

  final double frequency;
  final double anharmonicity;
  final double rabiFrequency;
  final double t1;
  final double t2;
  final PhaseDirection phaseDirection;
  final double residualPopulation;
  final double frequencyDrift;
}

/// The readout resonator of a transmon.
final class Resonator {
  const Resonator({
    required this.frequency,
    required this.dispersiveShift,
    required this.bareFrequency,
    required this.criticalAmplitude,
    required this.internalQuality,
    required this.couplingQuality,
  });

  final double frequency;
  final double dispersiveShift;
  final double bareFrequency;
  final double criticalAmplitude;
  final double internalQuality;
  final double couplingQuality;
}

/// A flux-tunable coupler of two [transmons].
final class Coupler {
  const Coupler({
    required this.transmons,
    required this.maxFrequency,
    required this.anharmonicity,
    required this.couplings,
    required this.fluxPerAmplitude,
    this.asymmetry = 0,
    this.directCoupling = 0,
    this.t1,
    this.t2,
    this.fluxOffset = 0,
    this.fluxPerCurrent = 0,
  });

  final List<String> transmons;
  final double maxFrequency;
  final double anharmonicity;
  final List<double> couplings;
  final double fluxPerAmplitude;
  final double asymmetry;
  final double directCoupling;
  final double? t1;
  final double? t2;
  final double fluxOffset;
  final double fluxPerCurrent;
}

/// An RF output or input of a module of the cluster [component], and the gain of its cable, in dB.
final class Connector {
  const Connector({required this.component, required this.slot, required this.index, this.gain = 0});

  final String component;
  final int slot;
  final int index;
  final double gain;
}

/// The line that the resonators of some transmons hang on, from the output [source] to the input [sink].
final class Feedline {
  const Feedline({
    required this.transmons,
    required this.source,
    required this.sink,
    this.noise = 0,
    this.delay = 0,
  });

  final List<String> transmons;
  final Connector source;
  final Connector sink;
  final double noise;
  final int delay;
}

/// The flux line of a coupler, on the output [port].
final class FluxLine {
  const FluxLine({required this.port, this.mixerFrequency});

  final Connector port;
  final double? mixerFrequency;
}

/// The DC bias of a coupler: the output [dac] of the module at [module] of an SPI rack.
final class BiasLine {
  const BiasLine({required this.component, required this.module, required this.dac, this.resistance});

  final String component;
  final int module;
  final int dac;
  final double? resistance;
}

/// What the drive line of the transmon [line] plays that also reaches [transmon].
final class Crosstalk {
  const Crosstalk({required this.line, required this.transmon, required this.gain, this.phase = 0});

  final String line;
  final String transmon;
  final double gain;
  final double phase;
}

/// A further cluster of a twin: the port it listens on, or a free one, and its modules by slot.
final class OtherCluster {
  const OtherCluster({this.port = 0, this.modules = const {}});

  final int port;
  final Map<int, ModuleType> modules;
}

/// Makes what the library takes for the values of a chip.
structs.ChipValues makeChipValues(
  Map<String, Transmon> transmons,
  Map<String, Resonator> resonators,
  Map<String, Coupler> couplers, {
  required bool staticZz,
  int? noiseSeed,
  int? fluxPhaseBins,
}) {
  return structs.ChipValues(
    transmons: [
      for (final MapEntry(key: name, value: transmon) in transmons.entries)
        structs.Transmon(
          name: name,
          frequency: transmon.frequency,
          anharmonicity: transmon.anharmonicity,
          rabiFrequency: transmon.rabiFrequency,
          t1: transmon.t1,
          t2: transmon.t2,
          phaseDirection: transmon.phaseDirection,
          residualPopulation: transmon.residualPopulation,
          frequencyDrift: transmon.frequencyDrift,
        ),
    ],
    resonators: [
      for (final MapEntry(key: name, value: resonator) in resonators.entries)
        structs.Resonator(
          name: name,
          frequency: resonator.frequency,
          dispersiveShift: resonator.dispersiveShift,
          bareFrequency: resonator.bareFrequency,
          criticalAmplitude: resonator.criticalAmplitude,
          internalQuality: resonator.internalQuality,
          couplingQuality: resonator.couplingQuality,
        ),
    ],
    couplers: [
      for (final MapEntry(key: name, value: coupler) in couplers.entries)
        structs.Coupler(
          name: name,
          transmons: coupler.transmons,
          maxFrequency: coupler.maxFrequency,
          asymmetry: coupler.asymmetry,
          anharmonicity: coupler.anharmonicity,
          couplings: coupler.couplings,
          directCoupling: coupler.directCoupling,
          t1: coupler.t1,
          t2: coupler.t2,
          fluxOffset: coupler.fluxOffset,
          fluxPerCurrent: coupler.fluxPerCurrent,
          fluxPerAmplitude: coupler.fluxPerAmplitude,
        ),
    ],
    staticZz: staticZz,
    noiseSeed: noiseSeed,
    fluxPhaseBins: fluxPhaseBins,
  );
}

/// Makes what the library takes for the values of a wiring.
structs.WiringValues makeWiringValues(
  Map<String, Connector> drives,
  List<Feedline> feedlines,
  Map<String, FluxLine> fluxes,
  Map<String, BiasLine> biases,
  List<Crosstalk> crosstalk,
  List<String> synq,
) {
  return structs.WiringValues(
    drives: [
      for (final MapEntry(key: transmon, value: connector) in drives.entries)
        structs.Drive(transmon: transmon, connector: _makeConnector(connector)),
    ],
    feedlines: [
      for (final feedline in feedlines)
        structs.Feedline(
          transmons: feedline.transmons,
          source: _makeConnector(feedline.source),
          sink: _makeConnector(feedline.sink),
          noise: feedline.noise,
          delay: feedline.delay,
        ),
    ],
    fluxes: [
      for (final MapEntry(key: coupler, value: line) in fluxes.entries)
        structs.FluxLine(
          coupler: coupler,
          port: _makeConnector(line.port),
          mixerFrequency: line.mixerFrequency,
        ),
    ],
    biases: [
      for (final MapEntry(key: coupler, value: line) in biases.entries)
        structs.BiasLine(
          coupler: coupler,
          component: line.component,
          module: line.module,
          dac: line.dac,
          resistance: line.resistance,
        ),
    ],
    crosstalk: [
      for (final one in crosstalk)
        structs.Crosstalk(line: one.line, transmon: one.transmon, gain: one.gain, phase: one.phase),
    ],
    synq: synq,
  );
}

structs.Connector _makeConnector(Connector connector) => structs.Connector(
  component: connector.component,
  slot: connector.slot,
  index_: connector.index,
  gain: connector.gain,
);
