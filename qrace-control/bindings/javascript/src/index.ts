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

// A program that does not name the types of `using` gets them with the package.
/// <reference lib="esnext.disposable" preserve="true" />

/** OpenQASM 3 programs compiled for Qblox clusters, and run on them. */

export { compile, type CompileOptions, type Input } from './compile.js';
export {
  ClusterInstructions,
  type CompiledInstructions,
  DeviceConfig,
  HardwareConfig,
} from './documents.js';
export { Cluster, type ConnectOptions, type Identity, type Module } from './cluster.js';
export type {
  AcquisitionProtocol,
  AcquisitionResult,
  BinMode,
  Complex,
  Results,
} from './results.js';
export { RfqontrolError, type ErrorKind } from './errors.js';
export { version } from './native.js';
