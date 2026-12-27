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
 * What a node measured.
 *
 * @param axes What it stepped through, by name.
 * @param variables What it measured over those, by name.
 * @param attributes What it was run with: a JSON object, as text.
 */
public record Dataset(Map<String, Axis> axes, Map<String, Variable> variables, String attributes) {
}
