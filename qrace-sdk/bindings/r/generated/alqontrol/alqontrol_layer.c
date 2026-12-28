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
//
// Generated from the abi.json of alqontrol by rfqontrol-bindgen. Do not edit.

// Compiled into an R package. R keeps each argument until the call has returned, and frees what
// `R_alloc` gave then. Any call to R may end this function on an error, without a return: what the
// library gives away is therefore put into an R object made before the call, which frees it.

#include <stdbool.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>

#define R_NO_REMAP
#include <R.h>
#include <Rinternals.h>

#include "alqontrol.h"

// The largest whole number up to which a double has every one.
static const double MAX_WHOLE = 9007199254740992.0;

// Gives a value back if it is one value and not several.
static inline SEXP get_only(SEXP value, const char *name) {
    if (Rf_xlength(value) != 1) {
        Rf_error("`%s` must be one value", name);
    }
    return value;
}

// Gives a value back if it is one value, or `NULL` where it may be left out.
static inline SEXP get_only_or_null(SEXP value, const char *name) {
    return Rf_isNull(value) ? value : get_only(value, name);
}

static inline double read_number(SEXP value, R_xlen_t index, const char *name) {
    // A date is a number of R's with a class, and so are others that do not mean the number they hold.
    if (Rf_isObject(value)) {
        Rf_error("`%s` must be a number with no class", name);
    }
    if (Rf_isReal(value) && !R_IsNA(REAL(value)[index])) {
        return REAL(value)[index];
    }
    if (Rf_isInteger(value) && INTEGER(value)[index] != NA_INTEGER) {
        return INTEGER(value)[index];
    }
    Rf_error("`%s` must be a number", name);
}

static inline double read_whole(SEXP value, R_xlen_t index, const char *name, double min, double max) {
    double number = read_number(value, index, name);
    if (!(number >= min && number <= max) || number != (double)(int64_t)number) {
        Rf_error("`%s` must be a whole number from %.0f to %.0f", name, min, max);
    }
    return number;
}

static inline bool read_flag(SEXP value, R_xlen_t index, const char *name) {
    if (!Rf_isLogical(value) || LOGICAL(value)[index] == NA_LOGICAL) {
        Rf_error("`%s` must be TRUE or FALSE", name);
    }
    return LOGICAL(value)[index];
}

static inline const char *read_text(SEXP value, R_xlen_t index, const char *name) {
    if (!Rf_isString(value) || STRING_ELT(value, index) == NA_STRING) {
        Rf_error("`%s` must be a string", name);
    }
    return Rf_translateCharUTF8(STRING_ELT(value, index));
}

static inline const char *read_text_or_null(SEXP value, const char *name) {
    return Rf_isNull(value) ? NULL : read_text(get_only(value, name), 0, name);
}

// The place of a string among those an enum has.
static inline int read_choice(
    SEXP value, R_xlen_t index, const char *name, const char *const *choices, int count) {
    const char *text = read_text(value, index, name);
    for (int choice = 0; choice < count; choice++) {
        if (strcmp(text, choices[choice]) == 0) {
            return choice;
        }
    }
    Rf_error("`%s` cannot be \"%s\"", name, text);
}

// The pointer of a handle, or null for `NULL`: whether it must be given is for the library to say.
static inline void *read_handle(SEXP value, const char *name, const char *type) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    if (TYPEOF(value) != EXTPTRSXP || R_ExternalPtrTag(value) != Rf_install(type)) {
        Rf_error("`%s` must be a handle of the type %s", name, type);
    }
    if (R_ExternalPtrAddr(value) == NULL) {
        Rf_error("`%s` is closed", name);
    }
    return R_ExternalPtrAddr(value);
}

static inline SEXP read_list(SEXP value, const char *name) {
    if (TYPEOF(value) != VECSXP) {
        Rf_error("`%s` must be a list", name);
    }
    return value;
}

// The member of a list by that name, or `NULL`.
static inline SEXP get_member(SEXP list, const char *name) {
    SEXP names = Rf_getAttrib(list, R_NamesSymbol);
    for (R_xlen_t index = 0; index < Rf_xlength(names); index++) {
        if (strcmp(CHAR(STRING_ELT(names, index)), name) == 0) {
            return VECTOR_ELT(list, index);
        }
    }
    return R_NilValue;
}

// Fails if two arrays that go together have not as many values.
static inline void check_count(SEXP array, size_t count, const char *name) {
    if ((size_t)Rf_xlength(array) != count) {
        Rf_error("`%s` must be the count of each array it is of", name);
    }
}

// The length that arrays share, from that of those before one and its own. An empty one is left out, which
// the library sees as null.
static inline size_t share_length(size_t length, SEXP array, const char *name) {
    size_t own_length = (size_t)Rf_xlength(array);
    if (length != 0 && own_length != 0 && own_length != length) {
        Rf_error("the arrays that `%s` counts differ in length: %.0f and %.0f", name, (double)length,
                 (double)own_length);
    }
    return own_length == 0 ? length : own_length;
}

static inline void check_most(SEXP array, size_t most, const char *name) {
    if ((size_t)Rf_xlength(array) > most) {
        Rf_error("`%s` must have at most %.0f values", name, (double)most);
    }
}

// An object of R that frees what is put into it once nothing holds it.
static inline SEXP make_owner(const char *type, R_CFinalizer_t free_content) {
    SEXP owner = PROTECT(R_MakeExternalPtr(NULL, Rf_install(type), R_NilValue));
    R_RegisterCFinalizerEx(owner, free_content, TRUE);
    UNPROTECT(1);
    return owner;
}

static inline double get_exact(double number) {
    if (number > MAX_WHOLE || number < -MAX_WHOLE) {
        Rf_error("the library gave %.0f, which is too large for a number of R to be exact", number);
    }
    return number;
}

static inline SEXP make_string(const char *text) {
    return text == NULL ? NA_STRING : Rf_mkCharCE(text, CE_UTF8);
}

static inline SEXP make_text(const char *text) {
    return text == NULL ? R_NilValue : Rf_ScalarString(make_string(text));
}

// A copy of a text of the library, which the caller frees, or null.
static inline char *copy_text(const char *text) {
    return text == NULL ? NULL : strdup(text);
}

static inline AlqEntanglement read_AlqEntanglement(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"reverse_linear", "linear", "circular", "full"};
    static const AlqEntanglement variants[] = {ALQ_ENTANGLEMENT_REVERSE_LINEAR, ALQ_ENTANGLEMENT_LINEAR, ALQ_ENTANGLEMENT_CIRCULAR, ALQ_ENTANGLEMENT_FULL};
    return variants[read_choice(value, index, name, choices, 4)];
}

static inline const char *get_AlqEntanglement_name(AlqEntanglement variant) {
    switch (variant) {
    case ALQ_ENTANGLEMENT_REVERSE_LINEAR: return "reverse_linear";
    case ALQ_ENTANGLEMENT_LINEAR: return "linear";
    case ALQ_ENTANGLEMENT_CIRCULAR: return "circular";
    case ALQ_ENTANGLEMENT_FULL: return "full";
    }
    Rf_error("the library gave %d, which is no AlqEntanglement: it is of another version", (int)variant);
}

static inline AlqJobStatus read_AlqJobStatus(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"queued", "running", "done", "cancelled", "failed"};
    static const AlqJobStatus variants[] = {ALQ_JOB_QUEUED, ALQ_JOB_RUNNING, ALQ_JOB_DONE, ALQ_JOB_CANCELLED, ALQ_JOB_FAILED};
    return variants[read_choice(value, index, name, choices, 5)];
}

static inline const char *get_AlqJobStatus_name(AlqJobStatus variant) {
    switch (variant) {
    case ALQ_JOB_QUEUED: return "queued";
    case ALQ_JOB_RUNNING: return "running";
    case ALQ_JOB_DONE: return "done";
    case ALQ_JOB_CANCELLED: return "cancelled";
    case ALQ_JOB_FAILED: return "failed";
    }
    Rf_error("the library gave %d, which is no AlqJobStatus: it is of another version", (int)variant);
}

static inline const char *get_AlqStatus_name(AlqStatus variant) {
    switch (variant) {
    case ALQ_OK: return "ok";
    case ALQ_CONNECTION_ERROR: return "connection_error";
    case ALQ_TIMEOUT: return "timeout";
    case ALQ_BACKEND_ERROR: return "backend_error";
    case ALQ_UNSUPPORTED: return "unsupported";
    case ALQ_INVALID_INPUT: return "invalid_input";
    case ALQ_INTERNAL_ERROR: return "internal_error";
    }
    Rf_error("the library gave %d, which is no AlqStatus: it is of another version", (int)variant);
}

static inline AlqTheme read_AlqTheme(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"light", "dark"};
    static const AlqTheme variants[] = {ALQ_THEME_LIGHT, ALQ_THEME_DARK};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_AlqTheme_name(AlqTheme variant) {
    switch (variant) {
    case ALQ_THEME_LIGHT: return "light";
    case ALQ_THEME_DARK: return "dark";
    }
    Rf_error("the library gave %d, which is no AlqTheme: it is of another version", (int)variant);
}

static inline const char *const *read_text_array(SEXP array, const char *name);
static inline const uint64_t *read_uint64_array(SEXP array, const char *name);
static inline const double *read_double_array(SEXP array, const char *name);
static inline const size_t *read_size_array(SEXP array, const char *name);
static inline const AlqComplex *read_AlqComplex_array(SEXP array, const char *name);
static inline const AlqCoupling *read_AlqCoupling_array(SEXP array, const char *name);
static inline SEXP make_size_array(const size_t *values, size_t count);
static inline SEXP make_double_array(const double *values, size_t count);
static inline SEXP make_uint64_array(const uint64_t *values, size_t count);
static inline SEXP make_AlqComplex_array(const AlqComplex *values, size_t count);
static inline SEXP make_AlqBackendInfo(const AlqBackendInfo *native);
static inline AlqComplex read_AlqComplex(SEXP list, const char *name);
static inline SEXP make_AlqComplex(const AlqComplex *native);
static inline SEXP make_AlqCount(const AlqCount *native);
static inline AlqCoupling read_AlqCoupling(SEXP list, const char *name);
static inline SEXP make_AlqCoupling(const AlqCoupling *native);
static inline SEXP make_AlqPauliTerm(const AlqPauliTerm *native);
static inline SEXP make_AlqRegister(const AlqRegister *native);

static inline const char *const *read_text_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    const char * *values = (const char * *)R_alloc((size_t)Rf_xlength(array), sizeof(const char *));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_text(array, index, name);
    }
    return values;
}

static inline const uint64_t *read_uint64_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    uint64_t *values = (uint64_t *)R_alloc((size_t)Rf_xlength(array), sizeof(uint64_t));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = (uint64_t)read_whole(array, index, name, 0, MAX_WHOLE);
    }
    return values;
}

static inline const double *read_double_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    double *values = (double *)R_alloc((size_t)Rf_xlength(array), sizeof(double));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_number(array, index, name);
    }
    return values;
}

static inline const size_t *read_size_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    size_t *values = (size_t *)R_alloc((size_t)Rf_xlength(array), sizeof(size_t));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = (size_t)read_whole(array, index, name, 0, MAX_WHOLE);
    }
    return values;
}

static inline const AlqComplex *read_AlqComplex_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    AlqComplex *values = (AlqComplex *)R_alloc((size_t)Rf_xlength(array), sizeof(AlqComplex));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_AlqComplex(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const AlqCoupling *read_AlqCoupling_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    AlqCoupling *values = (AlqCoupling *)R_alloc((size_t)Rf_xlength(array), sizeof(AlqCoupling));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_AlqCoupling(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline SEXP make_size_array(const size_t *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        REAL(array)[index] = get_exact((double)values[index]);
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_double_array(const double *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        REAL(array)[index] = values[index];
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_uint64_array(const uint64_t *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(REALSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        REAL(array)[index] = get_exact((double)values[index]);
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_AlqComplex_array(const AlqComplex *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_AlqComplex(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_AlqBackendInfo(const AlqBackendInfo *native) {
    const char *names[] = {"name", "version", "description", "num_qubits", "is_online", "is_simulator", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_text(native->version));
    SET_VECTOR_ELT(list, 2, make_text(native->description));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(get_exact((double)native->num_qubits)));
    SET_VECTOR_ELT(list, 4, Rf_ScalarLogical(native->is_online));
    SET_VECTOR_ELT(list, 5, Rf_ScalarLogical(native->is_simulator));
    UNPROTECT(1);
    return list;
}

static inline AlqComplex read_AlqComplex(SEXP list, const char *name) {
    read_list(list, name);
    AlqComplex native;
    memset(&native, 0, sizeof(native));
    SEXP re_value = get_member(list, "re");
    SEXP im_value = get_member(list, "im");
    if (!Rf_isNull(re_value)) {
        native.re = read_number(get_only(re_value, "re"), 0, "re");
    }
    if (!Rf_isNull(im_value)) {
        native.im = read_number(get_only(im_value, "im"), 0, "im");
    }
    return native;
}

static inline SEXP make_AlqComplex(const AlqComplex *native) {
    const char *names[] = {"re", "im", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(native->re));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->im));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_AlqCount(const AlqCount *native) {
    const char *names[] = {"key", "count", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->key));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(get_exact((double)native->count)));
    UNPROTECT(1);
    return list;
}

static inline AlqCoupling read_AlqCoupling(SEXP list, const char *name) {
    read_list(list, name);
    AlqCoupling native;
    memset(&native, 0, sizeof(native));
    SEXP qubit1_value = get_member(list, "qubit1");
    SEXP qubit2_value = get_member(list, "qubit2");
    if (!Rf_isNull(qubit1_value)) {
        native.qubit1 = (size_t)read_whole(get_only(qubit1_value, "qubit1"), 0, "qubit1", 0, MAX_WHOLE);
    }
    if (!Rf_isNull(qubit2_value)) {
        native.qubit2 = (size_t)read_whole(get_only(qubit2_value, "qubit2"), 0, "qubit2", 0, MAX_WHOLE);
    }
    return native;
}

static inline SEXP make_AlqCoupling(const AlqCoupling *native) {
    const char *names[] = {"qubit1", "qubit2", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(get_exact((double)native->qubit1)));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(get_exact((double)native->qubit2)));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_AlqPauliTerm(const AlqPauliTerm *native) {
    const char *names[] = {"label", "coefficient", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->label));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->coefficient));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_AlqRegister(const AlqRegister *native) {
    const char *names[] = {"name", "size", "is_indexed", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(get_exact((double)native->size)));
    SET_VECTOR_ELT(list, 2, Rf_ScalarLogical(native->is_indexed));
    UNPROTECT(1);
    return list;
}

static SEXP make_failure(AlqStatus status) {
    char *message = copy_text(alq_last_error_message());
    char *detail = NULL;
    double line = alq_last_error_line();
    double column = alq_last_error_column();
    const char *names[] = {"status", "message", "line", "column", "detail", ""};
    SEXP failure = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(failure, 0, make_text(get_AlqStatus_name(status)));
    SET_VECTOR_ELT(failure, 1, make_text(message));
    SET_VECTOR_ELT(failure, 2, Rf_ScalarReal(line));
    SET_VECTOR_ELT(failure, 3, Rf_ScalarReal(column));
    SET_VECTOR_ELT(failure, 4, make_text(detail));
    free(message);
    free(detail);
    Rf_setAttrib(failure, R_ClassSymbol, PROTECT(Rf_mkString("alqontrol_failure")));
    UNPROTECT(2);
    return failure;
}

static void free_text(SEXP owner) {
    char *content = (char *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_free_string(content);
}

static void free_AlqBackend(SEXP owner) {
    AlqBackend *content = (AlqBackend *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_backend_free(content);
}

static SEXP C_alq_backend_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqBackend")) {
        Rf_error("it must be a handle of the type AlqBackend");
    }
    free_AlqBackend(handle);
    return R_NilValue;
}

static void free_AlqBackends(SEXP owner) {
    AlqBackends *content = (AlqBackends *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_backends_free(content);
}

static SEXP C_alq_backends_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqBackends")) {
        Rf_error("it must be a handle of the type AlqBackends");
    }
    free_AlqBackends(handle);
    return R_NilValue;
}

static void free_AlqCircuits(SEXP owner) {
    AlqCircuits *content = (AlqCircuits *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_circuits_free(content);
}

static SEXP C_alq_circuits_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqCircuits")) {
        Rf_error("it must be a handle of the type AlqCircuits");
    }
    free_AlqCircuits(handle);
    return R_NilValue;
}

static void free_AlqCounts(SEXP owner) {
    AlqCounts *content = (AlqCounts *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_counts_free(content);
}

static SEXP C_alq_counts_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqCounts")) {
        Rf_error("it must be a handle of the type AlqCounts");
    }
    free_AlqCounts(handle);
    return R_NilValue;
}

static void free_AlqDrawOptions(SEXP owner) {
    AlqDrawOptions *content = (AlqDrawOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_draw_options_free(content);
}

static SEXP C_alq_draw_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqDrawOptions")) {
        Rf_error("it must be a handle of the type AlqDrawOptions");
    }
    free_AlqDrawOptions(handle);
    return R_NilValue;
}

static void free_AlqFittedCircuit(SEXP owner) {
    AlqFittedCircuit *content = (AlqFittedCircuit *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_fitted_circuit_free(content);
}

static SEXP C_alq_fitted_circuit_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqFittedCircuit")) {
        Rf_error("it must be a handle of the type AlqFittedCircuit");
    }
    free_AlqFittedCircuit(handle);
    return R_NilValue;
}

static void free_AlqGradient(SEXP owner) {
    AlqGradient *content = (AlqGradient *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_gradient_free(content);
}

static SEXP C_alq_gradient_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqGradient")) {
        Rf_error("it must be a handle of the type AlqGradient");
    }
    free_AlqGradient(handle);
    return R_NilValue;
}

static void free_AlqHistogramOptions(SEXP owner) {
    AlqHistogramOptions *content = (AlqHistogramOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_histogram_options_free(content);
}

static SEXP C_alq_histogram_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqHistogramOptions")) {
        Rf_error("it must be a handle of the type AlqHistogramOptions");
    }
    free_AlqHistogramOptions(handle);
    return R_NilValue;
}

static void free_AlqInstructions(SEXP owner) {
    AlqInstructions *content = (AlqInstructions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_instructions_free(content);
}

static SEXP C_alq_instructions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqInstructions")) {
        Rf_error("it must be a handle of the type AlqInstructions");
    }
    free_AlqInstructions(handle);
    return R_NilValue;
}

static void free_AlqJob(SEXP owner) {
    AlqJob *content = (AlqJob *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_job_free(content);
}

static SEXP C_alq_job_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqJob")) {
        Rf_error("it must be a handle of the type AlqJob");
    }
    free_AlqJob(handle);
    return R_NilValue;
}

static void free_AlqJobResult(SEXP owner) {
    AlqJobResult *content = (AlqJobResult *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_job_result_free(content);
}

static SEXP C_alq_job_result_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqJobResult")) {
        Rf_error("it must be a handle of the type AlqJobResult");
    }
    free_AlqJobResult(handle);
    return R_NilValue;
}

static void free_AlqLatexOptions(SEXP owner) {
    AlqLatexOptions *content = (AlqLatexOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_latex_options_free(content);
}

static SEXP C_alq_latex_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqLatexOptions")) {
        Rf_error("it must be a handle of the type AlqLatexOptions");
    }
    free_AlqLatexOptions(handle);
    return R_NilValue;
}

static void free_AlqMeasuredBits(SEXP owner) {
    AlqMeasuredBits *content = (AlqMeasuredBits *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_measured_bits_free(content);
}

static SEXP C_alq_measured_bits_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqMeasuredBits")) {
        Rf_error("it must be a handle of the type AlqMeasuredBits");
    }
    free_AlqMeasuredBits(handle);
    return R_NilValue;
}

static void free_AlqMeasuredState(SEXP owner) {
    AlqMeasuredState *content = (AlqMeasuredState *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_measured_state_free(content);
}

static SEXP C_alq_measured_state_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqMeasuredState")) {
        Rf_error("it must be a handle of the type AlqMeasuredState");
    }
    free_AlqMeasuredState(handle);
    return R_NilValue;
}

static void free_AlqNoiseModel(SEXP owner) {
    AlqNoiseModel *content = (AlqNoiseModel *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_noise_model_free(content);
}

static SEXP C_alq_noise_model_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqNoiseModel")) {
        Rf_error("it must be a handle of the type AlqNoiseModel");
    }
    free_AlqNoiseModel(handle);
    return R_NilValue;
}

static void free_AlqProvider(SEXP owner) {
    AlqProvider *content = (AlqProvider *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_provider_free(content);
}

static SEXP C_alq_provider_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqProvider")) {
        Rf_error("it must be a handle of the type AlqProvider");
    }
    free_AlqProvider(handle);
    return R_NilValue;
}

static void free_AlqQuantumCircuit(SEXP owner) {
    AlqQuantumCircuit *content = (AlqQuantumCircuit *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_quantum_circuit_free(content);
}

static SEXP C_alq_quantum_circuit_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqQuantumCircuit")) {
        Rf_error("it must be a handle of the type AlqQuantumCircuit");
    }
    free_AlqQuantumCircuit(handle);
    return R_NilValue;
}

static void free_AlqRunOptions(SEXP owner) {
    AlqRunOptions *content = (AlqRunOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_run_options_free(content);
}

static SEXP C_alq_run_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqRunOptions")) {
        Rf_error("it must be a handle of the type AlqRunOptions");
    }
    free_AlqRunOptions(handle);
    return R_NilValue;
}

static void free_AlqSimulationOptions(SEXP owner) {
    AlqSimulationOptions *content = (AlqSimulationOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_simulation_options_free(content);
}

static SEXP C_alq_simulation_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqSimulationOptions")) {
        Rf_error("it must be a handle of the type AlqSimulationOptions");
    }
    free_AlqSimulationOptions(handle);
    return R_NilValue;
}

static void free_AlqSimulationResult(SEXP owner) {
    AlqSimulationResult *content = (AlqSimulationResult *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_simulation_result_free(content);
}

static SEXP C_alq_simulation_result_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqSimulationResult")) {
        Rf_error("it must be a handle of the type AlqSimulationResult");
    }
    free_AlqSimulationResult(handle);
    return R_NilValue;
}

static void free_AlqSparsePauliOp(SEXP owner) {
    AlqSparsePauliOp *content = (AlqSparsePauliOp *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_sparse_pauli_op_free(content);
}

static SEXP C_alq_sparse_pauli_op_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqSparsePauliOp")) {
        Rf_error("it must be a handle of the type AlqSparsePauliOp");
    }
    free_AlqSparsePauliOp(handle);
    return R_NilValue;
}

static void free_AlqStatevector(SEXP owner) {
    AlqStatevector *content = (AlqStatevector *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_statevector_free(content);
}

static SEXP C_alq_statevector_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqStatevector")) {
        Rf_error("it must be a handle of the type AlqStatevector");
    }
    free_AlqStatevector(handle);
    return R_NilValue;
}

static void free_AlqSvgOptions(SEXP owner) {
    AlqSvgOptions *content = (AlqSvgOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_svg_options_free(content);
}

static SEXP C_alq_svg_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqSvgOptions")) {
        Rf_error("it must be a handle of the type AlqSvgOptions");
    }
    free_AlqSvgOptions(handle);
    return R_NilValue;
}

static void free_AlqTarget(SEXP owner) {
    AlqTarget *content = (AlqTarget *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_target_free(content);
}

static SEXP C_alq_target_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqTarget")) {
        Rf_error("it must be a handle of the type AlqTarget");
    }
    free_AlqTarget(handle);
    return R_NilValue;
}

static void free_AlqTranspileOptions(SEXP owner) {
    AlqTranspileOptions *content = (AlqTranspileOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    alq_transpile_options_free(content);
}

static SEXP C_alq_transpile_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("AlqTranspileOptions")) {
        Rf_error("it must be a handle of the type AlqTranspileOptions");
    }
    free_AlqTranspileOptions(handle);
    return R_NilValue;
}

static SEXP C_alq_adder(SEXP num_state_qubits_value) {
    size_t num_state_qubits_native = (size_t)read_whole(get_only(num_state_qubits_value, "num_state_qubits"), 0, "num_state_qubits", 0, MAX_WHOLE);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_adder(num_state_qubits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_backend_get_info(SEXP backend_value) {
    AlqBackend *backend_native = read_handle(backend_value, "backend", "AlqBackend");
    AlqBackendInfo info_native;
    memset(&info_native, 0, sizeof(info_native));
    AlqStatus status = alq_backend_get_info(backend_native, &info_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqBackendInfo(&info_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_backend_get_target(SEXP backend_value) {
    AlqBackend *backend_native = read_handle(backend_value, "backend", "AlqBackend");
    AlqTarget *target_native = NULL;
    SEXP target_owner = PROTECT(make_owner("AlqTarget", free_AlqTarget));
    AlqStatus status = alq_backend_get_target(backend_native, &target_native);
    R_SetExternalPtrAddr(target_owner, target_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(target_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_backend_run(SEXP backend_value, SEXP circuits_value, SEXP options_value) {
    AlqBackend *backend_native = read_handle(backend_value, "backend", "AlqBackend");
    AlqCircuits *circuits_native = read_handle(circuits_value, "circuits", "AlqCircuits");
    AlqRunOptions *options_native = read_handle(options_value, "options", "AlqRunOptions");
    AlqJob *job_native = NULL;
    SEXP job_owner = PROTECT(make_owner("AlqJob", free_AlqJob));
    AlqStatus status = alq_backend_run(backend_native, circuits_native, options_native, &job_native);
    R_SetExternalPtrAddr(job_owner, job_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(job_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_backends_get_backend(SEXP backends_value, SEXP index_value) {
    AlqBackends *backends_native = read_handle(backends_value, "backends", "AlqBackends");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqBackend *backend_native = NULL;
    SEXP backend_owner = PROTECT(make_owner("AlqBackend", free_AlqBackend));
    AlqStatus status = alq_backends_get_backend(backends_native, index_native, &backend_native);
    R_SetExternalPtrAddr(backend_owner, backend_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(backend_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_backends_get_count(SEXP backends_value) {
    AlqBackends *backends_native = read_handle(backends_value, "backends", "AlqBackends");
    size_t count_native = 0;
    AlqStatus status = alq_backends_get_count(backends_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_circuits_add(SEXP circuits_value, SEXP circuit_value) {
    AlqCircuits *circuits_native = read_handle(circuits_value, "circuits", "AlqCircuits");
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqStatus status = alq_circuits_add(circuits_native, circuit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_circuits_new(void) {
    AlqCircuits *circuits_native = NULL;
    SEXP circuits_owner = PROTECT(make_owner("AlqCircuits", free_AlqCircuits));
    AlqStatus status = alq_circuits_new(&circuits_native);
    R_SetExternalPtrAddr(circuits_owner, circuits_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuits_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_convert_qasm2(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    char *converted_native = NULL;
    SEXP converted_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_convert_qasm2(qasm_native, &converted_native);
    R_SetExternalPtrAddr(converted_owner, converted_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(converted_native));
    free_text(converted_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_counts_from_list(SEXP keys_value, SEXP values_value) {
    const char *const *keys_native = read_text_array(keys_value, "keys");
    size_t key_count_native = 0;
    key_count_native = (size_t)Rf_xlength(keys_value);
    const uint64_t *values_native = read_uint64_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    AlqCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("AlqCounts", free_AlqCounts));
    AlqStatus status = alq_counts_from_list(keys_native, key_count_native, values_native, value_count_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_counts_get(SEXP counts_value, SEXP index_value) {
    AlqCounts *counts_native = read_handle(counts_value, "counts", "AlqCounts");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqCount entry_native;
    memset(&entry_native, 0, sizeof(entry_native));
    AlqStatus status = alq_counts_get(counts_native, index_native, &entry_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqCount(&entry_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_counts_get_count(SEXP counts_value) {
    AlqCounts *counts_native = read_handle(counts_value, "counts", "AlqCounts");
    size_t count_native = 0;
    AlqStatus status = alq_counts_get_count(counts_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_draw(SEXP circuit_value, SEXP options_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqDrawOptions *options_native = read_handle(options_value, "options", "AlqDrawOptions");
    char *drawing_native = NULL;
    SEXP drawing_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_draw(circuit_native, options_native, &drawing_native);
    R_SetExternalPtrAddr(drawing_owner, drawing_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(drawing_native));
    free_text(drawing_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_draw_histogram_svg(SEXP counts_value, SEXP options_value) {
    AlqCounts *counts_native = read_handle(counts_value, "counts", "AlqCounts");
    AlqHistogramOptions *options_native = read_handle(options_value, "options", "AlqHistogramOptions");
    char *svg_native = NULL;
    SEXP svg_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_draw_histogram_svg(counts_native, options_native, &svg_native);
    R_SetExternalPtrAddr(svg_owner, svg_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(svg_native));
    free_text(svg_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_draw_latex(SEXP circuit_value, SEXP options_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqLatexOptions *options_native = read_handle(options_value, "options", "AlqLatexOptions");
    char *latex_native = NULL;
    SEXP latex_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_draw_latex(circuit_native, options_native, &latex_native);
    R_SetExternalPtrAddr(latex_owner, latex_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(latex_native));
    free_text(latex_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_draw_options_new(void) {
    AlqDrawOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("AlqDrawOptions", free_AlqDrawOptions));
    AlqStatus status = alq_draw_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_draw_options_set_fold(SEXP options_value, SEXP fold_value) {
    AlqDrawOptions *options_native = read_handle(options_value, "options", "AlqDrawOptions");
    int32_t fold_native = (int32_t)read_whole(get_only(fold_value, "fold"), 0, "fold", INT32_MIN, INT32_MAX);
    AlqStatus status = alq_draw_options_set_fold(options_native, fold_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_draw_svg(SEXP circuit_value, SEXP options_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqSvgOptions *options_native = read_handle(options_value, "options", "AlqSvgOptions");
    char *svg_native = NULL;
    SEXP svg_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_draw_svg(circuit_native, options_native, &svg_native);
    R_SetExternalPtrAddr(svg_owner, svg_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(svg_native));
    free_text(svg_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_efficient_su2(SEXP num_qubits_value, SEXP entanglement_value, SEXP reps_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    AlqEntanglement entanglement_native = read_AlqEntanglement(get_only(entanglement_value, "entanglement"), 0, "entanglement");
    size_t reps_native = (size_t)read_whole(get_only(reps_value, "reps"), 0, "reps", 0, MAX_WHOLE);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_efficient_su2(num_qubits_native, entanglement_native, reps_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_estimate_expectation_value(SEXP circuit_value, SEXP observable_value, SEXP options_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    AlqSimulationOptions *options_native = read_handle(options_value, "options", "AlqSimulationOptions");
    double value_native = 0;
    AlqStatus status = alq_estimate_expectation_value(circuit_native, observable_native, options_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_fitted_circuit_get_circuit(SEXP fitted_value) {
    AlqFittedCircuit *fitted_native = read_handle(fitted_value, "fitted", "AlqFittedCircuit");
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_fitted_circuit_get_circuit(fitted_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_fitted_circuit_get_final_layout(SEXP fitted_value) {
    AlqFittedCircuit *fitted_native = read_handle(fitted_value, "fitted", "AlqFittedCircuit");
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    AlqStatus status = alq_fitted_circuit_get_final_layout(fitted_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_fitted_circuit_get_initial_layout(SEXP fitted_value) {
    AlqFittedCircuit *fitted_native = read_handle(fitted_value, "fitted", "AlqFittedCircuit");
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    AlqStatus status = alq_fitted_circuit_get_initial_layout(fitted_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_format_qasm(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    char *formatted_native = NULL;
    SEXP formatted_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_format_qasm(qasm_native, &formatted_native);
    R_SetExternalPtrAddr(formatted_owner, formatted_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(formatted_native));
    free_text(formatted_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_get_counts_of_shots(SEXP circuit_value, SEXP measured_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqMeasuredBits *measured_native = read_handle(measured_value, "measured", "AlqMeasuredBits");
    AlqCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("AlqCounts", free_AlqCounts));
    AlqStatus status = alq_get_counts_of_shots(circuit_native, measured_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_get_expectation_value(SEXP circuit_value, SEXP observable_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    double value_native = 0;
    AlqStatus status = alq_get_expectation_value(circuit_native, observable_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_get_expectation_value_of_counts(SEXP counts_value, SEXP observable_value) {
    AlqCounts *counts_native = read_handle(counts_value, "counts", "AlqCounts");
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    double value_native = 0;
    AlqStatus status = alq_get_expectation_value_of_counts(counts_native, observable_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_get_gradient(SEXP circuit_value, SEXP names_value, SEXP values_value, SEXP observable_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    const char *const *names_native = read_text_array(names_value, "names");
    size_t name_count_native = 0;
    name_count_native = (size_t)Rf_xlength(names_value);
    const double *values_native = read_double_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    AlqGradient *gradient_native = NULL;
    SEXP gradient_owner = PROTECT(make_owner("AlqGradient", free_AlqGradient));
    AlqStatus status = alq_get_gradient(circuit_native, names_native, name_count_native, values_native, value_count_native, observable_native, &gradient_native);
    R_SetExternalPtrAddr(gradient_owner, gradient_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(gradient_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_get_statevector(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqStatevector *statevector_native = NULL;
    SEXP statevector_owner = PROTECT(make_owner("AlqStatevector", free_AlqStatevector));
    AlqStatus status = alq_get_statevector(circuit_native, &statevector_native);
    R_SetExternalPtrAddr(statevector_owner, statevector_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(statevector_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_get_version(void) {
    char *version_native = NULL;
    SEXP version_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_get_version(&version_native);
    R_SetExternalPtrAddr(version_owner, version_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(version_native));
    free_text(version_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_gradient_get_values(SEXP gradient_value) {
    AlqGradient *gradient_native = read_handle(gradient_value, "gradient", "AlqGradient");
    const double *values_native = NULL;
    size_t value_count_native = 0;
    AlqStatus status = alq_gradient_get_values(gradient_native, &values_native, &value_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_double_array(values_native, value_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_grover_operator(SEXP oracle_value, SEXP state_preparation_value) {
    AlqQuantumCircuit *oracle_native = read_handle(oracle_value, "oracle", "AlqQuantumCircuit");
    AlqQuantumCircuit *state_preparation_native = read_handle(state_preparation_value, "state_preparation", "AlqQuantumCircuit");
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_grover_operator(oracle_native, state_preparation_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_grover_oracle(SEXP marked_states_value) {
    const char *const *marked_states_native = read_text_array(marked_states_value, "marked_states");
    size_t marked_state_count_native = 0;
    marked_state_count_native = (size_t)Rf_xlength(marked_states_value);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_grover_oracle(marked_states_native, marked_state_count_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_histogram_options_new(void) {
    AlqHistogramOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("AlqHistogramOptions", free_AlqHistogramOptions));
    AlqStatus status = alq_histogram_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_histogram_options_set_scale(SEXP options_value, SEXP scale_value) {
    AlqHistogramOptions *options_native = read_handle(options_value, "options", "AlqHistogramOptions");
    double scale_native = read_number(get_only(scale_value, "scale"), 0, "scale");
    AlqStatus status = alq_histogram_options_set_scale(options_native, scale_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_histogram_options_set_theme(SEXP options_value, SEXP theme_value) {
    AlqHistogramOptions *options_native = read_handle(options_value, "options", "AlqHistogramOptions");
    AlqTheme theme_native = read_AlqTheme(get_only(theme_value, "theme"), 0, "theme");
    AlqStatus status = alq_histogram_options_set_theme(options_native, theme_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_instructions_get_clbits(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const size_t *clbits_native = NULL;
    size_t clbit_count_native = 0;
    AlqStatus status = alq_instructions_get_clbits(instructions_native, index_native, &clbits_native, &clbit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(clbits_native, clbit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_instructions_get_condition_clbits(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const size_t *clbits_native = NULL;
    size_t clbit_count_native = 0;
    AlqStatus status = alq_instructions_get_condition_clbits(instructions_native, index_native, &clbits_native, &clbit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(clbits_native, clbit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_instructions_get_condition_values(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const uint64_t *values_native = NULL;
    size_t value_count_native = 0;
    AlqStatus status = alq_instructions_get_condition_values(instructions_native, index_native, &values_native, &value_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_uint64_array(values_native, value_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_instructions_get_count(SEXP instructions_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t count_native = 0;
    AlqStatus status = alq_instructions_get_count(instructions_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_instructions_get_else_block(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqInstructions *block_native = NULL;
    SEXP block_owner = PROTECT(make_owner("AlqInstructions", free_AlqInstructions));
    AlqStatus status = alq_instructions_get_else_block(instructions_native, index_native, &block_native);
    R_SetExternalPtrAddr(block_owner, block_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(block_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_instructions_get_if_block(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqInstructions *block_native = NULL;
    SEXP block_owner = PROTECT(make_owner("AlqInstructions", free_AlqInstructions));
    AlqStatus status = alq_instructions_get_if_block(instructions_native, index_native, &block_native);
    R_SetExternalPtrAddr(block_owner, block_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(block_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_instructions_get_name(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    AlqStatus status = alq_instructions_get_name(instructions_native, index_native, &name_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(name_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_instructions_get_params(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const double *params_native = NULL;
    size_t param_count_native = 0;
    AlqStatus status = alq_instructions_get_params(instructions_native, index_native, &params_native, &param_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_double_array(params_native, param_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_instructions_get_qubits(SEXP instructions_value, SEXP index_value) {
    AlqInstructions *instructions_native = read_handle(instructions_value, "instructions", "AlqInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    AlqStatus status = alq_instructions_get_qubits(instructions_native, index_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_job_cancel(SEXP job_value) {
    AlqJob *job_native = read_handle(job_value, "job", "AlqJob");
    AlqStatus status = alq_job_cancel(job_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_job_get_id(SEXP job_value) {
    AlqJob *job_native = read_handle(job_value, "job", "AlqJob");
    const char *job_id_native = NULL;
    AlqStatus status = alq_job_get_id(job_native, &job_id_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(job_id_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_job_get_result(SEXP job_value) {
    AlqJob *job_native = read_handle(job_value, "job", "AlqJob");
    AlqJobResult *result_native = NULL;
    SEXP result_owner = PROTECT(make_owner("AlqJobResult", free_AlqJobResult));
    AlqStatus status = alq_job_get_result(job_native, &result_native);
    R_SetExternalPtrAddr(result_owner, result_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(result_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_job_get_status(SEXP job_value) {
    AlqJob *job_native = read_handle(job_value, "job", "AlqJob");
    AlqJobStatus job_status_native = (AlqJobStatus)0;
    AlqStatus status = alq_job_get_status(job_native, &job_status_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(get_AlqJobStatus_name(job_status_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_job_result_get_circuit_count(SEXP result_value) {
    AlqJobResult *result_native = read_handle(result_value, "result", "AlqJobResult");
    size_t count_native = 0;
    AlqStatus status = alq_job_result_get_circuit_count(result_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_job_result_get_counts(SEXP result_value, SEXP index_value) {
    AlqJobResult *result_native = read_handle(result_value, "result", "AlqJobResult");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("AlqCounts", free_AlqCounts));
    AlqStatus status = alq_job_result_get_counts(result_native, index_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_job_result_get_shots(SEXP result_value) {
    AlqJobResult *result_native = read_handle(result_value, "result", "AlqJobResult");
    uint64_t shots_native = 0;
    AlqStatus status = alq_job_result_get_shots(result_native, &shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)shots_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_job_wait(SEXP job_value, SEXP timeout_value) {
    AlqJob *job_native = read_handle(job_value, "job", "AlqJob");
    double timeout_native = read_number(get_only(timeout_value, "timeout"), 0, "timeout");
    AlqJobStatus job_status_native = (AlqJobStatus)0;
    AlqStatus status = alq_job_wait(job_native, timeout_native, &job_status_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(get_AlqJobStatus_name(job_status_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_latex_options_new(void) {
    AlqLatexOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("AlqLatexOptions", free_AlqLatexOptions));
    AlqStatus status = alq_latex_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_latex_options_set_fold(SEXP options_value, SEXP fold_value) {
    AlqLatexOptions *options_native = read_handle(options_value, "options", "AlqLatexOptions");
    int32_t fold_native = (int32_t)read_whole(get_only(fold_value, "fold"), 0, "fold", INT32_MIN, INT32_MAX);
    AlqStatus status = alq_latex_options_set_fold(options_native, fold_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_measured_bits_new(void) {
    AlqMeasuredBits *measured_native = NULL;
    SEXP measured_owner = PROTECT(make_owner("AlqMeasuredBits", free_AlqMeasuredBits));
    AlqStatus status = alq_measured_bits_new(&measured_native);
    R_SetExternalPtrAddr(measured_owner, measured_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(measured_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_measured_bits_set(SEXP measured_value, SEXP name_value, SEXP values_value) {
    AlqMeasuredBits *measured_native = read_handle(measured_value, "measured", "AlqMeasuredBits");
    const char *name_native = read_text_or_null(name_value, "name");
    const double *values_native = read_double_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    AlqStatus status = alq_measured_bits_set(measured_native, name_native, values_native, value_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_measured_state_get_statevector(SEXP measured_value) {
    AlqMeasuredState *measured_native = read_handle(measured_value, "measured", "AlqMeasuredState");
    AlqStatevector *statevector_native = NULL;
    SEXP statevector_owner = PROTECT(make_owner("AlqStatevector", free_AlqStatevector));
    AlqStatus status = alq_measured_state_get_statevector(measured_native, &statevector_native);
    R_SetExternalPtrAddr(statevector_owner, statevector_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(statevector_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_measured_state_get_value(SEXP measured_value) {
    AlqMeasuredState *measured_native = read_handle(measured_value, "measured", "AlqMeasuredState");
    char *value_native = NULL;
    SEXP value_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_measured_state_get_value(measured_native, &value_native);
    R_SetExternalPtrAddr(value_owner, value_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(value_native));
    free_text(value_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_multiplier(SEXP num_state_qubits_value) {
    size_t num_state_qubits_native = (size_t)read_whole(get_only(num_state_qubits_value, "num_state_qubits"), 0, "num_state_qubits", 0, MAX_WHOLE);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_multiplier(num_state_qubits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_noise_model_add_local(SEXP noise_value, SEXP gate_value, SEXP qubits_value, SEXP local_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    const char *gate_native = read_text_or_null(gate_value, "gate");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    AlqNoiseModel *local_native = read_handle(local_value, "local", "AlqNoiseModel");
    AlqStatus status = alq_noise_model_add_local(noise_native, gate_native, qubits_native, qubit_count_native, local_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_new(void) {
    AlqNoiseModel *noise_native = NULL;
    SEXP noise_owner = PROTECT(make_owner("AlqNoiseModel", free_AlqNoiseModel));
    AlqStatus status = alq_noise_model_new(&noise_native);
    R_SetExternalPtrAddr(noise_owner, noise_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(noise_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_noise_model_set_bit_flip(SEXP noise_value, SEXP chance_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    AlqStatus status = alq_noise_model_set_bit_flip(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_set_depolarizing(SEXP noise_value, SEXP chance_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    AlqStatus status = alq_noise_model_set_depolarizing(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_set_depolarizing_pair(SEXP noise_value, SEXP chance_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    AlqStatus status = alq_noise_model_set_depolarizing_pair(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_set_depolarizing_two_qubit(SEXP noise_value, SEXP chance_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    AlqStatus status = alq_noise_model_set_depolarizing_two_qubit(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_set_phase_flip(SEXP noise_value, SEXP chance_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    AlqStatus status = alq_noise_model_set_phase_flip(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_set_readout_0_as_1(SEXP noise_value, SEXP chance_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    AlqStatus status = alq_noise_model_set_readout_0_as_1(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_set_readout_1_as_0(SEXP noise_value, SEXP chance_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    AlqStatus status = alq_noise_model_set_readout_1_as_0(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_noise_model_set_relaxation(SEXP noise_value, SEXP t1_value, SEXP t2_value, SEXP gate_seconds_value) {
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    double t1_native = read_number(get_only(t1_value, "t1"), 0, "t1");
    double t2_native = read_number(get_only(t2_value, "t2"), 0, "t2");
    double gate_seconds_native = read_number(get_only(gate_seconds_value, "gate_seconds"), 0, "gate_seconds");
    AlqStatus status = alq_noise_model_set_relaxation(noise_native, t1_native, t2_native, gate_seconds_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_optimal_num_iterations(SEXP num_solutions_value, SEXP num_qubits_value) {
    uint64_t num_solutions_native = (uint64_t)read_whole(get_only(num_solutions_value, "num_solutions"), 0, "num_solutions", 0, MAX_WHOLE);
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    uint32_t num_iterations_native = 0;
    AlqStatus status = alq_optimal_num_iterations(num_solutions_native, num_qubits_native, &num_iterations_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(num_iterations_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_phase_estimation(SEXP num_evaluation_qubits_value, SEXP unitary_value) {
    size_t num_evaluation_qubits_native = (size_t)read_whole(get_only(num_evaluation_qubits_value, "num_evaluation_qubits"), 0, "num_evaluation_qubits", 0, MAX_WHOLE);
    AlqQuantumCircuit *unitary_native = read_handle(unitary_value, "unitary", "AlqQuantumCircuit");
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_phase_estimation(num_evaluation_qubits_native, unitary_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_prepare_state(SEXP amplitudes_value) {
    const AlqComplex *amplitudes_native = read_AlqComplex_array(amplitudes_value, "amplitudes");
    size_t amplitude_count_native = 0;
    amplitude_count_native = (size_t)Rf_xlength(amplitudes_value);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_prepare_state(amplitudes_native, amplitude_count_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_provider_get_backend(SEXP provider_value, SEXP name_value) {
    AlqProvider *provider_native = read_handle(provider_value, "provider", "AlqProvider");
    const char *name_native = read_text_or_null(name_value, "name");
    AlqBackend *backend_native = NULL;
    SEXP backend_owner = PROTECT(make_owner("AlqBackend", free_AlqBackend));
    AlqStatus status = alq_provider_get_backend(provider_native, name_native, &backend_native);
    R_SetExternalPtrAddr(backend_owner, backend_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(backend_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_provider_get_backends(SEXP provider_value) {
    AlqProvider *provider_native = read_handle(provider_value, "provider", "AlqProvider");
    AlqBackends *backends_native = NULL;
    SEXP backends_owner = PROTECT(make_owner("AlqBackends", free_AlqBackends));
    AlqStatus status = alq_provider_get_backends(provider_native, &backends_native);
    R_SetExternalPtrAddr(backends_owner, backends_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(backends_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_provider_get_for_user(SEXP provider_value, SEXP user_value) {
    AlqProvider *provider_native = read_handle(provider_value, "provider", "AlqProvider");
    const char *user_native = read_text_or_null(user_value, "user");
    AlqProvider *user_provider_native = NULL;
    SEXP user_provider_owner = PROTECT(make_owner("AlqProvider", free_AlqProvider));
    AlqStatus status = alq_provider_get_for_user(provider_native, user_native, &user_provider_native);
    R_SetExternalPtrAddr(user_provider_owner, user_provider_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(user_provider_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_provider_get_job(SEXP provider_value, SEXP job_id_value) {
    AlqProvider *provider_native = read_handle(provider_value, "provider", "AlqProvider");
    const char *job_id_native = read_text_or_null(job_id_value, "job_id");
    AlqJob *job_native = NULL;
    SEXP job_owner = PROTECT(make_owner("AlqJob", free_AlqJob));
    AlqStatus status = alq_provider_get_job(provider_native, job_id_native, &job_native);
    R_SetExternalPtrAddr(job_owner, job_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(job_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_provider_new(SEXP url_value, SEXP token_value) {
    const char *url_native = read_text_or_null(url_value, "url");
    const char *token_native = read_text_or_null(token_value, "token");
    AlqProvider *provider_native = NULL;
    SEXP provider_owner = PROTECT(make_owner("AlqProvider", free_AlqProvider));
    AlqStatus status = alq_provider_new(url_native, token_native, &provider_native);
    R_SetExternalPtrAddr(provider_owner, provider_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(provider_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_provider_new_with_key(SEXP url_value, SEXP client_value, SEXP key_file_value) {
    const char *url_native = read_text_or_null(url_value, "url");
    const char *client_native = read_text_or_null(client_value, "client");
    const char *key_file_native = read_text_or_null(key_file_value, "key_file");
    AlqProvider *provider_native = NULL;
    SEXP provider_owner = PROTECT(make_owner("AlqProvider", free_AlqProvider));
    AlqStatus status = alq_provider_new_with_key(url_native, client_native, key_file_native, &provider_native);
    R_SetExternalPtrAddr(provider_owner, provider_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(provider_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_qaoa_ansatz(SEXP cost_operator_value, SEXP reps_value) {
    AlqSparsePauliOp *cost_operator_native = read_handle(cost_operator_value, "cost_operator", "AlqSparsePauliOp");
    size_t reps_native = (size_t)read_whole(get_only(reps_value, "reps"), 0, "reps", 0, MAX_WHOLE);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_qaoa_ansatz(cost_operator_native, reps_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_qft(SEXP num_qubits_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_qft(num_qubits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_add_classical_register(SEXP circuit_value, SEXP size_value, SEXP name_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t size_native = (size_t)read_whole(get_only(size_value, "size"), 0, "size", 0, MAX_WHOLE);
    const char *name_native = read_text_or_null(name_value, "name");
    AlqStatus status = alq_quantum_circuit_add_classical_register(circuit_native, size_native, name_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_add_quantum_register(SEXP circuit_value, SEXP size_value, SEXP name_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t size_native = (size_t)read_whole(get_only(size_value, "size"), 0, "size", 0, MAX_WHOLE);
    const char *name_native = read_text_or_null(name_value, "name");
    AlqStatus status = alq_quantum_circuit_add_quantum_register(circuit_native, size_native, name_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_append(SEXP circuit_value, SEXP name_value, SEXP params_value, SEXP qubits_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    const char *name_native = read_text_or_null(name_value, "name");
    const double *params_native = read_double_array(params_value, "params");
    size_t param_count_native = 0;
    param_count_native = (size_t)Rf_xlength(params_value);
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    AlqStatus status = alq_quantum_circuit_append(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_append_expressions(SEXP circuit_value, SEXP name_value, SEXP params_value, SEXP qubits_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    const char *name_native = read_text_or_null(name_value, "name");
    const char *const *params_native = read_text_array(params_value, "params");
    size_t param_count_native = 0;
    param_count_native = (size_t)Rf_xlength(params_value);
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    AlqStatus status = alq_quantum_circuit_append_expressions(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_assign_parameters(SEXP circuit_value, SEXP names_value, SEXP values_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    const char *const *names_native = read_text_array(names_value, "names");
    size_t name_count_native = 0;
    name_count_native = (size_t)Rf_xlength(names_value);
    const double *values_native = read_double_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    AlqQuantumCircuit *assigned_native = NULL;
    SEXP assigned_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_assign_parameters(circuit_native, names_native, name_count_native, values_native, value_count_native, &assigned_native);
    R_SetExternalPtrAddr(assigned_owner, assigned_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(assigned_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_barrier(SEXP circuit_value, SEXP qubits_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    AlqStatus status = alq_quantum_circuit_barrier(circuit_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_compose(SEXP circuit_value, SEXP other_value, SEXP qubits_value, SEXP clbits_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqQuantumCircuit *other_native = read_handle(other_value, "other", "AlqQuantumCircuit");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const size_t *clbits_native = read_size_array(clbits_value, "clbits");
    size_t clbit_count_native = 0;
    clbit_count_native = (size_t)Rf_xlength(clbits_value);
    AlqQuantumCircuit *composed_native = NULL;
    SEXP composed_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_compose(circuit_native, other_native, qubits_native, qubit_count_native, clbits_native, clbit_count_native, &composed_native);
    R_SetExternalPtrAddr(composed_owner, composed_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(composed_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_control(SEXP circuit_value, SEXP num_ctrl_qubits_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t num_ctrl_qubits_native = (size_t)read_whole(get_only(num_ctrl_qubits_value, "num_ctrl_qubits"), 0, "num_ctrl_qubits", 0, MAX_WHOLE);
    AlqQuantumCircuit *controlled_native = NULL;
    SEXP controlled_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_control(circuit_native, num_ctrl_qubits_native, &controlled_native);
    R_SetExternalPtrAddr(controlled_owner, controlled_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(controlled_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_copy(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqQuantumCircuit *copy_native = NULL;
    SEXP copy_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_copy(circuit_native, &copy_native);
    R_SetExternalPtrAddr(copy_owner, copy_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(copy_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_count_ops(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("AlqCounts", free_AlqCounts));
    AlqStatus status = alq_quantum_circuit_count_ops(circuit_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_delay(SEXP circuit_value, SEXP duration_value, SEXP qubits_value, SEXP unit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const char *unit_native = read_text_or_null(unit_value, "unit");
    AlqStatus status = alq_quantum_circuit_delay(circuit_native, duration_native, qubits_native, qubit_count_native, unit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_depth(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t depth_native = 0;
    AlqStatus status = alq_quantum_circuit_depth(circuit_native, &depth_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)depth_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_from_qasm(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_from_qasm(qasm_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_from_qasm_file(SEXP path_value) {
    const char *path_native = read_text_or_null(path_value, "path");
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_from_qasm_file(path_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_get_creg(SEXP circuit_value, SEXP index_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqRegister creg_native;
    memset(&creg_native, 0, sizeof(creg_native));
    AlqStatus status = alq_quantum_circuit_get_creg(circuit_native, index_native, &creg_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqRegister(&creg_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_get_creg_count(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t count_native = 0;
    AlqStatus status = alq_quantum_circuit_get_creg_count(circuit_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_get_instructions(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqInstructions *instructions_native = NULL;
    SEXP instructions_owner = PROTECT(make_owner("AlqInstructions", free_AlqInstructions));
    AlqStatus status = alq_quantum_circuit_get_instructions(circuit_native, &instructions_native);
    R_SetExternalPtrAddr(instructions_owner, instructions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(instructions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_get_parameter(SEXP circuit_value, SEXP index_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    AlqStatus status = alq_quantum_circuit_get_parameter(circuit_native, index_native, &name_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(name_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_get_parameter_count(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t count_native = 0;
    AlqStatus status = alq_quantum_circuit_get_parameter_count(circuit_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_get_qreg(SEXP circuit_value, SEXP index_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqRegister qreg_native;
    memset(&qreg_native, 0, sizeof(qreg_native));
    AlqStatus status = alq_quantum_circuit_get_qreg(circuit_native, index_native, &qreg_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqRegister(&qreg_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_get_qreg_count(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t count_native = 0;
    AlqStatus status = alq_quantum_circuit_get_qreg_count(circuit_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_inverse(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqQuantumCircuit *inverse_native = NULL;
    SEXP inverse_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_inverse(circuit_native, &inverse_native);
    R_SetExternalPtrAddr(inverse_owner, inverse_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(inverse_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_measure(SEXP circuit_value, SEXP qubit_value, SEXP clbit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t qubit_native = (size_t)read_whole(get_only(qubit_value, "qubit"), 0, "qubit", 0, MAX_WHOLE);
    size_t clbit_native = (size_t)read_whole(get_only(clbit_value, "clbit"), 0, "clbit", 0, MAX_WHOLE);
    AlqStatus status = alq_quantum_circuit_measure(circuit_native, qubit_native, clbit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_measure_all(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqStatus status = alq_quantum_circuit_measure_all(circuit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_new(SEXP num_qubits_value, SEXP num_clbits_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    size_t num_clbits_native = (size_t)read_whole(get_only(num_clbits_value, "num_clbits"), 0, "num_clbits", 0, MAX_WHOLE);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_new(num_qubits_native, num_clbits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_num_clbits(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t num_clbits_native = 0;
    AlqStatus status = alq_quantum_circuit_num_clbits(circuit_native, &num_clbits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_clbits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_num_qubits(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t num_qubits_native = 0;
    AlqStatus status = alq_quantum_circuit_num_qubits(circuit_native, &num_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_qubits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_power(SEXP circuit_value, SEXP exponent_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    int32_t exponent_native = (int32_t)read_whole(get_only(exponent_value, "exponent"), 0, "exponent", INT32_MIN, INT32_MAX);
    AlqQuantumCircuit *power_native = NULL;
    SEXP power_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_quantum_circuit_power(circuit_native, exponent_native, &power_native);
    R_SetExternalPtrAddr(power_owner, power_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(power_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_quantum_circuit_reset(SEXP circuit_value, SEXP qubit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t qubit_native = (size_t)read_whole(get_only(qubit_value, "qubit"), 0, "qubit", 0, MAX_WHOLE);
    AlqStatus status = alq_quantum_circuit_reset(circuit_native, qubit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_quantum_circuit_size(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    size_t size_native = 0;
    AlqStatus status = alq_quantum_circuit_size(circuit_native, &size_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)size_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_quantum_circuit_to_qasm(SEXP circuit_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    char *qasm_native = NULL;
    SEXP qasm_owner = PROTECT(make_owner("text", free_text));
    AlqStatus status = alq_quantum_circuit_to_qasm(circuit_native, &qasm_native);
    R_SetExternalPtrAddr(qasm_owner, qasm_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(qasm_native));
    free_text(qasm_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_real_amplitudes(SEXP num_qubits_value, SEXP entanglement_value, SEXP reps_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    AlqEntanglement entanglement_native = read_AlqEntanglement(get_only(entanglement_value, "entanglement"), 0, "entanglement");
    size_t reps_native = (size_t)read_whole(get_only(reps_value, "reps"), 0, "reps", 0, MAX_WHOLE);
    AlqQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("AlqQuantumCircuit", free_AlqQuantumCircuit));
    AlqStatus status = alq_real_amplitudes(num_qubits_native, entanglement_native, reps_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_run_options_new(void) {
    AlqRunOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("AlqRunOptions", free_AlqRunOptions));
    AlqStatus status = alq_run_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_run_options_set_shots(SEXP options_value, SEXP shots_value) {
    AlqRunOptions *options_native = read_handle(options_value, "options", "AlqRunOptions");
    uint64_t shots_native = (uint64_t)read_whole(get_only(shots_value, "shots"), 0, "shots", 0, MAX_WHOLE);
    AlqStatus status = alq_run_options_set_shots(options_native, shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_simulate(SEXP circuit_value, SEXP options_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqSimulationOptions *options_native = read_handle(options_value, "options", "AlqSimulationOptions");
    AlqSimulationResult *result_native = NULL;
    SEXP result_owner = PROTECT(make_owner("AlqSimulationResult", free_AlqSimulationResult));
    AlqStatus status = alq_simulate(circuit_native, options_native, &result_native);
    R_SetExternalPtrAddr(result_owner, result_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(result_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_simulation_options_new(void) {
    AlqSimulationOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("AlqSimulationOptions", free_AlqSimulationOptions));
    AlqStatus status = alq_simulation_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_simulation_options_set_max_qubits(SEXP options_value, SEXP max_qubits_value) {
    AlqSimulationOptions *options_native = read_handle(options_value, "options", "AlqSimulationOptions");
    size_t max_qubits_native = (size_t)read_whole(get_only(max_qubits_value, "max_qubits"), 0, "max_qubits", 0, MAX_WHOLE);
    AlqStatus status = alq_simulation_options_set_max_qubits(options_native, max_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_simulation_options_set_noise(SEXP options_value, SEXP noise_value) {
    AlqSimulationOptions *options_native = read_handle(options_value, "options", "AlqSimulationOptions");
    AlqNoiseModel *noise_native = read_handle(noise_value, "noise", "AlqNoiseModel");
    AlqStatus status = alq_simulation_options_set_noise(options_native, noise_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_simulation_options_set_seed(SEXP options_value, SEXP seed_value) {
    AlqSimulationOptions *options_native = read_handle(options_value, "options", "AlqSimulationOptions");
    uint64_t seed_native = (uint64_t)read_whole(get_only(seed_value, "seed"), 0, "seed", 0, MAX_WHOLE);
    AlqStatus status = alq_simulation_options_set_seed(options_native, seed_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_simulation_options_set_shots(SEXP options_value, SEXP shots_value) {
    AlqSimulationOptions *options_native = read_handle(options_value, "options", "AlqSimulationOptions");
    uint64_t shots_native = (uint64_t)read_whole(get_only(shots_value, "shots"), 0, "shots", 0, MAX_WHOLE);
    AlqStatus status = alq_simulation_options_set_shots(options_native, shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_simulation_result_get_counts(SEXP result_value) {
    AlqSimulationResult *result_native = read_handle(result_value, "result", "AlqSimulationResult");
    AlqCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("AlqCounts", free_AlqCounts));
    AlqStatus status = alq_simulation_result_get_counts(result_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_simulation_result_get_seed(SEXP result_value) {
    AlqSimulationResult *result_native = read_handle(result_value, "result", "AlqSimulationResult");
    uint64_t seed_native = 0;
    AlqStatus status = alq_simulation_result_get_seed(result_native, &seed_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)seed_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_simulation_result_get_shots(SEXP result_value) {
    AlqSimulationResult *result_native = read_handle(result_value, "result", "AlqSimulationResult");
    uint64_t shots_native = 0;
    AlqStatus status = alq_simulation_result_get_shots(result_native, &shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)shots_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_sparse_pauli_op_copy(SEXP observable_value) {
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    AlqSparsePauliOp *copy_native = NULL;
    SEXP copy_owner = PROTECT(make_owner("AlqSparsePauliOp", free_AlqSparsePauliOp));
    AlqStatus status = alq_sparse_pauli_op_copy(observable_native, &copy_native);
    R_SetExternalPtrAddr(copy_owner, copy_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(copy_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_sparse_pauli_op_from_list(SEXP labels_value, SEXP coefficients_value) {
    const char *const *labels_native = read_text_array(labels_value, "labels");
    size_t label_count_native = 0;
    label_count_native = (size_t)Rf_xlength(labels_value);
    const double *coefficients_native = read_double_array(coefficients_value, "coefficients");
    size_t coefficient_count_native = 0;
    coefficient_count_native = (size_t)Rf_xlength(coefficients_value);
    AlqSparsePauliOp *observable_native = NULL;
    SEXP observable_owner = PROTECT(make_owner("AlqSparsePauliOp", free_AlqSparsePauliOp));
    AlqStatus status = alq_sparse_pauli_op_from_list(labels_native, label_count_native, coefficients_native, coefficient_count_native, &observable_native);
    R_SetExternalPtrAddr(observable_owner, observable_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(observable_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_sparse_pauli_op_get_term(SEXP observable_value, SEXP index_value) {
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqPauliTerm term_native;
    memset(&term_native, 0, sizeof(term_native));
    AlqStatus status = alq_sparse_pauli_op_get_term(observable_native, index_native, &term_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqPauliTerm(&term_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_sparse_pauli_op_get_term_count(SEXP observable_value) {
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    size_t count_native = 0;
    AlqStatus status = alq_sparse_pauli_op_get_term_count(observable_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_sparse_pauli_op_num_qubits(SEXP observable_value) {
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    size_t num_qubits_native = 0;
    AlqStatus status = alq_sparse_pauli_op_num_qubits(observable_native, &num_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_qubits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_statevector_evolve(SEXP statevector_value, SEXP circuit_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqStatevector *evolved_native = NULL;
    SEXP evolved_owner = PROTECT(make_owner("AlqStatevector", free_AlqStatevector));
    AlqStatus status = alq_statevector_evolve(statevector_native, circuit_native, &evolved_native);
    R_SetExternalPtrAddr(evolved_owner, evolved_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(evolved_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_statevector_expectation_value(SEXP statevector_value, SEXP observable_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    AlqSparsePauliOp *observable_native = read_handle(observable_value, "observable", "AlqSparsePauliOp");
    double value_native = 0;
    AlqStatus status = alq_statevector_expectation_value(statevector_native, observable_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_statevector_from_label(SEXP label_value) {
    const char *label_native = read_text_or_null(label_value, "label");
    AlqStatevector *statevector_native = NULL;
    SEXP statevector_owner = PROTECT(make_owner("AlqStatevector", free_AlqStatevector));
    AlqStatus status = alq_statevector_from_label(label_native, &statevector_native);
    R_SetExternalPtrAddr(statevector_owner, statevector_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(statevector_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_statevector_get_amplitude(SEXP statevector_value, SEXP index_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqComplex amplitude_native;
    memset(&amplitude_native, 0, sizeof(amplitude_native));
    AlqStatus status = alq_statevector_get_amplitude(statevector_native, index_native, &amplitude_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqComplex(&amplitude_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_statevector_get_amplitudes(SEXP statevector_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    const AlqComplex *amplitudes_native = NULL;
    size_t amplitude_count_native = 0;
    AlqStatus status = alq_statevector_get_amplitudes(statevector_native, &amplitudes_native, &amplitude_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqComplex_array(amplitudes_native, amplitude_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_statevector_get_memory_size(SEXP statevector_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    size_t returned = alq_statevector_get_memory_size(statevector_native);
    return Rf_ScalarReal(get_exact((double)returned));
}

static SEXP C_alq_statevector_get_probabilities(SEXP statevector_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    const double *probabilities_native = NULL;
    size_t probabilities_count_native = 0;
    AlqStatus status = alq_statevector_get_probabilities(statevector_native, &probabilities_native, &probabilities_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_double_array(probabilities_native, probabilities_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_statevector_measure(SEXP statevector_value, SEXP qubits_value, SEXP seed_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const uint64_t *seed_native = read_uint64_array(get_only_or_null(seed_value, "seed"), "seed");
    AlqMeasuredState *measured_native = NULL;
    SEXP measured_owner = PROTECT(make_owner("AlqMeasuredState", free_AlqMeasuredState));
    AlqStatus status = alq_statevector_measure(statevector_native, qubits_native, qubit_count_native, seed_native, &measured_native);
    R_SetExternalPtrAddr(measured_owner, measured_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(measured_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_statevector_num_qubits(SEXP statevector_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    size_t num_qubits_native = 0;
    AlqStatus status = alq_statevector_num_qubits(statevector_native, &num_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_qubits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_statevector_sample_counts(SEXP statevector_value, SEXP shots_value, SEXP seed_value) {
    AlqStatevector *statevector_native = read_handle(statevector_value, "statevector", "AlqStatevector");
    uint64_t shots_native = (uint64_t)read_whole(get_only(shots_value, "shots"), 0, "shots", 0, MAX_WHOLE);
    const uint64_t *seed_native = read_uint64_array(get_only_or_null(seed_value, "seed"), "seed");
    AlqCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("AlqCounts", free_AlqCounts));
    AlqStatus status = alq_statevector_sample_counts(statevector_native, shots_native, seed_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_svg_options_new(void) {
    AlqSvgOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("AlqSvgOptions", free_AlqSvgOptions));
    AlqStatus status = alq_svg_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_svg_options_set_fold(SEXP options_value, SEXP fold_value) {
    AlqSvgOptions *options_native = read_handle(options_value, "options", "AlqSvgOptions");
    int32_t fold_native = (int32_t)read_whole(get_only(fold_value, "fold"), 0, "fold", INT32_MIN, INT32_MAX);
    AlqStatus status = alq_svg_options_set_fold(options_native, fold_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_svg_options_set_scale(SEXP options_value, SEXP scale_value) {
    AlqSvgOptions *options_native = read_handle(options_value, "options", "AlqSvgOptions");
    double scale_native = read_number(get_only(scale_value, "scale"), 0, "scale");
    AlqStatus status = alq_svg_options_set_scale(options_native, scale_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_svg_options_set_theme(SEXP options_value, SEXP theme_value) {
    AlqSvgOptions *options_native = read_handle(options_value, "options", "AlqSvgOptions");
    AlqTheme theme_native = read_AlqTheme(get_only(theme_value, "theme"), 0, "theme");
    AlqStatus status = alq_svg_options_set_theme(options_native, theme_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_target_copy(SEXP target_value) {
    AlqTarget *target_native = read_handle(target_value, "target", "AlqTarget");
    AlqTarget *copy_native = NULL;
    SEXP copy_owner = PROTECT(make_owner("AlqTarget", free_AlqTarget));
    AlqStatus status = alq_target_copy(target_native, &copy_native);
    R_SetExternalPtrAddr(copy_owner, copy_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(copy_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_target_from_device_config(SEXP text_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    AlqTarget *target_native = NULL;
    SEXP target_owner = PROTECT(make_owner("AlqTarget", free_AlqTarget));
    AlqStatus status = alq_target_from_device_config(text_native, &target_native);
    R_SetExternalPtrAddr(target_owner, target_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(target_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_target_get_coupling(SEXP target_value, SEXP index_value) {
    AlqTarget *target_native = read_handle(target_value, "target", "AlqTarget");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    AlqCoupling coupling_native;
    memset(&coupling_native, 0, sizeof(coupling_native));
    AlqStatus status = alq_target_get_coupling(target_native, index_native, &coupling_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_AlqCoupling(&coupling_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_target_get_coupling_count(SEXP target_value) {
    AlqTarget *target_native = read_handle(target_value, "target", "AlqTarget");
    size_t count_native = 0;
    AlqStatus status = alq_target_get_coupling_count(target_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_target_get_qubits(SEXP target_value) {
    AlqTarget *target_native = read_handle(target_value, "target", "AlqTarget");
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    AlqStatus status = alq_target_get_qubits(target_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_alq_target_new(SEXP num_qubits_value, SEXP couplings_value, SEXP basis_gates_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    const AlqCoupling *couplings_native = read_AlqCoupling_array(couplings_value, "couplings");
    size_t coupling_count_native = 0;
    coupling_count_native = (size_t)Rf_xlength(couplings_value);
    const char *const *basis_gates_native = read_text_array(basis_gates_value, "basis_gates");
    size_t basis_gate_count_native = 0;
    basis_gate_count_native = (size_t)Rf_xlength(basis_gates_value);
    AlqTarget *target_native = NULL;
    SEXP target_owner = PROTECT(make_owner("AlqTarget", free_AlqTarget));
    AlqStatus status = alq_target_new(num_qubits_native, couplings_native, coupling_count_native, basis_gates_native, basis_gate_count_native, &target_native);
    R_SetExternalPtrAddr(target_owner, target_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(target_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_transpile(SEXP circuit_value, SEXP target_value, SEXP options_value) {
    AlqQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "AlqQuantumCircuit");
    AlqTarget *target_native = read_handle(target_value, "target", "AlqTarget");
    AlqTranspileOptions *options_native = read_handle(options_value, "options", "AlqTranspileOptions");
    AlqFittedCircuit *fitted_native = NULL;
    SEXP fitted_owner = PROTECT(make_owner("AlqFittedCircuit", free_AlqFittedCircuit));
    AlqStatus status = alq_transpile(circuit_native, target_native, options_native, &fitted_native);
    R_SetExternalPtrAddr(fitted_owner, fitted_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(fitted_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_transpile_options_new(void) {
    AlqTranspileOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("AlqTranspileOptions", free_AlqTranspileOptions));
    AlqStatus status = alq_transpile_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_alq_transpile_options_set_initial_layout(SEXP options_value, SEXP qubits_value) {
    AlqTranspileOptions *options_native = read_handle(options_value, "options", "AlqTranspileOptions");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    AlqStatus status = alq_transpile_options_set_initial_layout(options_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_transpile_options_set_optimization_level(SEXP options_value, SEXP level_value) {
    AlqTranspileOptions *options_native = read_handle(options_value, "options", "AlqTranspileOptions");
    uint8_t level_native = (uint8_t)read_whole(get_only(level_value, "level"), 0, "level", 0, UINT8_MAX);
    AlqStatus status = alq_transpile_options_set_optimization_level(options_native, level_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_alq_transpile_options_set_should_reset_qubits(SEXP options_value, SEXP should_reset_qubits_value) {
    AlqTranspileOptions *options_native = read_handle(options_value, "options", "AlqTranspileOptions");
    bool should_reset_qubits_native = read_flag(get_only(should_reset_qubits_value, "should_reset_qubits"), 0, "should_reset_qubits");
    AlqStatus status = alq_transpile_options_set_should_reset_qubits(options_native, should_reset_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

const R_CallMethodDef alqontrol_functions[] = {
    {"C_alq_backend_free", (DL_FUNC)&C_alq_backend_free, 1},
    {"C_alq_backends_free", (DL_FUNC)&C_alq_backends_free, 1},
    {"C_alq_circuits_free", (DL_FUNC)&C_alq_circuits_free, 1},
    {"C_alq_counts_free", (DL_FUNC)&C_alq_counts_free, 1},
    {"C_alq_draw_options_free", (DL_FUNC)&C_alq_draw_options_free, 1},
    {"C_alq_fitted_circuit_free", (DL_FUNC)&C_alq_fitted_circuit_free, 1},
    {"C_alq_gradient_free", (DL_FUNC)&C_alq_gradient_free, 1},
    {"C_alq_histogram_options_free", (DL_FUNC)&C_alq_histogram_options_free, 1},
    {"C_alq_instructions_free", (DL_FUNC)&C_alq_instructions_free, 1},
    {"C_alq_job_free", (DL_FUNC)&C_alq_job_free, 1},
    {"C_alq_job_result_free", (DL_FUNC)&C_alq_job_result_free, 1},
    {"C_alq_latex_options_free", (DL_FUNC)&C_alq_latex_options_free, 1},
    {"C_alq_measured_bits_free", (DL_FUNC)&C_alq_measured_bits_free, 1},
    {"C_alq_measured_state_free", (DL_FUNC)&C_alq_measured_state_free, 1},
    {"C_alq_noise_model_free", (DL_FUNC)&C_alq_noise_model_free, 1},
    {"C_alq_provider_free", (DL_FUNC)&C_alq_provider_free, 1},
    {"C_alq_quantum_circuit_free", (DL_FUNC)&C_alq_quantum_circuit_free, 1},
    {"C_alq_run_options_free", (DL_FUNC)&C_alq_run_options_free, 1},
    {"C_alq_simulation_options_free", (DL_FUNC)&C_alq_simulation_options_free, 1},
    {"C_alq_simulation_result_free", (DL_FUNC)&C_alq_simulation_result_free, 1},
    {"C_alq_sparse_pauli_op_free", (DL_FUNC)&C_alq_sparse_pauli_op_free, 1},
    {"C_alq_statevector_free", (DL_FUNC)&C_alq_statevector_free, 1},
    {"C_alq_svg_options_free", (DL_FUNC)&C_alq_svg_options_free, 1},
    {"C_alq_target_free", (DL_FUNC)&C_alq_target_free, 1},
    {"C_alq_transpile_options_free", (DL_FUNC)&C_alq_transpile_options_free, 1},
    {"C_alq_adder", (DL_FUNC)&C_alq_adder, 1},
    {"C_alq_backend_get_info", (DL_FUNC)&C_alq_backend_get_info, 1},
    {"C_alq_backend_get_target", (DL_FUNC)&C_alq_backend_get_target, 1},
    {"C_alq_backend_run", (DL_FUNC)&C_alq_backend_run, 3},
    {"C_alq_backends_get_backend", (DL_FUNC)&C_alq_backends_get_backend, 2},
    {"C_alq_backends_get_count", (DL_FUNC)&C_alq_backends_get_count, 1},
    {"C_alq_circuits_add", (DL_FUNC)&C_alq_circuits_add, 2},
    {"C_alq_circuits_new", (DL_FUNC)&C_alq_circuits_new, 0},
    {"C_alq_convert_qasm2", (DL_FUNC)&C_alq_convert_qasm2, 1},
    {"C_alq_counts_from_list", (DL_FUNC)&C_alq_counts_from_list, 2},
    {"C_alq_counts_get", (DL_FUNC)&C_alq_counts_get, 2},
    {"C_alq_counts_get_count", (DL_FUNC)&C_alq_counts_get_count, 1},
    {"C_alq_draw", (DL_FUNC)&C_alq_draw, 2},
    {"C_alq_draw_histogram_svg", (DL_FUNC)&C_alq_draw_histogram_svg, 2},
    {"C_alq_draw_latex", (DL_FUNC)&C_alq_draw_latex, 2},
    {"C_alq_draw_options_new", (DL_FUNC)&C_alq_draw_options_new, 0},
    {"C_alq_draw_options_set_fold", (DL_FUNC)&C_alq_draw_options_set_fold, 2},
    {"C_alq_draw_svg", (DL_FUNC)&C_alq_draw_svg, 2},
    {"C_alq_efficient_su2", (DL_FUNC)&C_alq_efficient_su2, 3},
    {"C_alq_estimate_expectation_value", (DL_FUNC)&C_alq_estimate_expectation_value, 3},
    {"C_alq_fitted_circuit_get_circuit", (DL_FUNC)&C_alq_fitted_circuit_get_circuit, 1},
    {"C_alq_fitted_circuit_get_final_layout", (DL_FUNC)&C_alq_fitted_circuit_get_final_layout, 1},
    {"C_alq_fitted_circuit_get_initial_layout", (DL_FUNC)&C_alq_fitted_circuit_get_initial_layout, 1},
    {"C_alq_format_qasm", (DL_FUNC)&C_alq_format_qasm, 1},
    {"C_alq_get_counts_of_shots", (DL_FUNC)&C_alq_get_counts_of_shots, 2},
    {"C_alq_get_expectation_value", (DL_FUNC)&C_alq_get_expectation_value, 2},
    {"C_alq_get_expectation_value_of_counts", (DL_FUNC)&C_alq_get_expectation_value_of_counts, 2},
    {"C_alq_get_gradient", (DL_FUNC)&C_alq_get_gradient, 4},
    {"C_alq_get_statevector", (DL_FUNC)&C_alq_get_statevector, 1},
    {"C_alq_get_version", (DL_FUNC)&C_alq_get_version, 0},
    {"C_alq_gradient_get_values", (DL_FUNC)&C_alq_gradient_get_values, 1},
    {"C_alq_grover_operator", (DL_FUNC)&C_alq_grover_operator, 2},
    {"C_alq_grover_oracle", (DL_FUNC)&C_alq_grover_oracle, 1},
    {"C_alq_histogram_options_new", (DL_FUNC)&C_alq_histogram_options_new, 0},
    {"C_alq_histogram_options_set_scale", (DL_FUNC)&C_alq_histogram_options_set_scale, 2},
    {"C_alq_histogram_options_set_theme", (DL_FUNC)&C_alq_histogram_options_set_theme, 2},
    {"C_alq_instructions_get_clbits", (DL_FUNC)&C_alq_instructions_get_clbits, 2},
    {"C_alq_instructions_get_condition_clbits", (DL_FUNC)&C_alq_instructions_get_condition_clbits, 2},
    {"C_alq_instructions_get_condition_values", (DL_FUNC)&C_alq_instructions_get_condition_values, 2},
    {"C_alq_instructions_get_count", (DL_FUNC)&C_alq_instructions_get_count, 1},
    {"C_alq_instructions_get_else_block", (DL_FUNC)&C_alq_instructions_get_else_block, 2},
    {"C_alq_instructions_get_if_block", (DL_FUNC)&C_alq_instructions_get_if_block, 2},
    {"C_alq_instructions_get_name", (DL_FUNC)&C_alq_instructions_get_name, 2},
    {"C_alq_instructions_get_params", (DL_FUNC)&C_alq_instructions_get_params, 2},
    {"C_alq_instructions_get_qubits", (DL_FUNC)&C_alq_instructions_get_qubits, 2},
    {"C_alq_job_cancel", (DL_FUNC)&C_alq_job_cancel, 1},
    {"C_alq_job_get_id", (DL_FUNC)&C_alq_job_get_id, 1},
    {"C_alq_job_get_result", (DL_FUNC)&C_alq_job_get_result, 1},
    {"C_alq_job_get_status", (DL_FUNC)&C_alq_job_get_status, 1},
    {"C_alq_job_result_get_circuit_count", (DL_FUNC)&C_alq_job_result_get_circuit_count, 1},
    {"C_alq_job_result_get_counts", (DL_FUNC)&C_alq_job_result_get_counts, 2},
    {"C_alq_job_result_get_shots", (DL_FUNC)&C_alq_job_result_get_shots, 1},
    {"C_alq_job_wait", (DL_FUNC)&C_alq_job_wait, 2},
    {"C_alq_latex_options_new", (DL_FUNC)&C_alq_latex_options_new, 0},
    {"C_alq_latex_options_set_fold", (DL_FUNC)&C_alq_latex_options_set_fold, 2},
    {"C_alq_measured_bits_new", (DL_FUNC)&C_alq_measured_bits_new, 0},
    {"C_alq_measured_bits_set", (DL_FUNC)&C_alq_measured_bits_set, 3},
    {"C_alq_measured_state_get_statevector", (DL_FUNC)&C_alq_measured_state_get_statevector, 1},
    {"C_alq_measured_state_get_value", (DL_FUNC)&C_alq_measured_state_get_value, 1},
    {"C_alq_multiplier", (DL_FUNC)&C_alq_multiplier, 1},
    {"C_alq_noise_model_add_local", (DL_FUNC)&C_alq_noise_model_add_local, 4},
    {"C_alq_noise_model_new", (DL_FUNC)&C_alq_noise_model_new, 0},
    {"C_alq_noise_model_set_bit_flip", (DL_FUNC)&C_alq_noise_model_set_bit_flip, 2},
    {"C_alq_noise_model_set_depolarizing", (DL_FUNC)&C_alq_noise_model_set_depolarizing, 2},
    {"C_alq_noise_model_set_depolarizing_pair", (DL_FUNC)&C_alq_noise_model_set_depolarizing_pair, 2},
    {"C_alq_noise_model_set_depolarizing_two_qubit", (DL_FUNC)&C_alq_noise_model_set_depolarizing_two_qubit, 2},
    {"C_alq_noise_model_set_phase_flip", (DL_FUNC)&C_alq_noise_model_set_phase_flip, 2},
    {"C_alq_noise_model_set_readout_0_as_1", (DL_FUNC)&C_alq_noise_model_set_readout_0_as_1, 2},
    {"C_alq_noise_model_set_readout_1_as_0", (DL_FUNC)&C_alq_noise_model_set_readout_1_as_0, 2},
    {"C_alq_noise_model_set_relaxation", (DL_FUNC)&C_alq_noise_model_set_relaxation, 4},
    {"C_alq_optimal_num_iterations", (DL_FUNC)&C_alq_optimal_num_iterations, 2},
    {"C_alq_phase_estimation", (DL_FUNC)&C_alq_phase_estimation, 2},
    {"C_alq_prepare_state", (DL_FUNC)&C_alq_prepare_state, 1},
    {"C_alq_provider_get_backend", (DL_FUNC)&C_alq_provider_get_backend, 2},
    {"C_alq_provider_get_backends", (DL_FUNC)&C_alq_provider_get_backends, 1},
    {"C_alq_provider_get_for_user", (DL_FUNC)&C_alq_provider_get_for_user, 2},
    {"C_alq_provider_get_job", (DL_FUNC)&C_alq_provider_get_job, 2},
    {"C_alq_provider_new", (DL_FUNC)&C_alq_provider_new, 2},
    {"C_alq_provider_new_with_key", (DL_FUNC)&C_alq_provider_new_with_key, 3},
    {"C_alq_qaoa_ansatz", (DL_FUNC)&C_alq_qaoa_ansatz, 2},
    {"C_alq_qft", (DL_FUNC)&C_alq_qft, 1},
    {"C_alq_quantum_circuit_add_classical_register", (DL_FUNC)&C_alq_quantum_circuit_add_classical_register, 3},
    {"C_alq_quantum_circuit_add_quantum_register", (DL_FUNC)&C_alq_quantum_circuit_add_quantum_register, 3},
    {"C_alq_quantum_circuit_append", (DL_FUNC)&C_alq_quantum_circuit_append, 4},
    {"C_alq_quantum_circuit_append_expressions", (DL_FUNC)&C_alq_quantum_circuit_append_expressions, 4},
    {"C_alq_quantum_circuit_assign_parameters", (DL_FUNC)&C_alq_quantum_circuit_assign_parameters, 3},
    {"C_alq_quantum_circuit_barrier", (DL_FUNC)&C_alq_quantum_circuit_barrier, 2},
    {"C_alq_quantum_circuit_compose", (DL_FUNC)&C_alq_quantum_circuit_compose, 4},
    {"C_alq_quantum_circuit_control", (DL_FUNC)&C_alq_quantum_circuit_control, 2},
    {"C_alq_quantum_circuit_copy", (DL_FUNC)&C_alq_quantum_circuit_copy, 1},
    {"C_alq_quantum_circuit_count_ops", (DL_FUNC)&C_alq_quantum_circuit_count_ops, 1},
    {"C_alq_quantum_circuit_delay", (DL_FUNC)&C_alq_quantum_circuit_delay, 4},
    {"C_alq_quantum_circuit_depth", (DL_FUNC)&C_alq_quantum_circuit_depth, 1},
    {"C_alq_quantum_circuit_from_qasm", (DL_FUNC)&C_alq_quantum_circuit_from_qasm, 1},
    {"C_alq_quantum_circuit_from_qasm_file", (DL_FUNC)&C_alq_quantum_circuit_from_qasm_file, 1},
    {"C_alq_quantum_circuit_get_creg", (DL_FUNC)&C_alq_quantum_circuit_get_creg, 2},
    {"C_alq_quantum_circuit_get_creg_count", (DL_FUNC)&C_alq_quantum_circuit_get_creg_count, 1},
    {"C_alq_quantum_circuit_get_instructions", (DL_FUNC)&C_alq_quantum_circuit_get_instructions, 1},
    {"C_alq_quantum_circuit_get_parameter", (DL_FUNC)&C_alq_quantum_circuit_get_parameter, 2},
    {"C_alq_quantum_circuit_get_parameter_count", (DL_FUNC)&C_alq_quantum_circuit_get_parameter_count, 1},
    {"C_alq_quantum_circuit_get_qreg", (DL_FUNC)&C_alq_quantum_circuit_get_qreg, 2},
    {"C_alq_quantum_circuit_get_qreg_count", (DL_FUNC)&C_alq_quantum_circuit_get_qreg_count, 1},
    {"C_alq_quantum_circuit_inverse", (DL_FUNC)&C_alq_quantum_circuit_inverse, 1},
    {"C_alq_quantum_circuit_measure", (DL_FUNC)&C_alq_quantum_circuit_measure, 3},
    {"C_alq_quantum_circuit_measure_all", (DL_FUNC)&C_alq_quantum_circuit_measure_all, 1},
    {"C_alq_quantum_circuit_new", (DL_FUNC)&C_alq_quantum_circuit_new, 2},
    {"C_alq_quantum_circuit_num_clbits", (DL_FUNC)&C_alq_quantum_circuit_num_clbits, 1},
    {"C_alq_quantum_circuit_num_qubits", (DL_FUNC)&C_alq_quantum_circuit_num_qubits, 1},
    {"C_alq_quantum_circuit_power", (DL_FUNC)&C_alq_quantum_circuit_power, 2},
    {"C_alq_quantum_circuit_reset", (DL_FUNC)&C_alq_quantum_circuit_reset, 2},
    {"C_alq_quantum_circuit_size", (DL_FUNC)&C_alq_quantum_circuit_size, 1},
    {"C_alq_quantum_circuit_to_qasm", (DL_FUNC)&C_alq_quantum_circuit_to_qasm, 1},
    {"C_alq_real_amplitudes", (DL_FUNC)&C_alq_real_amplitudes, 3},
    {"C_alq_run_options_new", (DL_FUNC)&C_alq_run_options_new, 0},
    {"C_alq_run_options_set_shots", (DL_FUNC)&C_alq_run_options_set_shots, 2},
    {"C_alq_simulate", (DL_FUNC)&C_alq_simulate, 2},
    {"C_alq_simulation_options_new", (DL_FUNC)&C_alq_simulation_options_new, 0},
    {"C_alq_simulation_options_set_max_qubits", (DL_FUNC)&C_alq_simulation_options_set_max_qubits, 2},
    {"C_alq_simulation_options_set_noise", (DL_FUNC)&C_alq_simulation_options_set_noise, 2},
    {"C_alq_simulation_options_set_seed", (DL_FUNC)&C_alq_simulation_options_set_seed, 2},
    {"C_alq_simulation_options_set_shots", (DL_FUNC)&C_alq_simulation_options_set_shots, 2},
    {"C_alq_simulation_result_get_counts", (DL_FUNC)&C_alq_simulation_result_get_counts, 1},
    {"C_alq_simulation_result_get_seed", (DL_FUNC)&C_alq_simulation_result_get_seed, 1},
    {"C_alq_simulation_result_get_shots", (DL_FUNC)&C_alq_simulation_result_get_shots, 1},
    {"C_alq_sparse_pauli_op_copy", (DL_FUNC)&C_alq_sparse_pauli_op_copy, 1},
    {"C_alq_sparse_pauli_op_from_list", (DL_FUNC)&C_alq_sparse_pauli_op_from_list, 2},
    {"C_alq_sparse_pauli_op_get_term", (DL_FUNC)&C_alq_sparse_pauli_op_get_term, 2},
    {"C_alq_sparse_pauli_op_get_term_count", (DL_FUNC)&C_alq_sparse_pauli_op_get_term_count, 1},
    {"C_alq_sparse_pauli_op_num_qubits", (DL_FUNC)&C_alq_sparse_pauli_op_num_qubits, 1},
    {"C_alq_statevector_evolve", (DL_FUNC)&C_alq_statevector_evolve, 2},
    {"C_alq_statevector_expectation_value", (DL_FUNC)&C_alq_statevector_expectation_value, 2},
    {"C_alq_statevector_from_label", (DL_FUNC)&C_alq_statevector_from_label, 1},
    {"C_alq_statevector_get_amplitude", (DL_FUNC)&C_alq_statevector_get_amplitude, 2},
    {"C_alq_statevector_get_amplitudes", (DL_FUNC)&C_alq_statevector_get_amplitudes, 1},
    {"C_alq_statevector_get_memory_size", (DL_FUNC)&C_alq_statevector_get_memory_size, 1},
    {"C_alq_statevector_get_probabilities", (DL_FUNC)&C_alq_statevector_get_probabilities, 1},
    {"C_alq_statevector_measure", (DL_FUNC)&C_alq_statevector_measure, 3},
    {"C_alq_statevector_num_qubits", (DL_FUNC)&C_alq_statevector_num_qubits, 1},
    {"C_alq_statevector_sample_counts", (DL_FUNC)&C_alq_statevector_sample_counts, 3},
    {"C_alq_svg_options_new", (DL_FUNC)&C_alq_svg_options_new, 0},
    {"C_alq_svg_options_set_fold", (DL_FUNC)&C_alq_svg_options_set_fold, 2},
    {"C_alq_svg_options_set_scale", (DL_FUNC)&C_alq_svg_options_set_scale, 2},
    {"C_alq_svg_options_set_theme", (DL_FUNC)&C_alq_svg_options_set_theme, 2},
    {"C_alq_target_copy", (DL_FUNC)&C_alq_target_copy, 1},
    {"C_alq_target_from_device_config", (DL_FUNC)&C_alq_target_from_device_config, 1},
    {"C_alq_target_get_coupling", (DL_FUNC)&C_alq_target_get_coupling, 2},
    {"C_alq_target_get_coupling_count", (DL_FUNC)&C_alq_target_get_coupling_count, 1},
    {"C_alq_target_get_qubits", (DL_FUNC)&C_alq_target_get_qubits, 1},
    {"C_alq_target_new", (DL_FUNC)&C_alq_target_new, 3},
    {"C_alq_transpile", (DL_FUNC)&C_alq_transpile, 3},
    {"C_alq_transpile_options_new", (DL_FUNC)&C_alq_transpile_options_new, 0},
    {"C_alq_transpile_options_set_initial_layout", (DL_FUNC)&C_alq_transpile_options_set_initial_layout, 2},
    {"C_alq_transpile_options_set_optimization_level", (DL_FUNC)&C_alq_transpile_options_set_optimization_level, 2},
    {"C_alq_transpile_options_set_should_reset_qubits", (DL_FUNC)&C_alq_transpile_options_set_should_reset_qubits, 2},
    {NULL, NULL, 0},
};
