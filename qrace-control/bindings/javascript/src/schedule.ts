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

/** Schedules of gates and pulse-level operations: built in code or read, and compiled for a device. */

import type {
  QraceControlOperation,
  QraceControlSchedule,
  QraceControlScheduleBuilder,
  QraceControlTimedSchedule,
  QraceControlTimingConstraint,
} from '../generated/qrace_control/index.js';
import {
  callLayer,
  callLayerAsync,
  checkCount,
  checkHandle,
  checkInstance,
  checkList,
  checkOptions,
  checkPlainObject,
  checkText,
  findNumber,
} from './arguments.js';
import { DeviceConfig, readDocument } from './documents.js';
import { native } from './native.js';

/** The names of the points of an operation, in the order of the numbers the C ABI has, from 1. */
const REFERENCE_POINTS = ['start', 'center', 'end'] as const;
const SCHEDULE_NAMES = ['name', 'repetitions', 'clocks', 'duration'];
const PLACEMENT_NAMES = ['label', 'relTime', 'refOp', 'refPt', 'refPtNew', 'timingConstraints'];
const CONSTRAINT_NAMES = ['relTime', 'refSchedulable', 'refPt', 'refPtNew'];

/** A point of an operation that a time is counted from, or to. */
export type ReferencePoint = (typeof REFERENCE_POINTS)[number];

/** A schedule of gates and pulse-level operations: what a `ScheduleBuilder` builds, or what is read. */
export class Schedule {
  /** @internal */
  readonly handle: QraceControlSchedule;

  /** @internal */
  constructor(handle: QraceControlSchedule) {
    this.handle = checkHandle(handle, native.QraceControlSchedule, 'Schedule', 'ScheduleBuilder.build');
  }

  /** Reads a file by the end of its name: `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): Schedule {
    const { text, format } = readDocument(path);
    return new Schedule(native.scheduleRead(text, format));
  }

  static fromJson(text: string): Schedule {
    return new Schedule(native.scheduleRead(checkText(text, 'text'), native.QraceControlFormat.JSON));
  }

  toJson(): string {
    return native.scheduleToJson(this.handle)!;
  }

  /** A copy that is run `repetitions` times. */
  withRepetitions(repetitions: number): Schedule {
    const count = checkCount(repetitions, 'repetitions');
    return new Schedule(callLayer(() => native.scheduleWithRepetitions(this.handle, count)));
  }
}

/** A schedule compiled for a device: its pulses and acquisitions, each at its time. */
export class TimedSchedule {
  /** @internal */
  readonly handle: QraceControlTimedSchedule;

  /** @internal */
  constructor(handle: QraceControlTimedSchedule) {
    this.handle = checkHandle(handle, native.QraceControlTimedSchedule, 'TimedSchedule', 'compileToDevice');
  }

  /** Reads a file by the end of its name: `.json`, `.yaml` or `.yml`. */
  static fromFile(path: string): TimedSchedule {
    const { text, format } = readDocument(path);
    return new TimedSchedule(native.timedScheduleRead(text, format));
  }

  static fromJson(text: string): TimedSchedule {
    const json = checkText(text, 'text');
    return new TimedSchedule(native.timedScheduleRead(json, native.QraceControlFormat.JSON));
  }

  toJson(): string {
    return native.timedScheduleToJson(this.handle)!;
  }
}

/** An operation of a schedule. A function of `operations` makes one. */
export class Operation {
  /** @internal */
  readonly handle: QraceControlOperation;

  /** @internal */
  constructor(handle: QraceControlOperation) {
    this.handle = checkHandle(handle, native.QraceControlOperation, 'Operation', 'a function of operations');
  }
}

/** What a `ScheduleBuilder` is made with. */
export interface ScheduleOptions {
  readonly name?: string;
  /** How many times the schedule is run: once if left out. */
  readonly repetitions?: number;
  /** Frequencies by the name of a clock, in place of those of the device configuration. */
  readonly clocks?: Readonly<Record<string, number>>;
  /** How long the schedule lasts, in seconds: as long as its operations if left out. */
  readonly duration?: number;
}

/**
 * One more place an operation may go: `relTime` seconds from the point `refPt` of the operation
 * labelled `refSchedulable`, or from the start of the schedule, to its own point `refPtNew`. The
 * operation starts at the latest of its places.
 */
export interface TimingConstraint {
  readonly relTime?: number;
  readonly refSchedulable?: string;
  readonly refPt?: ReferencePoint;
  readonly refPtNew?: ReferencePoint;
}

/** Where an operation goes in a schedule. */
export interface Placement {
  /** The name other operations are placed against it by. */
  readonly label?: string;
  /** Seconds after the point of the other operation. */
  readonly relTime?: number;
  /** The label of the operation it is placed against: the one added before it if left out. */
  readonly refOp?: string;
  /** The point of the other operation: its end if left out. */
  readonly refPt?: ReferencePoint;
  /** The point of this operation: its start if left out. */
  readonly refPtNew?: ReferencePoint;
  readonly timingConstraints?: readonly TimingConstraint[];
}

/** Places operations, each against another, and builds a `Schedule` of them. */
export class ScheduleBuilder {
  readonly #handle: QraceControlScheduleBuilder;
  #length = 0;

  constructor(options: ScheduleOptions = {}) {
    checkOptions(options, 'options', SCHEDULE_NAMES);
    const { name = '', repetitions = 1, clocks = {}, duration } = options;
    const handle = callLayer(() => native.scheduleBuilderNew(name, repetitions));
    for (const [clock, frequency] of Object.entries(checkPlainObject(clocks, 'clocks'))) {
      callLayer(() => native.scheduleBuilderSetClock(handle, clock, frequency as number));
    }
    if (duration !== undefined) {
      callLayer(() => native.scheduleBuilderSetDuration(handle, duration));
    }
    this.#handle = handle;
  }

  /** How many operations were added. */
  get length(): number {
    return this.#length;
  }

  /** Adds an operation, or a schedule that is done as one, and gives the builder. */
  add(operation: Operation | Schedule, placement: Placement = {}): this {
    const handle = getOperationHandle(operation, 'operation');
    checkOptions(placement, 'placement', PLACEMENT_NAMES);
    const { label, relTime = 0, refOp, refPt, refPtNew, timingConstraints = [] } = placement;
    const constraints = checkList(timingConstraints, 'timingConstraints').map(writeConstraint);
    const written = { relTime, refPt: findPoint(refPt), refPtNew: findPoint(refPtNew) };
    callLayer(() =>
      native.scheduleBuilderAdd(
        this.#handle,
        handle,
        { ...written, ...(label !== undefined && { label }), ...(refOp !== undefined && { refOp }) },
        constraints,
      ),
    );
    this.#length += 1;
    return this;
  }

  /** The schedule of the operations added so far, checked. */
  build(): Schedule {
    return new Schedule(callLayer(() => native.scheduleBuilderBuild(this.#handle)));
  }
}

/** Compiles a schedule of gates into a timed schedule for a device. */
export async function compileToDevice(schedule: Schedule, device: DeviceConfig): Promise<TimedSchedule> {
  const scheduleHandle = checkInstance(schedule, Schedule, 'schedule').handle;
  const deviceHandle = checkInstance(device, DeviceConfig, 'device').handle;
  const timed = await callLayerAsync(() => native.compileToDevice(scheduleHandle, deviceHandle));
  return new TimedSchedule(timed);
}

/**
 * The handle of an operation, or of a schedule done as one.
 *
 * @internal
 */
export function getOperationHandle(operation: Operation | Schedule, name: string): QraceControlOperation {
  if (operation instanceof Schedule) {
    return native.operationSchedule(operation.handle);
  }
  return checkInstance(operation, Operation, name).handle;
}

function writeConstraint(constraint: unknown): QraceControlTimingConstraint {
  checkOptions(constraint, 'a timing constraint', CONSTRAINT_NAMES);
  const { relTime = 0, refSchedulable, refPt, refPtNew } = constraint as TimingConstraint;
  const written = { relTime, refPt: findPoint(refPt), refPtNew: findPoint(refPtNew) };
  return refSchedulable === undefined ? written : { ...written, refSchedulable };
}

/** The number the C ABI has for a point, or 0, which is its default, for none. */
function findPoint(point: ReferencePoint | undefined): number {
  return point === undefined ? 0 : findNumber(REFERENCE_POINTS, point, 'a reference point', 1);
}
