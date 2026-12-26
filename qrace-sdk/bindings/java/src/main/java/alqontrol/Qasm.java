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

import alqontrol.generated.AlqApi;

/** What is done to the text of a program. */
public final class Qasm {
    static {
        NativeLibrary.load();
    }

    private Qasm() {
    }

    /**
     * Writes a program the one way the library writes OpenQASM 3: a statement a line, blocks indented by
     * four spaces. Comments are not kept.
     */
    public static String format(String qasm) {
        return AlqApi.formatQasm(Arguments.checkText(qasm, "qasm"));
    }

    /** Writes an OpenQASM 2 program as OpenQASM 3, each statement on the line it was on. */
    public static String convertQasm2(String qasm) {
        return AlqApi.convertQasm2(Arguments.checkText(qasm, "qasm"));
    }
}
