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

/** What was measured over some axes: a {@link ComplexVariable} for I and Q, or else a {@link RealVariable}. */
public sealed interface Variable permits RealVariable, ComplexVariable {
    /** The names of its axes. The last varies fastest in its values. */
    List<String> axes();

    /** The length of each axis. */
    List<Integer> shape();

    /** What more is known of it, such as its unit: a JSON object, as text. */
    String attributes();
}
