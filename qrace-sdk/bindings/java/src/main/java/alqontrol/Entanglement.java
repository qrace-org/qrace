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

package alqontrol;

import alqontrol.generated.AlqEntanglement;

/** Which qubits a layer of an ansatz ties together. */
public enum Entanglement {
    /** Each with the next, the last pair first: what {@link #FULL} does, with fewer gates. */
    REVERSE_LINEAR(AlqEntanglement.REVERSE_LINEAR),

    /** Each with the next, the first pair first. */
    LINEAR(AlqEntanglement.LINEAR),

    /** The last with the first, and then as {@link #LINEAR}. */
    CIRCULAR(AlqEntanglement.CIRCULAR),

    /** Each with every one after it. */
    FULL(AlqEntanglement.FULL);

    /** What the library calls it. */
    final AlqEntanglement nativeEntanglement;

    Entanglement(AlqEntanglement nativeEntanglement) {
        this.nativeEntanglement = nativeEntanglement;
    }
}
