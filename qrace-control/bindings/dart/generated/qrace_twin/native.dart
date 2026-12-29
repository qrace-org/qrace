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

/// What the library has, as C sees it.
library;

import 'dart:ffi';

import 'runtime.dart' show library;

final class Addresses extends Struct {
  external Pointer<Char> cluster;
  external Pointer<Rack> racks;
  @Size()
  external int rackCount;
  external Pointer<ClusterAddress> otherClusters;
  @Size()
  external int otherClusterCount;
}

final class BiasLine extends Struct {
  external Pointer<Char> coupler;
  external Pointer<Char> component;
  @Uint8()
  external int module;
  @Uint8()
  external int dac;
  external Pointer<Double> resistance;
}

final class ChipValues extends Struct {
  external Pointer<Transmon> transmons;
  @Size()
  external int transmonCount;
  external Pointer<Resonator> resonators;
  @Size()
  external int resonatorCount;
  external Pointer<Coupler> couplers;
  @Size()
  external int couplerCount;
  external Pointer<Bool> staticZz;
  external Pointer<Uint64> noiseSeed;
  external Pointer<Uint32> fluxPhaseBins;
}

final class Cluster extends Struct {
  external Pointer<Char> name;
  @Uint16()
  external int port;
  external Pointer<Module> modules;
  @Size()
  external int moduleCount;
}

final class ClusterAddress extends Struct {
  external Pointer<Char> name;
  external Pointer<Char> address;
}

final class Connector extends Struct {
  external Pointer<Char> component;
  @Uint32()
  external int slot;
  @Uint32()
  external int index_;
  @Double()
  external double gain;
}

final class Coupler extends Struct {
  external Pointer<Char> name;
  @Array(2)
  external Array<Pointer<Char>> transmons;
  @Double()
  external double maxFrequency;
  @Double()
  external double asymmetry;
  @Double()
  external double anharmonicity;
  @Array(2)
  external Array<Double> couplings;
  @Double()
  external double directCoupling;
  external Pointer<Double> t1;
  external Pointer<Double> t2;
  @Double()
  external double fluxOffset;
  @Double()
  external double fluxPerCurrent;
  @Double()
  external double fluxPerAmplitude;
}

final class Crosstalk extends Struct {
  external Pointer<Char> line;
  external Pointer<Char> transmon;
  @Double()
  external double gain;
  @Double()
  external double phase;
}

final class Drive extends Struct {
  external Pointer<Char> transmon;
  external Connector connector;
}

final class Feedline extends Struct {
  external Pointer<Pointer<Char>> transmons;
  @Size()
  external int transmonCount;
  external Connector source;
  external Connector sink;
  @Double()
  external double noise;
  @Int64()
  external int delay;
}

final class FluxLine extends Struct {
  external Pointer<Char> coupler;
  external Connector port;
  external Pointer<Double> mixerFrequency;
}

final class Module extends Struct {
  @Uint32()
  external int slot;
  @Int32()
  external int moduleType;
}

final class Options extends Struct {
  external Pointer<Char> cluster;
  @Uint16()
  external int port;
  external Pointer<Uint64> seed;
  external Pointer<Module> modules;
  @Size()
  external int moduleCount;
  external Pointer<Char> idn;
  external Pointer<Cluster> otherClusters;
  @Size()
  external int otherClusterCount;
}

final class Rack extends Struct {
  external Pointer<Char> name;
  external Pointer<Char> address;
}

final class Resonator extends Struct {
  external Pointer<Char> name;
  @Double()
  external double frequency;
  @Double()
  external double dispersiveShift;
  @Double()
  external double bareFrequency;
  @Double()
  external double criticalAmplitude;
  @Double()
  external double internalQuality;
  @Double()
  external double couplingQuality;
}

final class Transmon extends Struct {
  external Pointer<Char> name;
  @Double()
  external double frequency;
  @Double()
  external double anharmonicity;
  @Double()
  external double rabiFrequency;
  @Double()
  external double t1;
  @Double()
  external double t2;
  @Int32()
  external int phaseDirection;
  @Double()
  external double residualPopulation;
  @Double()
  external double frequencyDrift;
}

final class WiringValues extends Struct {
  external Pointer<Drive> drives;
  @Size()
  external int driveCount;
  external Pointer<Feedline> feedlines;
  @Size()
  external int feedlineCount;
  external Pointer<FluxLine> fluxes;
  @Size()
  external int fluxCount;
  external Pointer<BiasLine> biases;
  @Size()
  external int biasCount;
  external Pointer<Crosstalk> crosstalk;
  @Size()
  external int crosstalkCount;
  external Pointer<Pointer<Char>> synq;
  @Size()
  external int synqCount;
}

final chipFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_twin_chip_free');

final chipGetValues = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<ChipValues>),
  int Function(Pointer<Void>, Pointer<ChipValues>)
>('qrace_twin_chip_get_values');

final chipNew = library.lookupFunction<
  Int32 Function(Pointer<ChipValues>, Pointer<Pointer<Void>>),
  int Function(Pointer<ChipValues>, Pointer<Pointer<Void>>)
>('qrace_twin_chip_new');

final chipRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_twin_chip_read');

final chipToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_twin_chip_to_json');

final freeString = library.lookupFunction<
  Void Function(Pointer<Char>),
  void Function(Pointer<Char>)
>('qrace_twin_free_string');

final getAddresses = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Addresses>),
  int Function(Pointer<Void>, Pointer<Addresses>)
>('qrace_twin_get_addresses');

final getVersion = library.lookupFunction<
  Int32 Function(Pointer<Pointer<Char>>),
  int Function(Pointer<Pointer<Char>>)
>('qrace_twin_get_version');

final lastErrorMessage = library.lookupFunction<
  Pointer<Char> Function(),
  Pointer<Char> Function()
>('qrace_twin_last_error_message');

final start = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Void>, Pointer<Options>, Pointer<Pointer<Void>>),
  int Function(Pointer<Void>, Pointer<Void>, Pointer<Options>, Pointer<Pointer<Void>>)
>('qrace_twin_start');

final stop = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_twin_stop');

final wiringFree = library.lookupFunction<
  Void Function(Pointer<Void>),
  void Function(Pointer<Void>)
>('qrace_twin_wiring_free');

final wiringGetValues = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<WiringValues>),
  int Function(Pointer<Void>, Pointer<WiringValues>)
>('qrace_twin_wiring_get_values');

final wiringNew = library.lookupFunction<
  Int32 Function(Pointer<WiringValues>, Pointer<Pointer<Void>>),
  int Function(Pointer<WiringValues>, Pointer<Pointer<Void>>)
>('qrace_twin_wiring_new');

final wiringRead = library.lookupFunction<
  Int32 Function(Pointer<Char>, Int32, Pointer<Pointer<Void>>),
  int Function(Pointer<Char>, int, Pointer<Pointer<Void>>)
>('qrace_twin_wiring_read');

final wiringToJson = library.lookupFunction<
  Int32 Function(Pointer<Void>, Pointer<Pointer<Char>>),
  int Function(Pointer<Void>, Pointer<Pointer<Char>>)
>('qrace_twin_wiring_to_json');

