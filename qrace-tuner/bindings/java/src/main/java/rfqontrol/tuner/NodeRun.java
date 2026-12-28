// This code is part of rfqontrol-tuner.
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

package rfqontrol.tuner;

import java.util.Map;

/**
 * What a node measured, and what it found in that.
 *
 * @param node The name of the node.
 * @param dataset What it measured.
 * @param fits What it found of each qubit or coupler that it calibrated, by name.
 * @param failures Why each other one is not calibrated.
 */
public record NodeRun(
        String node,
        Dataset dataset,
        Map<String, Map<String, Fit>> fits,
        Map<String, RfqontrolTunerException> failures) {
}
