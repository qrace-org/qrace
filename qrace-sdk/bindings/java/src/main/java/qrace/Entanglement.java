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

package qrace;

import qrace.generated.QraceEntanglement;

/** Which qubits a layer of an ansatz ties together. */
public enum Entanglement {
    /** Each with the next, the last pair first: what {@link #FULL} does, with fewer gates. */
    REVERSE_LINEAR(QraceEntanglement.REVERSE_LINEAR),

    /** Each with the next, the first pair first. */
    LINEAR(QraceEntanglement.LINEAR),

    /** The last with the first, and then as {@link #LINEAR}. */
    CIRCULAR(QraceEntanglement.CIRCULAR),

    /** Each with every one after it. */
    FULL(QraceEntanglement.FULL);

    /** What the library calls it. */
    final QraceEntanglement nativeEntanglement;

    Entanglement(QraceEntanglement nativeEntanglement) {
        this.nativeEntanglement = nativeEntanglement;
    }
}
