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

/** Acquisitions: what an input measures. */

import { native } from '../native.js';
import { Operation } from '../schedule.js';
import { findOptional, make } from './common.js';

/** The names of each enum, in the order of the numbers the C ABI has for them, from 1. */
const TRIGGER_CONDITIONS = ['less_than', 'greater_than_equal_to'] as const;
const TIME_SOURCES = ['first', 'second', 'last'] as const;
const TIME_REFS = ['start', 'end', 'first', 'timestamp', 'port'] as const;

/** What a count is compared to its threshold by. */
export type TriggerCondition = (typeof TRIGGER_CONDITIONS)[number];
/** Which trigger of a window its time tag is of. */
export type TimeSource = (typeof TIME_SOURCES)[number];
/** What a time tag is counted from. */
export type TimeRef = (typeof TIME_REFS)[number];

export interface IqIntegration {
  readonly port: string;
  readonly clock: string;
  readonly duration?: number;
  readonly acqLabel: string;
  readonly weightsA?: readonly number[];
  readonly weightsB?: readonly number[];
  readonly averageSegmentRepetitions?: boolean;
}

const IQ_INTEGRATION_NAMES = [
  'port',
  'clock',
  'duration',
  'acqLabel',
  'weightsA',
  'weightsB',
  'averageSegmentRepetitions',
] satisfies readonly (keyof IqIntegration)[];

/** Integrates the input into a point of the IQ plane, with weights if given. */
export function iqIntegration(options: IqIntegration): Operation {
  return make(
    options,
    'iqIntegration',
    IQ_INTEGRATION_NAMES,
    ({
      port,
      clock,
      duration = null,
      acqLabel,
      weightsA = [],
      weightsB = [],
      averageSegmentRepetitions = null,
    }) =>
      native.operationIqIntegration(
        port,
        clock,
        duration,
        acqLabel,
        [...weightsA],
        [...weightsB],
        averageSegmentRepetitions,
      ),
  );
}

export interface ThresholdedIqIntegration {
  readonly port: string;
  readonly clock: string;
  readonly duration: number;
  readonly acqLabel: string;
  readonly acqRotation?: number;
  readonly acqThreshold?: number;
  readonly averageSegmentRepetitions?: boolean;
  readonly feedbackTriggerLabel?: string;
}

const THRESHOLDED_IQ_INTEGRATION_NAMES = [
  'port',
  'clock',
  'duration',
  'acqLabel',
  'acqRotation',
  'acqThreshold',
  'averageSegmentRepetitions',
  'feedbackTriggerLabel',
] satisfies readonly (keyof ThresholdedIqIntegration)[];

/** Integrates the input, and says on which side of a threshold the point is. */
export function thresholdedIqIntegration(options: ThresholdedIqIntegration): Operation {
  return make(options, 'thresholdedIqIntegration', THRESHOLDED_IQ_INTEGRATION_NAMES, ({
      port,
      clock,
      duration,
      acqLabel,
      acqRotation = 0,
      acqThreshold = 0,
      averageSegmentRepetitions = null,
      feedbackTriggerLabel = null,
    }) =>
    native.operationThresholdedIqIntegration(
      port,
      clock,
      duration,
      acqLabel,
      acqRotation,
      acqThreshold,
      averageSegmentRepetitions,
      feedbackTriggerLabel,
    ),
  );
}

export interface Trace {
  readonly duration: number;
  readonly port: string;
  readonly clock: string;
  readonly acqLabel: string;
}

const TRACE_NAMES = ['duration', 'port', 'clock', 'acqLabel'] satisfies readonly (keyof Trace)[];

/** Records the raw input. */
export function trace(options: Trace): Operation {
  return make(options, 'trace', TRACE_NAMES, ({ duration, port, clock, acqLabel }) =>
    native.operationTrace(duration, port, clock, acqLabel),
  );
}

export interface TriggerCount {
  readonly port: string;
  readonly clock: string;
  readonly duration: number;
  readonly acqLabel: string;
  readonly averageSegmentRepetitions?: boolean;
  readonly fineStartDelay?: number;
  readonly fineEndDelay?: number;
}

const TRIGGER_COUNT_NAMES = [
  'port',
  'clock',
  'duration',
  'acqLabel',
  'averageSegmentRepetitions',
  'fineStartDelay',
  'fineEndDelay',
] satisfies readonly (keyof TriggerCount)[];

/** Counts the triggers of a window. */
export function triggerCount(options: TriggerCount): Operation {
  return make(options, 'triggerCount', TRIGGER_COUNT_NAMES, ({
      port,
      clock,
      duration,
      acqLabel,
      averageSegmentRepetitions = null,
      fineStartDelay = 0,
      fineEndDelay = 0,
    }) =>
    native.operationTriggerCount(
      port,
      clock,
      duration,
      acqLabel,
      averageSegmentRepetitions,
      fineStartDelay,
      fineEndDelay,
    ),
  );
}

export interface TriggerCountDistribution {
  readonly port: string;
  readonly clock: string;
  readonly duration: number;
  readonly acqLabel: string;
  readonly fineStartDelay?: number;
  readonly fineEndDelay?: number;
}

const TRIGGER_COUNT_DISTRIBUTION_NAMES = [
  'port',
  'clock',
  'duration',
  'acqLabel',
  'fineStartDelay',
  'fineEndDelay',
] satisfies readonly (keyof TriggerCountDistribution)[];

/** Counts the triggers of a window, and how many repetitions had each count. */
export function triggerCountDistribution(options: TriggerCountDistribution): Operation {
  return make(
    options,
    'triggerCountDistribution',
    TRIGGER_COUNT_DISTRIBUTION_NAMES,
    ({ port, clock, duration, acqLabel, fineStartDelay = 0, fineEndDelay = 0 }) =>
      native.operationTriggerCountDistribution(port, clock, duration, acqLabel, fineStartDelay, fineEndDelay),
  );
}

export interface ThresholdedTriggerCount {
  readonly port: string;
  readonly clock: string;
  readonly duration: number;
  readonly threshold: number;
  readonly feedbackTriggerCondition?: TriggerCondition;
  readonly acqLabel: string;
  readonly averageSegmentRepetitions?: boolean;
  readonly feedbackTriggerLabel?: string;
}

const THRESHOLDED_TRIGGER_COUNT_NAMES = [
  'port',
  'clock',
  'duration',
  'threshold',
  'feedbackTriggerCondition',
  'acqLabel',
  'averageSegmentRepetitions',
  'feedbackTriggerLabel',
] satisfies readonly (keyof ThresholdedTriggerCount)[];

/** Counts the triggers of a window, and compares the count to a threshold. */
export function thresholdedTriggerCount(options: ThresholdedTriggerCount): Operation {
  return make(options, 'thresholdedTriggerCount', THRESHOLDED_TRIGGER_COUNT_NAMES, ({
      port,
      clock,
      duration,
      threshold,
      feedbackTriggerCondition,
      acqLabel,
      averageSegmentRepetitions = null,
      feedbackTriggerLabel = null,
    }) =>
    native.operationThresholdedTriggerCount(
      port,
      clock,
      duration,
      threshold,
      findOptional(TRIGGER_CONDITIONS, feedbackTriggerCondition, 'a trigger condition'),
      acqLabel,
      averageSegmentRepetitions,
      feedbackTriggerLabel,
    ),
  );
}

export interface Timetag {
  readonly duration: number;
  readonly port: string;
  readonly clock?: string;
  readonly acqLabel: string;
  readonly averageSegmentRepetitions?: boolean;
  readonly timeSource?: TimeSource;
  readonly timeRef?: TimeRef;
  readonly timeRefPort?: string;
  readonly fineStartDelay?: number;
  readonly fineEndDelay?: number;
}

const TIMETAG_NAMES = [
  'duration',
  'port',
  'clock',
  'acqLabel',
  'averageSegmentRepetitions',
  'timeSource',
  'timeRef',
  'timeRefPort',
  'fineStartDelay',
  'fineEndDelay',
] satisfies readonly (keyof Timetag)[];

/** Records the time of a trigger of a window. */
export function timetag(options: Timetag): Operation {
  return make(options, 'timetag', TIMETAG_NAMES, ({
      duration,
      port,
      clock = null,
      acqLabel,
      averageSegmentRepetitions = null,
      timeSource,
      timeRef,
      timeRefPort = null,
      fineStartDelay = 0,
      fineEndDelay = 0,
    }) =>
    native.operationTimetag(
      duration,
      port,
      clock,
      acqLabel,
      averageSegmentRepetitions,
      findOptional(TIME_SOURCES, timeSource, 'a time source'),
      findOptional(TIME_REFS, timeRef, 'a time reference'),
      timeRefPort,
      fineStartDelay,
      fineEndDelay,
    ),
  );
}

export interface TimetagTrace {
  readonly duration: number;
  readonly port: string;
  readonly clock?: string;
  readonly acqLabel: string;
  readonly timeRef?: TimeRef;
  readonly timeRefPort?: string;
  readonly fineStartDelay?: number;
  readonly fineEndDelay?: number;
}

const TIMETAG_TRACE_NAMES = [
  'duration',
  'port',
  'clock',
  'acqLabel',
  'timeRef',
  'timeRefPort',
  'fineStartDelay',
  'fineEndDelay',
] satisfies readonly (keyof TimetagTrace)[];

/** Records the time of every trigger of a window. */
export function timetagTrace(options: TimetagTrace): Operation {
  return make(options, 'timetagTrace', TIMETAG_TRACE_NAMES, ({
      duration,
      port,
      clock = null,
      acqLabel,
      timeRef,
      timeRefPort = null,
      fineStartDelay = 0,
      fineEndDelay = 0,
    }) =>
    native.operationTimetagTrace(
      duration,
      port,
      clock,
      acqLabel,
      findOptional(TIME_REFS, timeRef, 'a time reference'),
      timeRefPort,
      fineStartDelay,
      fineEndDelay,
    ),
  );
}

export interface Timestamp {
  readonly port: string;
  readonly clock?: string;
}

const TIMESTAMP_NAMES = ['port', 'clock'] satisfies readonly (keyof Timestamp)[];

/** Marks a time that time tags are counted from. */
export function timestamp(options: Timestamp): Operation {
  return make(options, 'timestamp', TIMESTAMP_NAMES, ({ port, clock = null }) =>
    native.operationTimestamp(port, clock),
  );
}
