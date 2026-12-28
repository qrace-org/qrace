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

// Tells R which functions of the package it may call: those of the generated layer, and two written by hand.

#include <stddef.h>

#include <R_ext/Error.h>
#include <R_ext/Rdynload.h>
#include <R_ext/Visibility.h>

#include "amplitudes.h"
#include "interrupt.h"

#define MAX_FUNCTIONS 256

extern const R_CallMethodDef alqontrol_functions[];

// R calls this when it loads the package.
void attribute_visible R_init_alqontrol(DllInfo *library) {
    // R copies the table, and takes one only.
    R_CallMethodDef all[MAX_FUNCTIONS + 1] = {
        {"C_copy_amplitudes", (DL_FUNC)&C_copy_amplitudes, 1},
        {"C_check_interrupt", (DL_FUNC)&C_check_interrupt, 0},
    };
    int count = 2;
    for (int index = 0; alqontrol_functions[index].name != NULL; index++) {
        if (count == MAX_FUNCTIONS) {
            Rf_error("alqontrol has more than %d functions", MAX_FUNCTIONS);
        }
        all[count++] = alqontrol_functions[index];
    }
    R_registerRoutines(library, NULL, all, NULL, NULL);
    R_useDynamicSymbols(library, FALSE);
    R_forceSymbols(library, TRUE);
}
