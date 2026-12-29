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
//
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

import 'dart:ffi';

import 'enums.dart';
import 'native.dart' as native;
import 'runtime.dart';

/// Where a twin's instruments listen, which a program connects to as to real instruments.
final class Addresses {
  const Addresses({
    this.cluster,
    this.racks = const [],
    this.otherClusters = const [],
  });

  /// The cluster's, as `HOST:PORT`.
  final String? cluster;
  /// `rack_count` racks, in the order of their names.
  final List<Rack> racks;
  /// `other_cluster_count` further clusters, in the order of their names.
  final List<ClusterAddress> otherClusters;

  static Addresses read(native.Addresses source) {
    return Addresses(
      cluster: readText(source.cluster),
      racks: readArray(source.racks, source.rackCount, (index) => Rack.read((source.racks + index).ref)),
      otherClusters: readArray(source.otherClusters, source.otherClusterCount, (index) => ClusterAddress.read((source.otherClusters + index).ref)),
    );
  }
}

/// A coupler's DC bias: an output of a module of an SPI rack.
final class BiasLine {
  const BiasLine({
    this.coupler,
    this.component,
    this.module = 0,
    this.dac = 0,
    this.resistance,
  });

  final String? coupler;
  /// The name of the rack.
  final String? component;
  /// The module's address in the rack, from 1 to 15.
  final int module;
  /// The output's index on the module.
  final int dac;
  /// The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
  final double? resistance;

  void copyTo(native.BiasLine target, Arena arena) {
    target.coupler = arena.copyText(this.coupler);
    target.component = arena.copyText(this.component);
    target.module = checkRange(this.module, 0, 0xFF, 'module');
    target.dac = checkRange(this.dac, 0, 0xFF, 'dac');
    target.resistance = arena.copyDoubles([?this.resistance]);
  }

  static Pointer<native.BiasLine> copyAll(List<BiasLine> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.BiasLine>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static BiasLine read(native.BiasLine source) {
    return BiasLine(
      coupler: readText(source.coupler),
      component: readText(source.component),
      module: source.module,
      dac: source.dac,
      resistance: source.resistance == nullptr ? null : source.resistance[0],
    );
  }
}

/// A chip: each array holds its count of values, and is null if that is 0. A number that may be
/// left out is null if it is.
final class ChipValues {
  const ChipValues({
    this.transmons = const [],
    this.resonators = const [],
    this.couplers = const [],
    this.staticZz,
    this.noiseSeed,
    this.fluxPhaseBins,
  });

  final List<Transmon> transmons;
  final List<Resonator> resonators;
  final List<Coupler> couplers;
  /// Whether two driven transmons pick up the static ZZ of the parked coupler between them;
  /// true if null.
  final bool? staticZz;
  /// What seeds the noise; fresh for each twin if null.
  final int? noiseSeed;
  /// How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
  final int? fluxPhaseBins;

  void copyTo(native.ChipValues target, Arena arena) {
    target.transmons = Transmon.copyAll(this.transmons, arena);
    target.transmonCount = getLength('transmon_count', [this.transmons.length]);
    target.resonators = Resonator.copyAll(this.resonators, arena);
    target.resonatorCount = getLength('resonator_count', [this.resonators.length]);
    target.couplers = Coupler.copyAll(this.couplers, arena);
    target.couplerCount = getLength('coupler_count', [this.couplers.length]);
    target.staticZz = arena.copyBools([?this.staticZz]);
    target.noiseSeed = arena.copyUint64s([?this.noiseSeed]);
    target.fluxPhaseBins = arena.copyUint32s([?this.fluxPhaseBins], 'flux_phase_bins');
  }

  static Pointer<native.ChipValues> copyAll(List<ChipValues> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.ChipValues>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static ChipValues read(native.ChipValues source) {
    return ChipValues(
      transmons: readArray(source.transmons, source.transmonCount, (index) => Transmon.read((source.transmons + index).ref)),
      resonators: readArray(source.resonators, source.resonatorCount, (index) => Resonator.read((source.resonators + index).ref)),
      couplers: readArray(source.couplers, source.couplerCount, (index) => Coupler.read((source.couplers + index).ref)),
      staticZz: source.staticZz == nullptr ? null : source.staticZz[0],
      noiseSeed: source.noiseSeed == nullptr ? null : source.noiseSeed[0],
      fluxPhaseBins: source.fluxPhaseBins == nullptr ? null : source.fluxPhaseBins[0],
    );
  }
}

/// A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
final class Cluster {
  const Cluster({
    this.name,
    this.port = 0,
    this.modules = const [],
  });

  /// The name the wiring gives it.
  final String? name;
  /// Its local port; 0 picks a free one.
  final int port;
  /// `module_count` modules, as those of `QraceTwinOptions`.
  final List<Module> modules;

  void copyTo(native.Cluster target, Arena arena) {
    target.name = arena.copyText(this.name);
    target.port = checkRange(this.port, 0, 0xFFFF, 'port');
    target.modules = Module.copyAll(this.modules, arena);
    target.moduleCount = getLength('module_count', [this.modules.length]);
  }

  static Pointer<native.Cluster> copyAll(List<Cluster> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Cluster>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// Where a further cluster of a twin of several listens.
final class ClusterAddress {
  const ClusterAddress({
    this.name,
    this.address,
  });

  final String? name;
  /// `HOST:PORT`.
  final String? address;

  static ClusterAddress read(native.ClusterAddress source) {
    return ClusterAddress(
      name: readText(source.name),
      address: readText(source.address),
    );
  }
}

/// An RF output or input of a module of a cluster, and the gain of the cable on it.
final class Connector {
  const Connector({
    this.component,
    this.slot = 0,
    this.index_ = 0,
    this.gain = 0,
  });

  /// The name of the cluster.
  final String? component;
  /// The module's slot, from 1.
  final int slot;
  final int index_;
  /// In dB, attenuators and amplifiers together.
  final double gain;

  void copyTo(native.Connector target, Arena arena) {
    target.component = arena.copyText(this.component);
    target.slot = checkRange(this.slot, 0, 0xFFFFFFFF, 'slot');
    target.index_ = checkRange(this.index_, 0, 0xFFFFFFFF, 'index');
    target.gain = this.gain;
  }

  static Pointer<native.Connector> copyAll(List<Connector> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Connector>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Connector read(native.Connector source) {
    return Connector(
      component: readText(source.component),
      slot: source.slot,
      index_: source.index_,
      gain: source.gain,
    );
  }
}

/// A flux-tunable coupler, by its name. A number that may be left out is null if it is.
final class Coupler {
  const Coupler({
    this.name,
    this.transmons = const [null, null],
    this.maxFrequency = 0,
    this.asymmetry = 0,
    this.anharmonicity = 0,
    this.couplings = const [0, 0],
    this.directCoupling = 0,
    this.t1,
    this.t2,
    this.fluxOffset = 0,
    this.fluxPerCurrent = 0,
    this.fluxPerAmplitude = 0,
  });

  final String? name;
  /// The names of the transmons it couples.
  final List<String?> transmons;
  /// Of its transition from |0> to |1> at zero flux, in Hz.
  final double maxFrequency;
  /// The part of its Josephson energy left at half a flux quantum, from 0 to 1.
  final double asymmetry;
  /// In Hz; below 0.
  final double anharmonicity;
  /// Its exchange coupling to each of its transmons, in their order, in Hz.
  final List<double> couplings;
  /// The exchange coupling between its transmons themselves, in Hz.
  final double directCoupling;
  /// Its relaxation time, in seconds; null if it does not decay.
  final double? t1;
  /// Its dephasing time, in seconds; given with `t1`.
  final double? t2;
  /// Its flux, in flux quanta, without a current or a pulse.
  final double fluxOffset;
  /// The flux, in flux quanta, of an ampere of DC current.
  final double fluxPerCurrent;
  /// The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
  final double fluxPerAmplitude;

  void copyTo(native.Coupler target, Arena arena) {
    target.name = arena.copyText(this.name);
    checkFits(this.transmons.length, 2, 'transmons', isWhole: true);
    for (final (index, item) in this.transmons.indexed) {
      target.transmons[index] = arena.copyText(item);
    }
    target.maxFrequency = this.maxFrequency;
    target.asymmetry = this.asymmetry;
    target.anharmonicity = this.anharmonicity;
    checkFits(this.couplings.length, 2, 'couplings', isWhole: true);
    for (final (index, item) in this.couplings.indexed) {
      target.couplings[index] = item;
    }
    target.directCoupling = this.directCoupling;
    target.t1 = arena.copyDoubles([?this.t1]);
    target.t2 = arena.copyDoubles([?this.t2]);
    target.fluxOffset = this.fluxOffset;
    target.fluxPerCurrent = this.fluxPerCurrent;
    target.fluxPerAmplitude = this.fluxPerAmplitude;
  }

  static Pointer<native.Coupler> copyAll(List<Coupler> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Coupler>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Coupler read(native.Coupler source) {
    return Coupler(
      name: readText(source.name),
      transmons: List.generate(2, (index) => readText(source.transmons[index])),
      maxFrequency: source.maxFrequency,
      asymmetry: source.asymmetry,
      anharmonicity: source.anharmonicity,
      couplings: List.generate(2, (index) => source.couplings[index]),
      directCoupling: source.directCoupling,
      t1: source.t1 == nullptr ? null : source.t1[0],
      t2: source.t2 == nullptr ? null : source.t2[0],
      fluxOffset: source.fluxOffset,
      fluxPerCurrent: source.fluxPerCurrent,
      fluxPerAmplitude: source.fluxPerAmplitude,
    );
  }
}

/// What a transmon's drive line plays that also reaches another transmon.
final class Crosstalk {
  const Crosstalk({
    this.line,
    this.transmon,
    this.gain = 0,
    this.phase = 0,
  });

  /// The transmon whose drive line it is.
  final String? line;
  /// The transmon it also reaches.
  final String? transmon;
  /// Its amplitude at that transmon, against the line's at its own.
  final double gain;
  /// How far its carrier is ahead there of the line's at its own, in degrees.
  final double phase;

  void copyTo(native.Crosstalk target, Arena arena) {
    target.line = arena.copyText(this.line);
    target.transmon = arena.copyText(this.transmon);
    target.gain = this.gain;
    target.phase = this.phase;
  }

  static Pointer<native.Crosstalk> copyAll(List<Crosstalk> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Crosstalk>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Crosstalk read(native.Crosstalk source) {
    return Crosstalk(
      line: readText(source.line),
      transmon: readText(source.transmon),
      gain: source.gain,
      phase: source.phase,
    );
  }
}

/// The drive line of a transmon.
final class Drive {
  const Drive({
    this.transmon,
    this.connector = const Connector(),
  });

  final String? transmon;
  final Connector connector;

  void copyTo(native.Drive target, Arena arena) {
    target.transmon = arena.copyText(this.transmon);
    this.connector.copyTo(target.connector, arena);
  }

  static Pointer<native.Drive> copyAll(List<Drive> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Drive>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Drive read(native.Drive source) {
    return Drive(
      transmon: readText(source.transmon),
      connector: Connector.read(source.connector),
    );
  }
}

/// A readout feedline: the resonators hanging on it, and where it meets the cluster.
final class Feedline {
  const Feedline({
    this.transmons = const [],
    this.source = const Connector(),
    this.sink = const Connector(),
    this.noise = 0,
    this.delay = 0,
  });

  /// The names of the `transmon_count` transmons whose resonators hang on it.
  final List<String?> transmons;
  /// The output that drives it.
  final Connector source;
  /// The input it reaches.
  final Connector sink;
  /// The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale
  /// units.
  final double noise;
  /// The time of flight from its output to its input, in ns.
  final int delay;

  void copyTo(native.Feedline target, Arena arena) {
    target.transmons = arena.copyTexts(this.transmons);
    target.transmonCount = getLength('transmon_count', [this.transmons.length]);
    this.source.copyTo(target.source, arena);
    this.sink.copyTo(target.sink, arena);
    target.noise = this.noise;
    target.delay = this.delay;
  }

  static Pointer<native.Feedline> copyAll(List<Feedline> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Feedline>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Feedline read(native.Feedline source) {
    return Feedline(
      transmons: readArray(source.transmons, source.transmonCount, (index) => readText(source.transmons[index])),
      source: Connector.read(source.source),
      sink: Connector.read(source.sink),
      noise: source.noise,
      delay: source.delay,
    );
  }
}

/// A coupler's flux line.
final class FluxLine {
  const FluxLine({
    this.coupler,
    this.port = const Connector(),
    this.mixerFrequency,
  });

  final String? coupler;
  final Connector port;
  /// The frequency of the local oscillator that mixes an RF output down, in Hz; null for a
  /// baseband output.
  final double? mixerFrequency;

  void copyTo(native.FluxLine target, Arena arena) {
    target.coupler = arena.copyText(this.coupler);
    this.port.copyTo(target.port, arena);
    target.mixerFrequency = arena.copyDoubles([?this.mixerFrequency]);
  }

  static Pointer<native.FluxLine> copyAll(List<FluxLine> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.FluxLine>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static FluxLine read(native.FluxLine source) {
    return FluxLine(
      coupler: readText(source.coupler),
      port: Connector.read(source.port),
      mixerFrequency: source.mixerFrequency == nullptr ? null : source.mixerFrequency[0],
    );
  }
}

/// A module of a twin's cluster, in a slot.
final class Module {
  const Module({
    this.slot = 0,
    this.moduleType = ModuleType.qcm,
  });

  final int slot;
  final ModuleType moduleType;

  void copyTo(native.Module target, Arena arena) {
    target.slot = checkRange(this.slot, 0, 0xFFFFFFFF, 'slot');
    target.moduleType = this.moduleType.value;
  }

  static Pointer<native.Module> copyAll(List<Module> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Module>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// How a twin is started. Zeros and nulls are the defaults.
final class Options {
  const Options({
    this.cluster,
    this.port = 0,
    this.seed,
    this.modules = const [],
    this.idn,
    this.otherClusters = const [],
  });

  /// The name the wiring gives the cluster; `cluster` if null.
  final String? cluster;
  /// The cluster's local port; 0 picks a free one.
  final int port;
  /// What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
  final int? seed;
  /// `module_count` modules, each in a slot the wiring would give another module. Each other
  /// slot the wiring names gets the module it needs.
  final List<Module> modules;
  /// The answer to `*IDN?`; that of a cluster if null.
  final String? idn;
  /// `other_cluster_count` further clusters, besides `cluster`; none if 0.
  final List<Cluster> otherClusters;

  void copyTo(native.Options target, Arena arena) {
    target.cluster = arena.copyText(this.cluster);
    target.port = checkRange(this.port, 0, 0xFFFF, 'port');
    target.seed = arena.copyUint64s([?this.seed]);
    target.modules = Module.copyAll(this.modules, arena);
    target.moduleCount = getLength('module_count', [this.modules.length]);
    target.idn = arena.copyText(this.idn);
    target.otherClusters = Cluster.copyAll(this.otherClusters, arena);
    target.otherClusterCount = getLength('other_cluster_count', [this.otherClusters.length]);
  }

  static Pointer<native.Options> copyAll(List<Options> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Options>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// Where an SPI rack of a twin listens.
final class Rack {
  const Rack({
    this.name,
    this.address,
  });

  final String? name;
  /// `socket://HOST:PORT`.
  final String? address;

  static Rack read(native.Rack source) {
    return Rack(
      name: readText(source.name),
      address: readText(source.address),
    );
  }
}

/// A transmon's readout resonator, by the name of its transmon.
final class Resonator {
  const Resonator({
    this.name,
    this.frequency = 0,
    this.dispersiveShift = 0,
    this.bareFrequency = 0,
    this.criticalAmplitude = 0,
    this.internalQuality = 0,
    this.couplingQuality = 0,
  });

  final String? name;
  /// Of its dip with its transmon in |0>, at a weak readout, in Hz.
  final double frequency;
  /// The shift of its dip, in Hz, with its transmon in |1>; not 0.
  final double dispersiveShift;
  /// Of its dip at a readout too strong for the transmon to shift it, in Hz.
  final double bareFrequency;
  /// The amplitude at the chip at which its dip is half way to its bare frequency.
  final double criticalAmplitude;
  final double internalQuality;
  final double couplingQuality;

  void copyTo(native.Resonator target, Arena arena) {
    target.name = arena.copyText(this.name);
    target.frequency = this.frequency;
    target.dispersiveShift = this.dispersiveShift;
    target.bareFrequency = this.bareFrequency;
    target.criticalAmplitude = this.criticalAmplitude;
    target.internalQuality = this.internalQuality;
    target.couplingQuality = this.couplingQuality;
  }

  static Pointer<native.Resonator> copyAll(List<Resonator> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Resonator>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Resonator read(native.Resonator source) {
    return Resonator(
      name: readText(source.name),
      frequency: source.frequency,
      dispersiveShift: source.dispersiveShift,
      bareFrequency: source.bareFrequency,
      criticalAmplitude: source.criticalAmplitude,
      internalQuality: source.internalQuality,
      couplingQuality: source.couplingQuality,
    );
  }
}

/// A fixed-frequency transmon of a chip, by its name.
final class Transmon {
  const Transmon({
    this.name,
    this.frequency = 0,
    this.anharmonicity = 0,
    this.rabiFrequency = 0,
    this.t1 = 0,
    this.t2 = 0,
    this.phaseDirection = PhaseDirection.behind,
    this.residualPopulation = 0,
    this.frequencyDrift = 0,
  });

  final String? name;
  /// Of the transition from |0> to |1>, in Hz.
  final double frequency;
  /// The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
  final double anharmonicity;
  /// The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
  final double rabiFrequency;
  /// The relaxation time, in seconds.
  final double t1;
  /// The dephasing time, in seconds: at most twice `t1`.
  final double t2;
  final PhaseDirection phaseDirection;
  /// The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5.
  final double residualPopulation;
  /// How far its frequency wanders, in Hz over the square root of a second the chip plays.
  final double frequencyDrift;

  void copyTo(native.Transmon target, Arena arena) {
    target.name = arena.copyText(this.name);
    target.frequency = this.frequency;
    target.anharmonicity = this.anharmonicity;
    target.rabiFrequency = this.rabiFrequency;
    target.t1 = this.t1;
    target.t2 = this.t2;
    target.phaseDirection = this.phaseDirection.value;
    target.residualPopulation = this.residualPopulation;
    target.frequencyDrift = this.frequencyDrift;
  }

  static Pointer<native.Transmon> copyAll(List<Transmon> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Transmon>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Transmon read(native.Transmon source) {
    return Transmon(
      name: readText(source.name),
      frequency: source.frequency,
      anharmonicity: source.anharmonicity,
      rabiFrequency: source.rabiFrequency,
      t1: source.t1,
      t2: source.t2,
      phaseDirection: PhaseDirection.read(source.phaseDirection),
      residualPopulation: source.residualPopulation,
      frequencyDrift: source.frequencyDrift,
    );
  }
}

/// A wiring: each array holds its count of values, and is null if that is 0.
final class WiringValues {
  const WiringValues({
    this.drives = const [],
    this.feedlines = const [],
    this.fluxes = const [],
    this.biases = const [],
    this.crosstalk = const [],
    this.synq = const [],
  });

  final List<Drive> drives;
  final List<Feedline> feedlines;
  final List<FluxLine> fluxes;
  final List<BiasLine> biases;
  final List<Crosstalk> crosstalk;
  /// The names of the clusters that SYNQ joins, which share their reference.
  final List<String?> synq;

  void copyTo(native.WiringValues target, Arena arena) {
    target.drives = Drive.copyAll(this.drives, arena);
    target.driveCount = getLength('drive_count', [this.drives.length]);
    target.feedlines = Feedline.copyAll(this.feedlines, arena);
    target.feedlineCount = getLength('feedline_count', [this.feedlines.length]);
    target.fluxes = FluxLine.copyAll(this.fluxes, arena);
    target.fluxCount = getLength('flux_count', [this.fluxes.length]);
    target.biases = BiasLine.copyAll(this.biases, arena);
    target.biasCount = getLength('bias_count', [this.biases.length]);
    target.crosstalk = Crosstalk.copyAll(this.crosstalk, arena);
    target.crosstalkCount = getLength('crosstalk_count', [this.crosstalk.length]);
    target.synq = arena.copyTexts(this.synq);
    target.synqCount = getLength('synq_count', [this.synq.length]);
  }

  static Pointer<native.WiringValues> copyAll(List<WiringValues> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.WiringValues>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static WiringValues read(native.WiringValues source) {
    return WiringValues(
      drives: readArray(source.drives, source.driveCount, (index) => Drive.read((source.drives + index).ref)),
      feedlines: readArray(source.feedlines, source.feedlineCount, (index) => Feedline.read((source.feedlines + index).ref)),
      fluxes: readArray(source.fluxes, source.fluxCount, (index) => FluxLine.read((source.fluxes + index).ref)),
      biases: readArray(source.biases, source.biasCount, (index) => BiasLine.read((source.biases + index).ref)),
      crosstalk: readArray(source.crosstalk, source.crosstalkCount, (index) => Crosstalk.read((source.crosstalk + index).ref)),
      synq: readArray(source.synq, source.synqCount, (index) => readText(source.synq[index])),
    );
  }
}

