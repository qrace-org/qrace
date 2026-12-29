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

#include "amplitudes.h"

#include <string.h>

#include "qrace.h"

_Static_assert(sizeof(Rcomplex) == sizeof(QraceComplex), "R and qrace have a complex number of two doubles");

SEXP C_copy_amplitudes(SEXP statevector) {
    // The generated layer makes the handle, and names its type so.
    if (TYPEOF(statevector) != EXTPTRSXP || R_ExternalPtrTag(statevector) != Rf_install("QraceStatevector")) {
        Rf_error("`statevector` must be a handle of the type QraceStatevector");
    }
    if (R_ExternalPtrAddr(statevector) == NULL) {
        Rf_error("`statevector` is closed");
    }
    const QraceComplex *amplitudes = NULL;
    size_t count = 0;
    if (qrace_statevector_get_amplitudes(R_ExternalPtrAddr(statevector), &amplitudes, &count) != QRACE_OK) {
        Rf_error("%s", qrace_last_error_message());
    }
    SEXP copy = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)count));
    memcpy(COMPLEX(copy), amplitudes, count * sizeof(QraceComplex));
    UNPROTECT(1);
    return copy;
}
