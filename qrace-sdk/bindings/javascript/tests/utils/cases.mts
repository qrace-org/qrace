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


import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

import type { Entanglement, HistogramOptions, SvgOptions } from 'qrace';

const CASES_FOLDER = new URL('../../../cases/', import.meta.url);

/**
 * A circuit, or counts, and what is asked of them: see
 * `crates/interface/c/tests/cases/case.rs`.
 */
export interface Case {
  name: string;
  circuit?: { qubits: number; clbits: number };
  qasm?: string;
  qasm_file?: string;
  algorithm?: Algorithm;
  search?: { num_solutions: number; num_qubits: number };
  is_formatted?: boolean;
  is_converted?: boolean;
  calls?: Call[];
  calls_on_copy?: Call[];
  combinations?: Combination[];
  values?: Record<string, number>;
  drawings?: Drawing[];
  run?: Run;
  fit?: Fit;
  measured?: Record<string, number[]>;
  counts?: [string, number][];
  histogram?: Omit<HistogramOptions, 'shouldShowProbabilities'> & {
    should_show_probabilities?: boolean;
  };
  has_state?: boolean;
  has_expectation_value?: boolean;
  has_gradient?: boolean;
  observable?: [string, number][];
}

/** A ready-made circuit, and its arguments. A circuit among them is a program. */
export interface Algorithm {
  name: string;
  num_qubits?: number;
  unitary?: string;
  marked_states?: string[];
  oracle?: string;
  state_preparation?: string;
  entanglement?: Entanglement;
  reps?: number;
  cost_operator?: [string, number][];
  amplitudes?: [number, number][];
}

/** A method of the circuit, by Qiskit's name, and its arguments. */
export interface Call {
  method: string;
  params?: number[];
  qubits?: number[];
  clbits?: number[];
  unit?: 'ns' | 'us' | 'ms' | 's';
  size?: number;
  name?: string;
}

/** A circuit made of the circuit by a method. What `compose` adds is the program `qasm`. */
export interface Combination {
  method: 'compose' | 'inverse' | 'control' | 'power';
  qasm?: string;
  qubits?: number[];
  clbits?: number[];
  num_ctrl_qubits?: number;
  exponent?: number;
}

export interface Run {
  shots: number;
  seed: number;
  max_qubits?: number;
  noise?: Noise;
}

/** A device, of its parts or from the file `device_config`, and how the circuit is fitted to it. */
export interface Fit {
  num_qubits?: number;
  coupling_map?: [number, number][];
  basis_gates?: string[];
  device_config?: string;
  optimization_level?: number;
  initial_layout?: number[];
  should_reset_qubits?: boolean;
}

export interface Noise {
  bit_flip?: number;
  phase_flip?: number;
  depolarizing?: number;
  depolarizing_two_qubit?: number;
  readout_0_as_1?: number;
  readout_1_as_0?: number;
  relaxation?: { t1: number; t2: number; gate_seconds: number };
}

/** A drawing of the circuit, with options of its own. */
export interface Drawing extends SvgOptions {
  output: 'text' | 'svg' | 'latex';
}

/** What a JSON file of `bindings/cases` has in it. */
export function readCasesFile(name: string) {
  return JSON.parse(readFileSync(new URL(name, CASES_FOLDER), 'utf8'));
}

/** Where a file of `bindings/cases` is. */
export function getCasesPath(name: string): string {
  return fileURLToPath(new URL(name, CASES_FOLDER));
}
