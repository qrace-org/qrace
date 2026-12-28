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

package rfqontrol;

import rfqontrol.RfqontrolLayer.RfqOperation;

/**
 * One operation of a schedule: a gate, a pulse, an acquisition or a step of control flow. {@link Operations}
 * makes them, and a {@link ScheduleBuilder} places them. Java gives its memory back once nothing holds it.
 */
public final class Operation {
    private final RfqOperation handle;

    Operation(RfqOperation handle) {
        this.handle = handle;
    }

    RfqOperation getHandle() {
        return handle;
    }
}
