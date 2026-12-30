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

#include "complex_vectors.h"

#include <string.h>

#include "qrace.h"

_Static_assert(sizeof(Rcomplex) == sizeof(QraceComplex), "R and qrace have a complex number of two doubles");

static void *get_pointer(SEXP handle, const char *type);
static void check(QraceStatus status);
static SEXP copy_vector(const QraceComplex *numbers, size_t count);

SEXP C_copy_amplitudes(SEXP statevector) {
    const QraceComplex *amplitudes = NULL;
    size_t count = 0;
    check(qrace_statevector_get_amplitudes(get_pointer(statevector, "QraceStatevector"), &amplitudes, &count));
    return copy_vector(amplitudes, count);
}

SEXP C_copy_points_of_result(SEXP result, SEXP circuit, SEXP measured_bit) {
    const QraceJobResult *pointer = get_pointer(result, "QraceJobResult");
    size_t circuit_index = (size_t)Rf_asReal(circuit);
    size_t bit_index = (size_t)Rf_asReal(measured_bit);
    const QraceComplex *points = NULL;
    size_t count = 0;
    check(qrace_job_result_get_points(pointer, circuit_index, bit_index, &points, &count));
    return copy_vector(points, count);
}

SEXP C_copy_points_of_data(SEXP data, SEXP measurement) {
    const QraceJobData *pointer = get_pointer(data, "QraceJobData");
    const QraceComplex *points = NULL;
    size_t count = 0;
    check(qrace_job_data_get_points(pointer, (size_t)Rf_asReal(measurement), &points, &count));
    return copy_vector(points, count);
}

// The generated layer makes the handles, and names the type of each so.
static void *get_pointer(SEXP handle, const char *type) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install(type)) {
        Rf_error("it must be a handle of the type %s", type);
    }
    if (R_ExternalPtrAddr(handle) == NULL) {
        Rf_error("the %s is closed", type);
    }
    return R_ExternalPtrAddr(handle);
}

static void check(QraceStatus status) {
    if (status != QRACE_OK) {
        Rf_error("%s", qrace_last_error_message());
    }
}

static SEXP copy_vector(const QraceComplex *numbers, size_t count) {
    SEXP copy = PROTECT(Rf_allocVector(CPLXSXP, (R_xlen_t)count));
    if (count > 0) {
        memcpy(COMPLEX(copy), numbers, count * sizeof(QraceComplex));
    }
    UNPROTECT(1);
    return copy;
}
