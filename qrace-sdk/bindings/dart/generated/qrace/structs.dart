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
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

import 'dart:ffi';

import 'enums.dart';
import 'native.dart' as native;
import 'runtime.dart';

/// What a server says of a quantum computer.
final class BackendInfo {
  const BackendInfo({
    this.name,
    this.version_,
    this.description,
    this.numQubits = 0,
    this.isOnline = false,
    this.isSimulator = false,
  });

  /// Zero-terminated text the backend owns, valid until it is freed, as are the two below.
  final String? name;
  final String? version_;
  /// What its owners say of it, or empty text.
  final String? description;
  final int numQubits;
  final bool isOnline;
  final bool isSimulator;

  static BackendInfo read(native.BackendInfo source) {
    return BackendInfo(
      name: readText(source.name),
      version_: readText(source.version_),
      description: readText(source.description),
      numQubits: source.numQubits,
      isOnline: source.isOnline,
      isSimulator: source.isSimulator,
    );
  }
}

/// A time in which a quantum computer runs the jobs of one user.
final class Booking {
  const Booking({
    this.id,
    this.userId,
    this.startsAt = 0,
    this.endsAt = 0,
  });

  /// Zero-terminated text the bookings own, valid until they are freed, as is the one below.
  final String? id;
  /// Whose it is, or empty text: only they and administrators are told.
  final String? userId;
  /// In seconds since 1970, in UTC, as is the one below.
  final double startsAt;
  final double endsAt;

  static Booking read(native.Booking source) {
    return Booking(
      id: readText(source.id),
      userId: readText(source.userId),
      startsAt: source.startsAt,
      endsAt: source.endsAt,
    );
  }
}

/// What a quantum computer allows in a booking.
final class BookingRules {
  const BookingRules({
    this.minLength = 0,
    this.maxLength = 0,
    this.maxPerDay = 0,
    this.maxIdleTime = 0,
    this.maxDaysAhead = 0,
  });

  /// In seconds, as is the one below.
  final double minLength;
  final double maxLength;
  /// The bookings of one user that may start on a day, in UTC.
  final int maxPerDay;
  /// How many seconds the user may run nothing before jobs of others are run meanwhile.
  final double maxIdleTime;
  /// How far ahead a booking may start, in days.
  final int maxDaysAhead;

  static BookingRules read(native.BookingRules source) {
    return BookingRules(
      minLength: source.minLength,
      maxLength: source.maxLength,
      maxPerDay: source.maxPerDay,
      maxIdleTime: source.maxIdleTime,
      maxDaysAhead: source.maxDaysAhead,
    );
  }
}

/// A complex number: a real and an imaginary part.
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

  static Complex read(native.Complex source) {
    return Complex(
      re: source.re,
      im: source.im,
    );
  }
}

/// One key and its count: a value of the bits and how many shots measured it, or the name of
/// an operation and how many of it a circuit has.
final class Count {
  const Count({
    this.key,
    this.count = 0,
  });

  /// A value of the bits is written as Qiskit writes it: a character a bit, the first bit of
  /// a register last, and the registers apart by a space, the first register last.
  /// Zero-terminated text the counts own, valid until the counts are freed.
  final String? key;
  final int count;

  static Count read(native.Count source) {
    return Count(
      key: readText(source.key),
      count: source.count,
    );
  }
}

/// Two qubits of a device that a gate can be on, whichever is the first.
final class Coupling {
  const Coupling({
    this.qubit1 = 0,
    this.qubit2 = 0,
  });

  final int qubit1;
  final int qubit2;

  void copyTo(native.Coupling target, Arena arena) {
    target.qubit1 = checkRange(this.qubit1, 0, maxSize, 'qubit1');
    target.qubit2 = checkRange(this.qubit2, 0, maxSize, 'qubit2');
  }

  static Pointer<native.Coupling> copyAll(List<Coupling> items, Arena arena) {
    if (items.isEmpty) {
      return nullptr;
    }
    final copy = arena<native.Coupling>(items.length);
    for (final (index, item) in items.indexed) {
      item.copyTo((copy + index).ref, arena);
    }
    return copy;
  }

  static Coupling read(native.Coupling source) {
    return Coupling(
      qubit1: source.qubit1,
      qubit2: source.qubit2,
    );
  }
}

/// How a job was measured.
final class JobDataInfo {
  const JobDataInfo({
    this.jobId,
    this.measLevel = MeasLevel.raw,
    this.measReturn = MeasReturnType.single,
    this.shots = 0,
    this.measurementCount = 0,
  });

  /// Zero-terminated text the data own, valid until they are freed.
  final String? jobId;
  final MeasLevel measLevel;
  final MeasReturnType measReturn;
  /// How many times each circuit was run.
  final int shots;
  final int measurementCount;

  static JobDataInfo read(native.JobDataInfo source) {
    return JobDataInfo(
      jobId: readText(source.jobId),
      measLevel: MeasLevel.read(source.measLevel),
      measReturn: MeasReturnType.read(source.measReturn),
      shots: source.shots,
      measurementCount: source.measurementCount,
    );
  }
}

/// One measurement of a circuit.
final class Measurement {
  const Measurement({
    this.circuit = 0,
    this.qubit = 0,
    this.clbit = 0,
    this.frequency = 0,
    this.start = 0,
  });

  /// The place of the circuit in the job, from 0.
  final int circuit;
  /// The number that the backend's owners know the qubit by, as 12 of `q12`.
  final int qubit;
  /// The bit of the circuit that it was measured into.
  final int clbit;
  /// At `QRACE_MEAS_RAW`, the frequency that the signal is still at, in Hz; 0 at the others.
  final double frequency;
  /// At `QRACE_MEAS_RAW`, the seconds from where the phase of that frequency is zero to the
  /// first point; 0 at the others.
  final double start;

  static Measurement read(native.Measurement source) {
    return Measurement(
      circuit: source.circuit,
      qubit: source.qubit,
      clbit: source.clbit,
      frequency: source.frequency,
      start: source.start,
    );
  }
}

/// One Pauli string of an observable, and the number it is multiplied by.
final class PauliTerm {
  const PauliTerm({
    this.label,
    this.coefficient = 0,
  });

  /// Zero-terminated text the observable owns, valid until the observable is freed.
  final String? label;
  final double coefficient;

  static PauliTerm read(native.PauliTerm source) {
    return PauliTerm(
      label: readText(source.label),
      coefficient: source.coefficient,
    );
  }
}

/// A group of users with time on the backends of a cloud.
final class Project {
  const Project({
    this.id,
    this.name,
    this.description,
    this.isPersonal = false,
    this.isActive = false,
    this.isPulseAllowed = false,
    this.qpuSeconds = 0,
  });

  /// Zero-terminated text the projects own, valid until they are freed, as are the two below.
  final String? id;
  final String? name;
  /// It may be empty text.
  final String? description;
  /// Whether it is the one that a user has to themselves.
  final bool isPersonal;
  /// Whether it may run jobs.
  final bool isActive;
  /// Whether its jobs may have pulses of their own.
  final bool isPulseAllowed;
  /// The seconds left on the backends, which its last job may have made negative.
  final double qpuSeconds;

  static Project read(native.Project source) {
    return Project(
      id: readText(source.id),
      name: readText(source.name),
      description: readText(source.description),
      isPersonal: source.isPersonal,
      isActive: source.isActive,
      isPulseAllowed: source.isPulseAllowed,
      qpuSeconds: source.qpuSeconds,
    );
  }
}

/// Qubits or bits declared under one name.
final class Register {
  const Register({
    this.name,
    this.size = 0,
    this.isIndexed = false,
  });

  /// Zero-terminated text the circuit owns, valid until the circuit is freed.
  final String? name;
  final int size;
  /// Whether it is declared with a size, as `qubit[2] q;`, so that its members are `q[0]` and
  /// `q[1]`. One declared without, as `qubit q;`, is `q`.
  final bool isIndexed;

  static Register read(native.Register source) {
    return Register(
      name: readText(source.name),
      size: source.size,
      isIndexed: source.isIndexed,
    );
  }
}

/// What a user asked a cloud for, and what became of it.
final class Request {
  const Request({
    this.id,
    this.kind,
    this.projectName,
    this.qpuSeconds = 0,
    this.reason,
    this.status = RequestStatus.pending,
    this.answer,
    this.grantedQpuSeconds = 0,
    this.createdAt = 0,
  });

  /// Zero-terminated text the requests own, valid until they are freed, as is each below.
  final String? id;
  /// What it asks for, as the cloud names it: `time`, `new-project`, `pulses` or `membership`.
  final String? kind;
  /// The name of the project it is about.
  final String? projectName;
  /// The seconds that it asks for, or 0 if it is for something else.
  final double qpuSeconds;
  /// Why, as its user said.
  final String? reason;
  final RequestStatus status;
  /// What the one who decided had to say, or empty text.
  final String? answer;
  /// The seconds that it was granted, or 0.
  final double grantedQpuSeconds;
  /// In seconds since 1970, in UTC.
  final double createdAt;

  static Request read(native.Request source) {
    return Request(
      id: readText(source.id),
      kind: readText(source.kind),
      projectName: readText(source.projectName),
      qpuSeconds: source.qpuSeconds,
      reason: readText(source.reason),
      status: RequestStatus.read(source.status),
      answer: readText(source.answer),
      grantedQpuSeconds: source.grantedQpuSeconds,
      createdAt: source.createdAt,
    );
  }
}

