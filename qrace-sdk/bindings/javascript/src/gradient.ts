// This code is part of alqontrol.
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

import { checkInstance, checkNamedNumbers } from './arguments.js';
import { QuantumCircuit } from './circuit.js';
import { native } from './native.js';
import { SparsePauliOp } from './observables.js';

/**
 * How fast the value of an observable that a circuit is expected to measure grows with each of
 * its parameters, where they have these values: `getGradient(ansatz, { theta: 0.5 }, energy)`.
 *
 * It is a number a parameter, in the order of `circuit.parameters`. The circuit neither measures
 * nor resets, and is run once forward and once back however many parameters it has.
 */
export async function getGradient(
  circuit: QuantumCircuit,
  values: Record<string, number>,
  observable: SparsePauliOp,
): Promise<Float64Array> {
  using copy = checkInstance(circuit, QuantumCircuit, 'circuit').copy();
  const { names, numbers } = checkNamedNumbers(values, 'values');
  const terms = checkInstance(observable, SparsePauliOp, 'observable').handle;
  using copyOfTerms = native.sparsePauliOpCopy(terms);
  using gradient = await native.getGradient(copy.handle, names, numbers, copyOfTerms);
  return native.gradientGetValues(gradient);
}
