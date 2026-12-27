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

import java.util.List;

/**
 * A node of a tune that starts, or that has run.
 *
 * @param node The name of the node.
 * @param elements The qubits or couplers it runs for.
 * @param run What it measured and found once it has run, or null as it starts.
 */
public record Progress(String node, List<String> elements, NodeRun run) {
}
