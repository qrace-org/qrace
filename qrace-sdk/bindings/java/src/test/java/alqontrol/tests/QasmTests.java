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

package alqontrol.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;

import alqontrol.Qasm;
import alqontrol.generated.AlqApi;
import org.junit.jupiter.api.Test;

/** What is done to the text of a program. */
class QasmTests {
    @Test
    void a_program_is_formatted() {
        assertEquals("qubit q;\nh q;\n", Qasm.format("qubit   q;h    q;"));
    }

    @Test
    void an_openqasm_2_program_is_written_as_openqasm_3() {
        String converted = Qasm.convertQasm2("OPENQASM 2.0;\ninclude \"qelib1.inc\";");

        assertEquals("OPENQASM 3.0;\ninclude \"stdgates.inc\";", converted);
    }

    @Test
    void the_package_has_the_version_of_the_library() {
        assertEquals(AlqApi.VERSION, System.getProperty("alqontrol.version"));
    }
}
