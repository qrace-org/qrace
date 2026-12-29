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

// What a worker runs: it reads a chip with the layer at the path it is given, closes it, and ends.

const { workerData } = require('node:worker_threads');

const twin = require(workerData.layerPath);
twin.chipRead(workerData.chip, twin.QraceControlFormat.TOML).close();
