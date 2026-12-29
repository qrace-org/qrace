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
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

import 'dart:ffi';

import 'enums.dart';
import 'native.dart' as native;
import 'runtime.dart';

/// One named acquisition of a sequencer, in the layout qblox-instruments returns. Its pointers are
/// into an `QraceControlAcquisitions`, and valid until that is freed; an empty array is null, with a length
/// of 0. A bin nothing was acquired into is NaN, with an `avg_cnt` of 0.
final class Acquisition {
  const Acquisition({
    this.name,
    this.index_ = 0,
    this.scopePath0 = const ScopePath(),
    this.scopePath1 = const ScopePath(),
    this.integrationPath0 = const [],
    this.integrationPath1 = const [],
    this.threshold = const [],
    this.avgCnt = const [],
  });

  /// Zero-terminated.
  final String? name;
  final int index_;
  final ScopePath scopePath0;
  final ScopePath scopePath1;
  /// The integrated input of each path, one value per bin.
  final List<double> integrationPath0;
  final List<double> integrationPath1;
  final List<double> threshold;
  final List<int> avgCnt;

  static Acquisition read(native.Acquisition source) {
    return Acquisition(
      name: readText(source.name),
      index_: source.index_,
      scopePath0: ScopePath.read(source.scopePath0),
      scopePath1: ScopePath.read(source.scopePath1),
      integrationPath0: readArray(source.integrationPath0, source.integrationPath0Length, (index) => source.integrationPath0[index]),
      integrationPath1: readArray(source.integrationPath1, source.integrationPath1Length, (index) => source.integrationPath1[index]),
      threshold: readArray(source.threshold, source.thresholdLength, (index) => source.threshold[index]),
      avgCnt: readArray(source.avgCnt, source.avgCntLength, (index) => source.avgCnt[index]),
    );
  }
}

/// What one acquisition label measured. Its pointers are into an `QraceControlResults`, and valid until
/// that is freed; those of arrays a kind of values does not use are null, with a length of 0. A
/// value nothing was acquired for is NaN.
final class AcquisitionResult {
  const AcquisitionResult({
    this.label,
    this.protocol = AcquisitionProtocol.ssbIntegrationComplex,
    this.binMode = BinMode.average,
    this.repetitions = 0,
    this.kind = ValuesKind.iq,
    this.values = const [],
    this.imaginary = const [],
    this.counts = const [],
    this.occurrences = const [],
    this.traceEnds = const [],
  });

  /// The acquisition label, zero-terminated.
  final String? label;
  final AcquisitionProtocol protocol;
  final BinMode binMode;
  /// How many repetitions the values hold: 1 if they were averaged into one.
  final int repetitions;
  final ValuesKind kind;
  /// The values, or the I of points in the IQ plane.
  final List<double> values;
  /// The Q of points in the IQ plane, as many as `values`.
  final List<double> imaginary;
  /// Of a distribution: each count of triggers, and how many repetitions had it.
  final List<int> counts;
  final List<int> occurrences;
  /// Of time traces: where each window's times end in `values`.
  final List<int> traceEnds;

  void copyTo(native.AcquisitionResult target, Arena arena) {
    target.label = arena.copyText(this.label);
    target.protocol = this.protocol.value;
    target.binMode = this.binMode.value;
    target.repetitions = checkRange(this.repetitions, 0, 0xFFFFFFFF, 'repetitions');
    target.kind = this.kind.value;
    target.values = arena.copyDoubles(this.values);
    target.imaginary = arena.copyDoubles(this.imaginary);
    target.length = getLength('length', [this.values.length, this.imaginary.length]);
    target.counts = arena.copyUint32s(this.counts, 'counts');
    target.occurrences = arena.copyUint32s(this.occurrences, 'occurrences');
    target.distributionLength = getLength('distribution_length', [this.counts.length, this.occurrences.length]);
    target.traceEnds = arena.copySizes(this.traceEnds, 'trace_ends');
    target.traceCount = getLength('trace_count', [this.traceEnds.length]);
  }

  static Pointer<native.AcquisitionResult> copyAll(List<AcquisitionResult> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.AcquisitionResult>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static AcquisitionResult read(native.AcquisitionResult source) {
    return AcquisitionResult(
      label: readText(source.label),
      protocol: AcquisitionProtocol.read(source.protocol),
      binMode: BinMode.read(source.binMode),
      repetitions: source.repetitions,
      kind: ValuesKind.read(source.kind),
      values: readArray(source.values, source.length, (index) => source.values[index]),
      imaginary: readArray(source.imaginary, source.length, (index) => source.imaginary[index]),
      counts: readArray(source.counts, source.distributionLength, (index) => source.counts[index]),
      occurrences: readArray(source.occurrences, source.distributionLength, (index) => source.occurrences[index]),
      traceEnds: readArray(source.traceEnds, source.traceCount, (index) => source.traceEnds[index]),
    );
  }
}

/// Room for what a program acquires, by name.
final class AcquisitionSpec {
  const AcquisitionSpec({
    this.name,
    this.numBins = 0,
    this.index_,
  });

  /// Zero-terminated.
  final String? name;
  final int numBins;
  /// The number the program refers to it by, or null for the cluster to pick one.
  final int? index_;

  void copyTo(native.AcquisitionSpec target, Arena arena) {
    target.name = arena.copyText(this.name);
    target.numBins = checkRange(this.numBins, 0, 0xFFFFFFFF, 'num_bins');
    target.index_ = arena.copyUint32s([?this.index_], 'index');
  }

  static Pointer<native.AcquisitionSpec> copyAll(List<AcquisitionSpec> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.AcquisitionSpec>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// The outputs, or the inputs, a sequencer's paths are connected to: those of path 0 (I) and
/// those of path 1 (Q). A list of none may be null, with a length of 0.
final class ChannelMap {
  const ChannelMap({
    this.path0 = const [],
    this.path1 = const [],
  });

  final List<int> path0;
  final List<int> path1;

  void copyTo(native.ChannelMap target, Arena arena) {
    target.path0 = arena.copyUint32s(this.path0, 'path0');
    target.path0Length = getLength('path0_length', [this.path0.length]);
    target.path1 = arena.copyUint32s(this.path1, 'path1');
    target.path1Length = getLength('path1_length', [this.path1.length]);
  }

  static Pointer<native.ChannelMap> copyAll(List<ChannelMap> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.ChannelMap>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static ChannelMap read(native.ChannelMap source) {
    return ChannelMap(
      path0: readArray(source.path0, source.path0Length, (index) => source.path0[index]),
      path1: readArray(source.path1, source.path1Length, (index) => source.path1[index]),
    );
  }
}

/// A complex number.
final class Complex {
  const Complex({
    this.re = 0,
    this.im = 0,
  });

  final double re;
  final double im;

  void copyTo(native.Complex target, Arena arena) {
    target.re = this.re;
    target.im = this.im;
  }

  static Pointer<native.Complex> copyAll(List<Complex> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Complex>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// A value that replaces the device configuration's for one gate, by qblox-scheduler's name,
/// such as `amp180`. `kind`, an `QraceControlOverrideKind`, says which of the values it is.
final class DeviceOverride {
  const DeviceOverride({
    this.name,
    this.kind = 0,
    this.number = 0,
    this.text,
    this.flag = false,
  });

  /// Zero-terminated.
  final String? name;
  final int kind;
  final double number;
  /// Zero-terminated, or null if `kind` is not `QRACE_CONTROL_OVERRIDE_TEXT`.
  final String? text;
  final bool flag;

  void copyTo(native.DeviceOverride target, Arena arena) {
    target.name = arena.copyText(this.name);
    target.kind = checkRange(this.kind, 0, 0xFFFFFFFF, 'kind');
    target.number = this.number;
    target.text = arena.copyText(this.text);
    target.flag = this.flag;
  }

  static Pointer<native.DeviceOverride> copyAll(List<DeviceOverride> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.DeviceOverride>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// A cluster's answer to `*IDN?`. Its strings are the cluster handle's, valid until it is closed.
final class Identity {
  const Identity({
    this.manufacturer,
    this.model,
    this.serial,
    this.firmwareVersion,
    this.scpiMajor = 0,
    this.scpiMinor = 0,
  });

  final String? manufacturer;
  final String? model;
  /// Null if the cluster did not report it.
  final String? serial;
  /// Null if the cluster did not report it.
  final String? firmwareVersion;
  /// The version of the SCPI command set the firmware speaks.
  final int scpiMajor;
  final int scpiMinor;

  static Identity read(native.Identity source) {
    return Identity(
      manufacturer: readText(source.manufacturer),
      model: readText(source.model),
      serial: readText(source.serial),
      firmwareVersion: readText(source.firmwareVersion),
      scpiMajor: source.scpiMajor,
      scpiMinor: source.scpiMinor,
    );
  }
}

/// A module in one of a cluster's slots.
final class Module {
  const Module({
    this.slot = 0,
    this.model,
    this.isRf = false,
  });

  final int slot;
  /// As the cluster names it, e.g. `cluster_qcm`; the cluster handle's, valid until it is closed.
  final String? model;
  final bool isRf;

  static Module read(native.Module source) {
    return Module(
      slot: source.slot,
      model: readText(source.model),
      isRf: source.isRf,
    );
  }
}

/// What one `output` is in each repetition. Its pointers are into an `QraceControlOutputs`, and valid
/// until that is freed.
final class Output {
  const Output({
    this.name,
    this.outputType = OutputType.bool_,
    this.width = 0,
    this.shape = const [],
    this.bools = const [],
    this.integers = const [],
    this.floats = const [],
  });

  /// The name of the variable, zero-terminated.
  final String? name;
  final OutputType outputType;
  /// The width in bits an int or a uint is declared with; 0 if none.
  final int width;
  /// None for one value; the size of a register of bits, or the dimensions of an array.
  final List<int> shape;
  /// The values repetition by repetition, elements in the order of their indexes, the last
  /// changing first. One of these is set, by the type: `bools` for bool and bit, `integers`
  /// for int and uint, `floats` for float and angle. The others are null.
  final List<bool> bools;
  final List<int> integers;
  final List<double> floats;

  static Output read(native.Output source) {
    return Output(
      name: readText(source.name),
      outputType: OutputType.read(source.outputType),
      width: source.width,
      shape: readArray(source.shape, source.dimensionCount, (index) => source.shape[index]),
      bools: readArray(source.bools, source.length, (index) => source.bools[index]),
      integers: readArray(source.integers, source.length, (index) => source.integers[index]),
      floats: readArray(source.floats, source.length, (index) => source.floats[index]),
    );
  }
}

/// Where an operation goes: `rel_time` seconds from the point `ref_pt` of the operation
/// labelled `ref_op` to its own point `ref_pt_new`. All zero and null, it starts when the one
/// before it ends, or at the start of the schedule for the first.
final class Placement {
  const Placement({
    this.label,
    this.relTime = 0,
    this.refOp,
    this.refPt = 0,
    this.refPtNew = 0,
  });

  /// The name others refer to it by, or null.
  final String? label;
  final double relTime;
  /// The label of the operation it is placed against, or null for the one before it.
  final String? refOp;
  /// An `QraceControlReferencePoint`, or 0 for the end.
  final int refPt;
  /// An `QraceControlReferencePoint`, or 0 for the start.
  final int refPtNew;

  void copyTo(native.Placement target, Arena arena) {
    target.label = arena.copyText(this.label);
    target.relTime = this.relTime;
    target.refOp = arena.copyText(this.refOp);
    target.refPt = checkRange(this.refPt, 0, 0xFFFFFFFF, 'ref_pt');
    target.refPtNew = checkRange(this.refPtNew, 0, 0xFFFFFFFF, 'ref_pt_new');
  }

  static Pointer<native.Placement> copyAll(List<Placement> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Placement>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// The raw input of one path: samples between -1 and 1, averaged over `avg_cnt` traces.
final class ScopePath {
  const ScopePath({
    this.data = const [],
    this.isOutOfRange = false,
    this.avgCnt = 0,
  });

  final List<double> data;
  final bool isOutOfRange;
  final int avgCnt;

  static ScopePath read(native.ScopePath source) {
    return ScopePath(
      data: readArray(source.data, source.length, (index) => source.data[index]),
      isOutOfRange: source.isOutOfRange,
      avgCnt: source.avgCnt,
    );
  }
}

/// A sequencer's status. Its pointers are into an `QraceControlSequencerReport`, and valid until that is
/// freed; a list of no flags is null, with a count of 0.
final class SequencerStatus {
  const SequencerStatus({
    this.status = SequencerStatuses.okay,
    this.state = SequencerStates.idle,
    this.exitCode = 0,
    this.infoFlags = const [],
    this.warnFlags = const [],
    this.errFlags = const [],
    this.log,
  });

  final SequencerStatuses status;
  final SequencerStates state;
  /// Zero on firmware that reports none.
  final int exitCode;
  final List<String?> infoFlags;
  final List<String?> warnFlags;
  final List<String?> errFlags;
  /// Zero-terminated, and empty if there is nothing in it.
  final String? log;

  static SequencerStatus read(native.SequencerStatus source) {
    return SequencerStatus(
      status: SequencerStatuses.read(source.status),
      state: SequencerStates.read(source.state),
      exitCode: source.exitCode,
      infoFlags: readArray(source.infoFlags, source.infoFlagCount, (index) => readText(source.infoFlags[index])),
      warnFlags: readArray(source.warnFlags, source.warnFlagCount, (index) => readText(source.warnFlags[index])),
      errFlags: readArray(source.errFlags, source.errFlagCount, (index) => readText(source.errFlags[index])),
      log: readText(source.log),
    );
  }
}

/// A module that was added to an SPI rack, at its address.
final class SpiModule {
  const SpiModule({
    this.address = 0,
    this.moduleType = SpiModuleType.s4g,
  });

  final int address;
  final SpiModuleType moduleType;

  static SpiModule read(native.SpiModule source) {
    return SpiModule(
      address: source.address,
      moduleType: SpiModuleType.read(source.moduleType),
    );
  }
}

/// The modules that were added to an SPI rack: the first `count` of `modules`, in the order of
/// their addresses.
final class SpiModules {
  const SpiModules({
    this.modules = const [],
  });

  final List<SpiModule> modules;

  static SpiModules read(native.SpiModules source) {
    return SpiModules(
      modules: List.generate(source.count, (index) => SpiModule.read(source.modules[index])),
    );
  }
}

/// One more place an operation may go: as `QraceControlPlacement`, from the operation labelled
/// `ref_schedulable`, or from the start of the schedule if it is null. The operation starts at
/// the latest of its places.
final class TimingConstraint {
  const TimingConstraint({
    this.relTime = 0,
    this.refSchedulable,
    this.refPt = 0,
    this.refPtNew = 0,
  });

  final double relTime;
  final String? refSchedulable;
  final int refPt;
  final int refPtNew;

  void copyTo(native.TimingConstraint target, Arena arena) {
    target.relTime = this.relTime;
    target.refSchedulable = arena.copyText(this.refSchedulable);
    target.refPt = checkRange(this.refPt, 0, 0xFFFFFFFF, 'ref_pt');
    target.refPtNew = checkRange(this.refPtNew, 0, 0xFFFFFFFF, 'ref_pt_new');
  }

  static Pointer<native.TimingConstraint> copyAll(List<TimingConstraint> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.TimingConstraint>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

/// A waveform or a weight of a sequence, by name.
final class Waveform {
  const Waveform({
    this.name,
    this.data = const [],
    this.index_,
  });

  /// Zero-terminated.
  final String? name;
  /// The samples, each between -1 and 1; null if `length` is 0.
  final List<double> data;
  /// The number the program refers to it by, or null for the cluster to pick one.
  final int? index_;

  void copyTo(native.Waveform target, Arena arena) {
    target.name = arena.copyText(this.name);
    target.data = arena.copyDoubles(this.data);
    target.length = getLength('length', [this.data.length]);
    target.index_ = arena.copyUint32s([?this.index_], 'index');
  }

  static Pointer<native.Waveform> copyAll(List<Waveform> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Waveform>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

}

