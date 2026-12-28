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

/** Control flow, and what lines operations up in time. */

import { native } from '../native.js';
import { getOperationHandle, Operation, type Schedule } from '../schedule.js';
import { findOptional, make, splitNamed } from './common.js';

/** The names of each enum, in the order of the numbers the C ABI has for them, from 1. */
const LOOP_STRATEGIES = ['realtime', 'unrolled'] as const;
const TRIGGER_OPERATORS = ['or', 'nor', 'and', 'nand', 'xor', 'xnor'] as const;

/** Whether the cluster loops, or the loop is written out. */
export type LoopStrategy = (typeof LOOP_STRATEGIES)[number];
/** How the triggers of a conditional operation are combined. */
export type TriggerOperator = (typeof TRIGGER_OPERATORS)[number];

export interface StretchDelay {
  readonly duration: number;
  readonly stretches: Readonly<Record<string, number>>;
}

const STRETCH_DELAY_NAMES = ['duration', 'stretches'] satisfies readonly (keyof StretchDelay)[];

/** A delay as long as `duration` and each named stretch times its factor. */
export function stretchDelay(options: StretchDelay): Operation {
  return make(options, 'stretchDelay', STRETCH_DELAY_NAMES, ({ duration, stretches }) =>
    native.operationStretchDelay(duration, ...splitNamed(stretches, 'stretches')),
  );
}

/** Lines up what comes after it on every port. */
export function synchronize(): Operation {
  return new Operation(native.operationSynchronize());
}

export interface LoopOperation {
  readonly body: Operation | Schedule;
  readonly repetitions: number;
  readonly strategy?: LoopStrategy;
}

const LOOP_OPERATION_NAMES = [
  'body',
  'repetitions',
  'strategy',
] satisfies readonly (keyof LoopOperation)[];

/** An operation done `repetitions` times. */
export function loopOperation(options: LoopOperation): Operation {
  return make(options, 'loopOperation', LOOP_OPERATION_NAMES, ({ body, repetitions, strategy }) =>
    native.operationLoop(getOperationHandle(body, 'body'), repetitions, findLoopStrategy(strategy)),
  );
}

/**
 * The number the C ABI has for a loop strategy, or 0, which is its default, for none.
 *
 * @internal
 */
export function findLoopStrategy(strategy: LoopStrategy | undefined): number {
  return findOptional(LOOP_STRATEGIES, strategy, 'a loop strategy');
}

export interface SteppedOperation {
  readonly operation: Operation;
  readonly step: number;
}

const STEPPED_OPERATION_NAMES = ['operation', 'step'] satisfies readonly (keyof SteppedOperation)[];

/** A pulse whose amplitude goes up by `step` each time a loop comes to it. */
export function steppedOperation(options: SteppedOperation): Operation {
  return make(options, 'steppedOperation', STEPPED_OPERATION_NAMES, ({ operation, step }) =>
    native.operationStepped(getOperationHandle(operation, 'operation'), step),
  );
}

export interface ConditionalOperation {
  readonly body: Operation | Schedule;
  readonly feedbackTriggerLabel: string;
  readonly otherFeedbackTriggerLabels?: readonly string[];
  readonly feedbackTriggerOperator?: TriggerOperator;
}

const CONDITIONAL_OPERATION_NAMES = [
  'body',
  'feedbackTriggerLabel',
  'otherFeedbackTriggerLabels',
  'feedbackTriggerOperator',
] satisfies readonly (keyof ConditionalOperation)[];

/** An operation done if the triggers of its labels say so. */
export function conditionalOperation(options: ConditionalOperation): Operation {
  return make(
    options,
    'conditionalOperation',
    CONDITIONAL_OPERATION_NAMES,
    ({ body, feedbackTriggerLabel, otherFeedbackTriggerLabels = [], feedbackTriggerOperator }) =>
      native.operationConditional(
        getOperationHandle(body, 'body'),
        [feedbackTriggerLabel, ...otherFeedbackTriggerLabels],
        findOptional(TRIGGER_OPERATORS, feedbackTriggerOperator, 'a trigger operator'),
      ),
  );
}
