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
 * Points of the IQ plane measured over some axes.
 *
 * @param axes The names of its axes.
 * @param shape The length of each axis.
 * @param attributes What more is known of it, such as its unit: a JSON object, as text.
 * @param values The points, the last axis varying fastest.
 */
public record ComplexVariable(List<String> axes, List<Integer> shape, String attributes, List<Complex> values)
    implements Variable {
}
