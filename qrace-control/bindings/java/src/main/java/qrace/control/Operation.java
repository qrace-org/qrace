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

package qrace.control;

import qrace.control.QraceControlLayer.QraceControlOperation;

/**
 * One operation of a schedule: a gate, a pulse, an acquisition or a step of control flow. {@link Operations}
 * makes them, and a {@link ScheduleBuilder} places them. Java gives its memory back once nothing holds it.
 */
public final class Operation {
    private final QraceControlOperation handle;

    Operation(QraceControlOperation handle) {
        this.handle = handle;
    }

    QraceControlOperation getHandle() {
        return handle;
    }
}
