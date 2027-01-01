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

// Tells R which functions of C it may call.

#include <stddef.h>

#include <R_ext/Error.h>
#include <R_ext/Rdynload.h>
#include <R_ext/Visibility.h>

#include "interrupts.h"

#define MAX_FUNCTIONS 256

extern const R_CallMethodDef qrace_control_functions[];
extern const R_CallMethodDef qrace_twin_functions[];

static const R_CallMethodDef interrupt_functions[] = {
    {"C_watch_run", (DL_FUNC)&C_watch_run, 1},
    {"C_watch_ramp", (DL_FUNC)&C_watch_ramp, 1},
    {"C_end_watch", (DL_FUNC)&C_end_watch, 0},
    {NULL, NULL, 0},
};

static int add_functions(R_CallMethodDef *all, int count, const R_CallMethodDef *functions) {
    for (int index = 0; functions[index].name != NULL; index++) {
        if (count == MAX_FUNCTIONS) {
            Rf_error("qrace-control has more than %d functions", MAX_FUNCTIONS);
        }
        all[count++] = functions[index];
    }
    return count;
}

// R calls this when it loads the package.
void attribute_visible R_init_qrace_control(DllInfo *library) {
    // R copies the table, and takes one only.
    R_CallMethodDef all[MAX_FUNCTIONS + 1] = {{NULL, NULL, 0}};
    int count = add_functions(all, 0, qrace_control_functions);
    count = add_functions(all, count, qrace_twin_functions);
    add_functions(all, count, interrupt_functions);
    R_registerRoutines(library, NULL, all, NULL, NULL);
    R_useDynamicSymbols(library, FALSE);
    R_forceSymbols(library, TRUE);
}
