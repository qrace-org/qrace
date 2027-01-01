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
//
// Generated from the abi.json of qrace by qrace-control-bindgen. Do not edit.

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

#include "qrace.h"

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

static inline QraceEntanglement read_QraceEntanglement(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"reverse_linear", "linear", "circular", "full"};
    static const QraceEntanglement variants[] = {QRACE_ENTANGLEMENT_REVERSE_LINEAR, QRACE_ENTANGLEMENT_LINEAR, QRACE_ENTANGLEMENT_CIRCULAR, QRACE_ENTANGLEMENT_FULL};
    return variants[read_choice(value, index, name, choices, 4)];
}

static inline const char *get_QraceEntanglement_name(QraceEntanglement variant) {
    switch (variant) {
    case QRACE_ENTANGLEMENT_REVERSE_LINEAR: return "reverse_linear";
    case QRACE_ENTANGLEMENT_LINEAR: return "linear";
    case QRACE_ENTANGLEMENT_CIRCULAR: return "circular";
    case QRACE_ENTANGLEMENT_FULL: return "full";
    }
    Rf_error("the library gave %d, which is no QraceEntanglement: it is of another version", (int)variant);
}

static inline QraceJobStatus read_QraceJobStatus(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"queued", "running", "done", "cancelled", "failed"};
    static const QraceJobStatus variants[] = {QRACE_JOB_QUEUED, QRACE_JOB_RUNNING, QRACE_JOB_DONE, QRACE_JOB_CANCELLED, QRACE_JOB_FAILED};
    return variants[read_choice(value, index, name, choices, 5)];
}

static inline const char *get_QraceJobStatus_name(QraceJobStatus variant) {
    switch (variant) {
    case QRACE_JOB_QUEUED: return "queued";
    case QRACE_JOB_RUNNING: return "running";
    case QRACE_JOB_DONE: return "done";
    case QRACE_JOB_CANCELLED: return "cancelled";
    case QRACE_JOB_FAILED: return "failed";
    }
    Rf_error("the library gave %d, which is no QraceJobStatus: it is of another version", (int)variant);
}

static inline QraceMeasLevel read_QraceMeasLevel(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"raw", "kerneled", "classified"};
    static const QraceMeasLevel variants[] = {QRACE_MEAS_RAW, QRACE_MEAS_KERNELED, QRACE_MEAS_CLASSIFIED};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_QraceMeasLevel_name(QraceMeasLevel variant) {
    switch (variant) {
    case QRACE_MEAS_RAW: return "raw";
    case QRACE_MEAS_KERNELED: return "kerneled";
    case QRACE_MEAS_CLASSIFIED: return "classified";
    }
    Rf_error("the library gave %d, which is no QraceMeasLevel: it is of another version", (int)variant);
}

static inline QraceMeasReturnType read_QraceMeasReturnType(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"single", "average"};
    static const QraceMeasReturnType variants[] = {QRACE_MEAS_SINGLE, QRACE_MEAS_AVERAGE};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_QraceMeasReturnType_name(QraceMeasReturnType variant) {
    switch (variant) {
    case QRACE_MEAS_SINGLE: return "single";
    case QRACE_MEAS_AVERAGE: return "average";
    }
    Rf_error("the library gave %d, which is no QraceMeasReturnType: it is of another version", (int)variant);
}

static inline QraceRequestStatus read_QraceRequestStatus(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"pending", "granted", "declined", "withdrawn"};
    static const QraceRequestStatus variants[] = {QRACE_REQUEST_PENDING, QRACE_REQUEST_GRANTED, QRACE_REQUEST_DECLINED, QRACE_REQUEST_WITHDRAWN};
    return variants[read_choice(value, index, name, choices, 4)];
}

static inline const char *get_QraceRequestStatus_name(QraceRequestStatus variant) {
    switch (variant) {
    case QRACE_REQUEST_PENDING: return "pending";
    case QRACE_REQUEST_GRANTED: return "granted";
    case QRACE_REQUEST_DECLINED: return "declined";
    case QRACE_REQUEST_WITHDRAWN: return "withdrawn";
    }
    Rf_error("the library gave %d, which is no QraceRequestStatus: it is of another version", (int)variant);
}

static inline const char *get_QraceStatus_name(QraceStatus variant) {
    switch (variant) {
    case QRACE_OK: return "ok";
    case QRACE_CONNECTION_ERROR: return "connection_error";
    case QRACE_TIMEOUT: return "timeout";
    case QRACE_BACKEND_ERROR: return "backend_error";
    case QRACE_UNSUPPORTED: return "unsupported";
    case QRACE_INVALID_INPUT: return "invalid_input";
    case QRACE_INTERNAL_ERROR: return "internal_error";
    }
    Rf_error("the library gave %d, which is no QraceStatus: it is of another version", (int)variant);
}

static inline QraceTheme read_QraceTheme(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"light", "dark"};
    static const QraceTheme variants[] = {QRACE_THEME_LIGHT, QRACE_THEME_DARK};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_QraceTheme_name(QraceTheme variant) {
    switch (variant) {
    case QRACE_THEME_LIGHT: return "light";
    case QRACE_THEME_DARK: return "dark";
    }
    Rf_error("the library gave %d, which is no QraceTheme: it is of another version", (int)variant);
}

static inline const char *const *read_text_array(SEXP array, const char *name);
static inline const uint64_t *read_uint64_array(SEXP array, const char *name);
static inline const double *read_double_array(SEXP array, const char *name);
static inline const size_t *read_size_array(SEXP array, const char *name);
static inline const QraceComplex *read_QraceComplex_array(SEXP array, const char *name);
static inline const QraceCoupling *read_QraceCoupling_array(SEXP array, const char *name);
static inline SEXP make_size_array(const size_t *values, size_t count);
static inline SEXP make_double_array(const double *values, size_t count);
static inline SEXP make_uint64_array(const uint64_t *values, size_t count);
static inline SEXP make_QraceComplex_array(const QraceComplex *values, size_t count);
static inline SEXP make_QraceBackendInfo(const QraceBackendInfo *native);
static inline SEXP make_QraceBooking(const QraceBooking *native);
static inline SEXP make_QraceBookingRules(const QraceBookingRules *native);
static inline QraceComplex read_QraceComplex(SEXP list, const char *name);
static inline SEXP make_QraceComplex(const QraceComplex *native);
static inline SEXP make_QraceCount(const QraceCount *native);
static inline QraceCoupling read_QraceCoupling(SEXP list, const char *name);
static inline SEXP make_QraceCoupling(const QraceCoupling *native);
static inline SEXP make_QraceJobDataInfo(const QraceJobDataInfo *native);
static inline SEXP make_QraceMeasurement(const QraceMeasurement *native);
static inline SEXP make_QracePauliTerm(const QracePauliTerm *native);
static inline SEXP make_QraceProject(const QraceProject *native);
static inline SEXP make_QraceRegister(const QraceRegister *native);
static inline SEXP make_QraceRequest(const QraceRequest *native);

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

static inline const QraceComplex *read_QraceComplex_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceComplex *values = (QraceComplex *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceComplex));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceComplex(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const QraceCoupling *read_QraceCoupling_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceCoupling *values = (QraceCoupling *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceCoupling));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceCoupling(VECTOR_ELT(array, index), name);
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

static inline SEXP make_QraceComplex_array(const QraceComplex *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_QraceComplex(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_QraceBackendInfo(const QraceBackendInfo *native) {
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

static inline SEXP make_QraceBooking(const QraceBooking *native) {
    const char *names[] = {"id", "user_id", "starts_at", "ends_at", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->id));
    SET_VECTOR_ELT(list, 1, make_text(native->user_id));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->starts_at));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->ends_at));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceBookingRules(const QraceBookingRules *native) {
    const char *names[] = {"min_length", "max_length", "max_per_day", "max_idle_time", "max_days_ahead", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(native->min_length));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->max_length));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(get_exact((double)native->max_per_day)));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->max_idle_time));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(get_exact((double)native->max_days_ahead)));
    UNPROTECT(1);
    return list;
}

static inline QraceComplex read_QraceComplex(SEXP list, const char *name) {
    read_list(list, name);
    QraceComplex native;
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

static inline SEXP make_QraceComplex(const QraceComplex *native) {
    const char *names[] = {"re", "im", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(native->re));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->im));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceCount(const QraceCount *native) {
    const char *names[] = {"key", "count", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->key));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(get_exact((double)native->count)));
    UNPROTECT(1);
    return list;
}

static inline QraceCoupling read_QraceCoupling(SEXP list, const char *name) {
    read_list(list, name);
    QraceCoupling native;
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

static inline SEXP make_QraceCoupling(const QraceCoupling *native) {
    const char *names[] = {"qubit1", "qubit2", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(get_exact((double)native->qubit1)));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(get_exact((double)native->qubit2)));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceJobDataInfo(const QraceJobDataInfo *native) {
    const char *names[] = {"job_id", "meas_level", "meas_return", "shots", "measurement_count", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->job_id));
    SET_VECTOR_ELT(list, 1, make_text(get_QraceMeasLevel_name(native->meas_level)));
    SET_VECTOR_ELT(list, 2, make_text(get_QraceMeasReturnType_name(native->meas_return)));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(get_exact((double)native->shots)));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(get_exact((double)native->measurement_count)));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceMeasurement(const QraceMeasurement *native) {
    const char *names[] = {"circuit", "qubit", "clbit", "frequency", "start", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(get_exact((double)native->circuit)));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(get_exact((double)native->qubit)));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(get_exact((double)native->clbit)));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->frequency));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(native->start));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QracePauliTerm(const QracePauliTerm *native) {
    const char *names[] = {"label", "coefficient", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->label));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->coefficient));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceProject(const QraceProject *native) {
    const char *names[] = {"id", "name", "description", "is_personal", "is_active", "is_pulse_allowed", "qpu_seconds", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->id));
    SET_VECTOR_ELT(list, 1, make_text(native->name));
    SET_VECTOR_ELT(list, 2, make_text(native->description));
    SET_VECTOR_ELT(list, 3, Rf_ScalarLogical(native->is_personal));
    SET_VECTOR_ELT(list, 4, Rf_ScalarLogical(native->is_active));
    SET_VECTOR_ELT(list, 5, Rf_ScalarLogical(native->is_pulse_allowed));
    SET_VECTOR_ELT(list, 6, Rf_ScalarReal(native->qpu_seconds));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceRegister(const QraceRegister *native) {
    const char *names[] = {"name", "size", "is_indexed", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(get_exact((double)native->size)));
    SET_VECTOR_ELT(list, 2, Rf_ScalarLogical(native->is_indexed));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceRequest(const QraceRequest *native) {
    const char *names[] = {"id", "kind", "project_name", "qpu_seconds", "reason", "status", "answer", "granted_qpu_seconds", "created_at", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->id));
    SET_VECTOR_ELT(list, 1, make_text(native->kind));
    SET_VECTOR_ELT(list, 2, make_text(native->project_name));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->qpu_seconds));
    SET_VECTOR_ELT(list, 4, make_text(native->reason));
    SET_VECTOR_ELT(list, 5, make_text(get_QraceRequestStatus_name(native->status)));
    SET_VECTOR_ELT(list, 6, make_text(native->answer));
    SET_VECTOR_ELT(list, 7, Rf_ScalarReal(native->granted_qpu_seconds));
    SET_VECTOR_ELT(list, 8, Rf_ScalarReal(native->created_at));
    UNPROTECT(1);
    return list;
}

static SEXP make_failure(QraceStatus status) {
    char *message = copy_text(qrace_last_error_message());
    char *detail = NULL;
    double line = qrace_last_error_line();
    double column = qrace_last_error_column();
    const char *names[] = {"status", "message", "line", "column", "detail", ""};
    SEXP failure = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(failure, 0, make_text(get_QraceStatus_name(status)));
    SET_VECTOR_ELT(failure, 1, make_text(message));
    SET_VECTOR_ELT(failure, 2, Rf_ScalarReal(line));
    SET_VECTOR_ELT(failure, 3, Rf_ScalarReal(column));
    SET_VECTOR_ELT(failure, 4, make_text(detail));
    free(message);
    free(detail);
    Rf_setAttrib(failure, R_ClassSymbol, PROTECT(Rf_mkString("qrace_failure")));
    UNPROTECT(2);
    return failure;
}

static void free_text(SEXP owner) {
    char *content = (char *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_free_string(content);
}

static void free_QraceBackend(SEXP owner) {
    QraceBackend *content = (QraceBackend *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_backend_free(content);
}

static SEXP C_qrace_backend_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceBackend")) {
        Rf_error("it must be a handle of the type QraceBackend");
    }
    free_QraceBackend(handle);
    return R_NilValue;
}

static void free_QraceBackends(SEXP owner) {
    QraceBackends *content = (QraceBackends *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_backends_free(content);
}

static SEXP C_qrace_backends_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceBackends")) {
        Rf_error("it must be a handle of the type QraceBackends");
    }
    free_QraceBackends(handle);
    return R_NilValue;
}

static void free_QraceBookings(SEXP owner) {
    QraceBookings *content = (QraceBookings *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_bookings_free(content);
}

static SEXP C_qrace_bookings_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceBookings")) {
        Rf_error("it must be a handle of the type QraceBookings");
    }
    free_QraceBookings(handle);
    return R_NilValue;
}

static void free_QraceCircuits(SEXP owner) {
    QraceCircuits *content = (QraceCircuits *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_circuits_free(content);
}

static SEXP C_qrace_circuits_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceCircuits")) {
        Rf_error("it must be a handle of the type QraceCircuits");
    }
    free_QraceCircuits(handle);
    return R_NilValue;
}

static void free_QraceCounts(SEXP owner) {
    QraceCounts *content = (QraceCounts *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_counts_free(content);
}

static SEXP C_qrace_counts_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceCounts")) {
        Rf_error("it must be a handle of the type QraceCounts");
    }
    free_QraceCounts(handle);
    return R_NilValue;
}

static void free_QraceDrawOptions(SEXP owner) {
    QraceDrawOptions *content = (QraceDrawOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_draw_options_free(content);
}

static SEXP C_qrace_draw_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceDrawOptions")) {
        Rf_error("it must be a handle of the type QraceDrawOptions");
    }
    free_QraceDrawOptions(handle);
    return R_NilValue;
}

static void free_QraceFittedCircuit(SEXP owner) {
    QraceFittedCircuit *content = (QraceFittedCircuit *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_fitted_circuit_free(content);
}

static SEXP C_qrace_fitted_circuit_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceFittedCircuit")) {
        Rf_error("it must be a handle of the type QraceFittedCircuit");
    }
    free_QraceFittedCircuit(handle);
    return R_NilValue;
}

static void free_QraceGradient(SEXP owner) {
    QraceGradient *content = (QraceGradient *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_gradient_free(content);
}

static SEXP C_qrace_gradient_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceGradient")) {
        Rf_error("it must be a handle of the type QraceGradient");
    }
    free_QraceGradient(handle);
    return R_NilValue;
}

static void free_QraceHistogramOptions(SEXP owner) {
    QraceHistogramOptions *content = (QraceHistogramOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_histogram_options_free(content);
}

static SEXP C_qrace_histogram_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceHistogramOptions")) {
        Rf_error("it must be a handle of the type QraceHistogramOptions");
    }
    free_QraceHistogramOptions(handle);
    return R_NilValue;
}

static void free_QraceHistogramRuns(SEXP owner) {
    QraceHistogramRuns *content = (QraceHistogramRuns *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_histogram_runs_free(content);
}

static SEXP C_qrace_histogram_runs_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceHistogramRuns")) {
        Rf_error("it must be a handle of the type QraceHistogramRuns");
    }
    free_QraceHistogramRuns(handle);
    return R_NilValue;
}

static void free_QraceInstructions(SEXP owner) {
    QraceInstructions *content = (QraceInstructions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_instructions_free(content);
}

static SEXP C_qrace_instructions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceInstructions")) {
        Rf_error("it must be a handle of the type QraceInstructions");
    }
    free_QraceInstructions(handle);
    return R_NilValue;
}

static void free_QraceJob(SEXP owner) {
    QraceJob *content = (QraceJob *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_job_free(content);
}

static SEXP C_qrace_job_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceJob")) {
        Rf_error("it must be a handle of the type QraceJob");
    }
    free_QraceJob(handle);
    return R_NilValue;
}

static void free_QraceJobData(SEXP owner) {
    QraceJobData *content = (QraceJobData *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_job_data_free(content);
}

static SEXP C_qrace_job_data_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceJobData")) {
        Rf_error("it must be a handle of the type QraceJobData");
    }
    free_QraceJobData(handle);
    return R_NilValue;
}

static void free_QraceJobResult(SEXP owner) {
    QraceJobResult *content = (QraceJobResult *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_job_result_free(content);
}

static SEXP C_qrace_job_result_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceJobResult")) {
        Rf_error("it must be a handle of the type QraceJobResult");
    }
    free_QraceJobResult(handle);
    return R_NilValue;
}

static void free_QraceLatexOptions(SEXP owner) {
    QraceLatexOptions *content = (QraceLatexOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_latex_options_free(content);
}

static SEXP C_qrace_latex_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceLatexOptions")) {
        Rf_error("it must be a handle of the type QraceLatexOptions");
    }
    free_QraceLatexOptions(handle);
    return R_NilValue;
}

static void free_QraceMeasuredBits(SEXP owner) {
    QraceMeasuredBits *content = (QraceMeasuredBits *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_measured_bits_free(content);
}

static SEXP C_qrace_measured_bits_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceMeasuredBits")) {
        Rf_error("it must be a handle of the type QraceMeasuredBits");
    }
    free_QraceMeasuredBits(handle);
    return R_NilValue;
}

static void free_QraceMeasuredState(SEXP owner) {
    QraceMeasuredState *content = (QraceMeasuredState *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_measured_state_free(content);
}

static SEXP C_qrace_measured_state_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceMeasuredState")) {
        Rf_error("it must be a handle of the type QraceMeasuredState");
    }
    free_QraceMeasuredState(handle);
    return R_NilValue;
}

static void free_QraceNoiseModel(SEXP owner) {
    QraceNoiseModel *content = (QraceNoiseModel *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_noise_model_free(content);
}

static SEXP C_qrace_noise_model_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceNoiseModel")) {
        Rf_error("it must be a handle of the type QraceNoiseModel");
    }
    free_QraceNoiseModel(handle);
    return R_NilValue;
}

static void free_QraceProjects(SEXP owner) {
    QraceProjects *content = (QraceProjects *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_projects_free(content);
}

static SEXP C_qrace_projects_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceProjects")) {
        Rf_error("it must be a handle of the type QraceProjects");
    }
    free_QraceProjects(handle);
    return R_NilValue;
}

static void free_QraceProvider(SEXP owner) {
    QraceProvider *content = (QraceProvider *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_provider_free(content);
}

static SEXP C_qrace_provider_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceProvider")) {
        Rf_error("it must be a handle of the type QraceProvider");
    }
    free_QraceProvider(handle);
    return R_NilValue;
}

static void free_QraceQuantumCircuit(SEXP owner) {
    QraceQuantumCircuit *content = (QraceQuantumCircuit *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_quantum_circuit_free(content);
}

static SEXP C_qrace_quantum_circuit_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceQuantumCircuit")) {
        Rf_error("it must be a handle of the type QraceQuantumCircuit");
    }
    free_QraceQuantumCircuit(handle);
    return R_NilValue;
}

static void free_QraceRequests(SEXP owner) {
    QraceRequests *content = (QraceRequests *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_requests_free(content);
}

static SEXP C_qrace_requests_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceRequests")) {
        Rf_error("it must be a handle of the type QraceRequests");
    }
    free_QraceRequests(handle);
    return R_NilValue;
}

static void free_QraceRunOptions(SEXP owner) {
    QraceRunOptions *content = (QraceRunOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_run_options_free(content);
}

static SEXP C_qrace_run_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceRunOptions")) {
        Rf_error("it must be a handle of the type QraceRunOptions");
    }
    free_QraceRunOptions(handle);
    return R_NilValue;
}

static void free_QraceSimulationOptions(SEXP owner) {
    QraceSimulationOptions *content = (QraceSimulationOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_simulation_options_free(content);
}

static SEXP C_qrace_simulation_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceSimulationOptions")) {
        Rf_error("it must be a handle of the type QraceSimulationOptions");
    }
    free_QraceSimulationOptions(handle);
    return R_NilValue;
}

static void free_QraceSimulationResult(SEXP owner) {
    QraceSimulationResult *content = (QraceSimulationResult *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_simulation_result_free(content);
}

static SEXP C_qrace_simulation_result_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceSimulationResult")) {
        Rf_error("it must be a handle of the type QraceSimulationResult");
    }
    free_QraceSimulationResult(handle);
    return R_NilValue;
}

static void free_QraceSparsePauliOp(SEXP owner) {
    QraceSparsePauliOp *content = (QraceSparsePauliOp *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_sparse_pauli_op_free(content);
}

static SEXP C_qrace_sparse_pauli_op_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceSparsePauliOp")) {
        Rf_error("it must be a handle of the type QraceSparsePauliOp");
    }
    free_QraceSparsePauliOp(handle);
    return R_NilValue;
}

static void free_QraceStatevector(SEXP owner) {
    QraceStatevector *content = (QraceStatevector *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_statevector_free(content);
}

static SEXP C_qrace_statevector_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceStatevector")) {
        Rf_error("it must be a handle of the type QraceStatevector");
    }
    free_QraceStatevector(handle);
    return R_NilValue;
}

static void free_QraceSvgOptions(SEXP owner) {
    QraceSvgOptions *content = (QraceSvgOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_svg_options_free(content);
}

static SEXP C_qrace_svg_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceSvgOptions")) {
        Rf_error("it must be a handle of the type QraceSvgOptions");
    }
    free_QraceSvgOptions(handle);
    return R_NilValue;
}

static void free_QraceTarget(SEXP owner) {
    QraceTarget *content = (QraceTarget *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_target_free(content);
}

static SEXP C_qrace_target_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceTarget")) {
        Rf_error("it must be a handle of the type QraceTarget");
    }
    free_QraceTarget(handle);
    return R_NilValue;
}

static void free_QraceTranspileOptions(SEXP owner) {
    QraceTranspileOptions *content = (QraceTranspileOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_transpile_options_free(content);
}

static SEXP C_qrace_transpile_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceTranspileOptions")) {
        Rf_error("it must be a handle of the type QraceTranspileOptions");
    }
    free_QraceTranspileOptions(handle);
    return R_NilValue;
}

static SEXP C_qrace_adder(SEXP num_state_qubits_value) {
    size_t num_state_qubits_native = (size_t)read_whole(get_only(num_state_qubits_value, "num_state_qubits"), 0, "num_state_qubits", 0, MAX_WHOLE);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_adder(num_state_qubits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_backend_cancel_booking(SEXP backend_value, SEXP booking_id_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    const char *booking_id_native = read_text_or_null(booking_id_value, "booking_id");
    QraceStatus status = qrace_backend_cancel_booking(backend_native, booking_id_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_backend_change_booking(SEXP backend_value, SEXP booking_id_value, SEXP starts_at_value, SEXP ends_at_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    const char *booking_id_native = read_text_or_null(booking_id_value, "booking_id");
    double starts_at_native = read_number(get_only(starts_at_value, "starts_at"), 0, "starts_at");
    double ends_at_native = read_number(get_only(ends_at_value, "ends_at"), 0, "ends_at");
    QraceStatus status = qrace_backend_change_booking(backend_native, booking_id_native, starts_at_native, ends_at_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_backend_create_booking(SEXP backend_value, SEXP starts_at_value, SEXP ends_at_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    double starts_at_native = read_number(get_only(starts_at_value, "starts_at"), 0, "starts_at");
    double ends_at_native = read_number(get_only(ends_at_value, "ends_at"), 0, "ends_at");
    char *booking_id_native = NULL;
    SEXP booking_id_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_backend_create_booking(backend_native, starts_at_native, ends_at_native, &booking_id_native);
    R_SetExternalPtrAddr(booking_id_owner, booking_id_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(booking_id_native));
    free_text(booking_id_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_backend_get_booking_rules(SEXP backend_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    QraceBookingRules rules_native;
    memset(&rules_native, 0, sizeof(rules_native));
    QraceStatus status = qrace_backend_get_booking_rules(backend_native, &rules_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceBookingRules(&rules_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_backend_get_bookings(SEXP backend_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    QraceBookings *bookings_native = NULL;
    SEXP bookings_owner = PROTECT(make_owner("QraceBookings", free_QraceBookings));
    QraceStatus status = qrace_backend_get_bookings(backend_native, &bookings_native);
    R_SetExternalPtrAddr(bookings_owner, bookings_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(bookings_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_backend_get_info(SEXP backend_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    QraceBackendInfo info_native;
    memset(&info_native, 0, sizeof(info_native));
    QraceStatus status = qrace_backend_get_info(backend_native, &info_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceBackendInfo(&info_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_backend_get_my_bookings(SEXP backend_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    QraceBookings *bookings_native = NULL;
    SEXP bookings_owner = PROTECT(make_owner("QraceBookings", free_QraceBookings));
    QraceStatus status = qrace_backend_get_my_bookings(backend_native, &bookings_native);
    R_SetExternalPtrAddr(bookings_owner, bookings_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(bookings_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_backend_get_target(SEXP backend_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    QraceTarget *target_native = NULL;
    SEXP target_owner = PROTECT(make_owner("QraceTarget", free_QraceTarget));
    QraceStatus status = qrace_backend_get_target(backend_native, &target_native);
    R_SetExternalPtrAddr(target_owner, target_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(target_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_backend_run(SEXP backend_value, SEXP circuits_value, SEXP options_value) {
    QraceBackend *backend_native = read_handle(backend_value, "backend", "QraceBackend");
    QraceCircuits *circuits_native = read_handle(circuits_value, "circuits", "QraceCircuits");
    QraceRunOptions *options_native = read_handle(options_value, "options", "QraceRunOptions");
    QraceJob *job_native = NULL;
    SEXP job_owner = PROTECT(make_owner("QraceJob", free_QraceJob));
    QraceStatus status = qrace_backend_run(backend_native, circuits_native, options_native, &job_native);
    R_SetExternalPtrAddr(job_owner, job_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(job_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_backends_get_backend(SEXP backends_value, SEXP index_value) {
    QraceBackends *backends_native = read_handle(backends_value, "backends", "QraceBackends");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceBackend *backend_native = NULL;
    SEXP backend_owner = PROTECT(make_owner("QraceBackend", free_QraceBackend));
    QraceStatus status = qrace_backends_get_backend(backends_native, index_native, &backend_native);
    R_SetExternalPtrAddr(backend_owner, backend_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(backend_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_backends_get_count(SEXP backends_value) {
    QraceBackends *backends_native = read_handle(backends_value, "backends", "QraceBackends");
    size_t count_native = 0;
    QraceStatus status = qrace_backends_get_count(backends_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_bookings_get_booking(SEXP bookings_value, SEXP index_value) {
    QraceBookings *bookings_native = read_handle(bookings_value, "bookings", "QraceBookings");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceBooking booking_native;
    memset(&booking_native, 0, sizeof(booking_native));
    QraceStatus status = qrace_bookings_get_booking(bookings_native, index_native, &booking_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceBooking(&booking_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_bookings_get_count(SEXP bookings_value) {
    QraceBookings *bookings_native = read_handle(bookings_value, "bookings", "QraceBookings");
    size_t count_native = 0;
    QraceStatus status = qrace_bookings_get_count(bookings_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_circuits_add(SEXP circuits_value, SEXP circuit_value) {
    QraceCircuits *circuits_native = read_handle(circuits_value, "circuits", "QraceCircuits");
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceStatus status = qrace_circuits_add(circuits_native, circuit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_circuits_new(void) {
    QraceCircuits *circuits_native = NULL;
    SEXP circuits_owner = PROTECT(make_owner("QraceCircuits", free_QraceCircuits));
    QraceStatus status = qrace_circuits_new(&circuits_native);
    R_SetExternalPtrAddr(circuits_owner, circuits_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuits_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_convert_qasm2(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    char *converted_native = NULL;
    SEXP converted_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_convert_qasm2(qasm_native, &converted_native);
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

static SEXP C_qrace_counts_from_list(SEXP keys_value, SEXP values_value) {
    const char *const *keys_native = read_text_array(keys_value, "keys");
    size_t key_count_native = 0;
    key_count_native = (size_t)Rf_xlength(keys_value);
    const uint64_t *values_native = read_uint64_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    QraceCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("QraceCounts", free_QraceCounts));
    QraceStatus status = qrace_counts_from_list(keys_native, key_count_native, values_native, value_count_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_counts_get(SEXP counts_value, SEXP index_value) {
    QraceCounts *counts_native = read_handle(counts_value, "counts", "QraceCounts");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceCount entry_native;
    memset(&entry_native, 0, sizeof(entry_native));
    QraceStatus status = qrace_counts_get(counts_native, index_native, &entry_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceCount(&entry_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_counts_get_count(SEXP counts_value) {
    QraceCounts *counts_native = read_handle(counts_value, "counts", "QraceCounts");
    size_t count_native = 0;
    QraceStatus status = qrace_counts_get_count(counts_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_draw(SEXP circuit_value, SEXP options_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceDrawOptions *options_native = read_handle(options_value, "options", "QraceDrawOptions");
    char *drawing_native = NULL;
    SEXP drawing_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_draw(circuit_native, options_native, &drawing_native);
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

static SEXP C_qrace_draw_histogram_of_runs_svg(SEXP runs_value, SEXP options_value) {
    QraceHistogramRuns *runs_native = read_handle(runs_value, "runs", "QraceHistogramRuns");
    QraceHistogramOptions *options_native = read_handle(options_value, "options", "QraceHistogramOptions");
    char *svg_native = NULL;
    SEXP svg_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_draw_histogram_of_runs_svg(runs_native, options_native, &svg_native);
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

static SEXP C_qrace_draw_histogram_svg(SEXP counts_value, SEXP options_value) {
    QraceCounts *counts_native = read_handle(counts_value, "counts", "QraceCounts");
    QraceHistogramOptions *options_native = read_handle(options_value, "options", "QraceHistogramOptions");
    char *svg_native = NULL;
    SEXP svg_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_draw_histogram_svg(counts_native, options_native, &svg_native);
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

static SEXP C_qrace_draw_latex(SEXP circuit_value, SEXP options_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceLatexOptions *options_native = read_handle(options_value, "options", "QraceLatexOptions");
    char *latex_native = NULL;
    SEXP latex_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_draw_latex(circuit_native, options_native, &latex_native);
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

static SEXP C_qrace_draw_options_new(void) {
    QraceDrawOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceDrawOptions", free_QraceDrawOptions));
    QraceStatus status = qrace_draw_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_draw_options_set_fold(SEXP options_value, SEXP fold_value) {
    QraceDrawOptions *options_native = read_handle(options_value, "options", "QraceDrawOptions");
    int32_t fold_native = (int32_t)read_whole(get_only(fold_value, "fold"), 0, "fold", INT32_MIN, INT32_MAX);
    QraceStatus status = qrace_draw_options_set_fold(options_native, fold_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_draw_svg(SEXP circuit_value, SEXP options_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceSvgOptions *options_native = read_handle(options_value, "options", "QraceSvgOptions");
    char *svg_native = NULL;
    SEXP svg_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_draw_svg(circuit_native, options_native, &svg_native);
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

static SEXP C_qrace_efficient_su2(SEXP num_qubits_value, SEXP entanglement_value, SEXP reps_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    QraceEntanglement entanglement_native = read_QraceEntanglement(get_only(entanglement_value, "entanglement"), 0, "entanglement");
    size_t reps_native = (size_t)read_whole(get_only(reps_value, "reps"), 0, "reps", 0, MAX_WHOLE);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_efficient_su2(num_qubits_native, entanglement_native, reps_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_estimate_expectation_value(SEXP circuit_value, SEXP observable_value, SEXP options_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    QraceSimulationOptions *options_native = read_handle(options_value, "options", "QraceSimulationOptions");
    double value_native = 0;
    QraceStatus status = qrace_estimate_expectation_value(circuit_native, observable_native, options_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_fitted_circuit_get_circuit(SEXP fitted_value) {
    QraceFittedCircuit *fitted_native = read_handle(fitted_value, "fitted", "QraceFittedCircuit");
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_fitted_circuit_get_circuit(fitted_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_fitted_circuit_get_final_layout(SEXP fitted_value) {
    QraceFittedCircuit *fitted_native = read_handle(fitted_value, "fitted", "QraceFittedCircuit");
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    QraceStatus status = qrace_fitted_circuit_get_final_layout(fitted_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_fitted_circuit_get_initial_layout(SEXP fitted_value) {
    QraceFittedCircuit *fitted_native = read_handle(fitted_value, "fitted", "QraceFittedCircuit");
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    QraceStatus status = qrace_fitted_circuit_get_initial_layout(fitted_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_format_qasm(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    char *formatted_native = NULL;
    SEXP formatted_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_format_qasm(qasm_native, &formatted_native);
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

static SEXP C_qrace_get_counts_of_shots(SEXP circuit_value, SEXP measured_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceMeasuredBits *measured_native = read_handle(measured_value, "measured", "QraceMeasuredBits");
    QraceCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("QraceCounts", free_QraceCounts));
    QraceStatus status = qrace_get_counts_of_shots(circuit_native, measured_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_get_expectation_value(SEXP circuit_value, SEXP observable_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    double value_native = 0;
    QraceStatus status = qrace_get_expectation_value(circuit_native, observable_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_get_expectation_value_of_counts(SEXP counts_value, SEXP observable_value) {
    QraceCounts *counts_native = read_handle(counts_value, "counts", "QraceCounts");
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    double value_native = 0;
    QraceStatus status = qrace_get_expectation_value_of_counts(counts_native, observable_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_get_gradient(SEXP circuit_value, SEXP names_value, SEXP values_value, SEXP observable_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    const char *const *names_native = read_text_array(names_value, "names");
    size_t name_count_native = 0;
    name_count_native = (size_t)Rf_xlength(names_value);
    const double *values_native = read_double_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    QraceGradient *gradient_native = NULL;
    SEXP gradient_owner = PROTECT(make_owner("QraceGradient", free_QraceGradient));
    QraceStatus status = qrace_get_gradient(circuit_native, names_native, name_count_native, values_native, value_count_native, observable_native, &gradient_native);
    R_SetExternalPtrAddr(gradient_owner, gradient_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(gradient_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_get_statevector(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceStatevector *statevector_native = NULL;
    SEXP statevector_owner = PROTECT(make_owner("QraceStatevector", free_QraceStatevector));
    QraceStatus status = qrace_get_statevector(circuit_native, &statevector_native);
    R_SetExternalPtrAddr(statevector_owner, statevector_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(statevector_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_get_version(void) {
    char *version_native = NULL;
    SEXP version_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_get_version(&version_native);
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

static SEXP C_qrace_gradient_get_values(SEXP gradient_value) {
    QraceGradient *gradient_native = read_handle(gradient_value, "gradient", "QraceGradient");
    const double *values_native = NULL;
    size_t value_count_native = 0;
    QraceStatus status = qrace_gradient_get_values(gradient_native, &values_native, &value_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_double_array(values_native, value_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_grover_operator(SEXP oracle_value, SEXP state_preparation_value) {
    QraceQuantumCircuit *oracle_native = read_handle(oracle_value, "oracle", "QraceQuantumCircuit");
    QraceQuantumCircuit *state_preparation_native = read_handle(state_preparation_value, "state_preparation", "QraceQuantumCircuit");
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_grover_operator(oracle_native, state_preparation_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_grover_oracle(SEXP marked_states_value) {
    const char *const *marked_states_native = read_text_array(marked_states_value, "marked_states");
    size_t marked_state_count_native = 0;
    marked_state_count_native = (size_t)Rf_xlength(marked_states_value);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_grover_oracle(marked_states_native, marked_state_count_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_histogram_options_new(void) {
    QraceHistogramOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceHistogramOptions", free_QraceHistogramOptions));
    QraceStatus status = qrace_histogram_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_histogram_options_set_scale(SEXP options_value, SEXP scale_value) {
    QraceHistogramOptions *options_native = read_handle(options_value, "options", "QraceHistogramOptions");
    double scale_native = read_number(get_only(scale_value, "scale"), 0, "scale");
    QraceStatus status = qrace_histogram_options_set_scale(options_native, scale_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_histogram_options_set_should_show_probabilities(SEXP options_value, SEXP should_show_probabilities_value) {
    QraceHistogramOptions *options_native = read_handle(options_value, "options", "QraceHistogramOptions");
    bool should_show_probabilities_native = read_flag(get_only(should_show_probabilities_value, "should_show_probabilities"), 0, "should_show_probabilities");
    QraceStatus status = qrace_histogram_options_set_should_show_probabilities(options_native, should_show_probabilities_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_histogram_options_set_theme(SEXP options_value, SEXP theme_value) {
    QraceHistogramOptions *options_native = read_handle(options_value, "options", "QraceHistogramOptions");
    QraceTheme theme_native = read_QraceTheme(get_only(theme_value, "theme"), 0, "theme");
    QraceStatus status = qrace_histogram_options_set_theme(options_native, theme_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_histogram_runs_add(SEXP runs_value, SEXP name_value, SEXP counts_value) {
    QraceHistogramRuns *runs_native = read_handle(runs_value, "runs", "QraceHistogramRuns");
    const char *name_native = read_text_or_null(name_value, "name");
    QraceCounts *counts_native = read_handle(counts_value, "counts", "QraceCounts");
    QraceStatus status = qrace_histogram_runs_add(runs_native, name_native, counts_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_histogram_runs_new(void) {
    QraceHistogramRuns *runs_native = NULL;
    SEXP runs_owner = PROTECT(make_owner("QraceHistogramRuns", free_QraceHistogramRuns));
    QraceStatus status = qrace_histogram_runs_new(&runs_native);
    R_SetExternalPtrAddr(runs_owner, runs_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(runs_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_instructions_get_clbits(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const size_t *clbits_native = NULL;
    size_t clbit_count_native = 0;
    QraceStatus status = qrace_instructions_get_clbits(instructions_native, index_native, &clbits_native, &clbit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(clbits_native, clbit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_instructions_get_condition_clbits(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const size_t *clbits_native = NULL;
    size_t clbit_count_native = 0;
    QraceStatus status = qrace_instructions_get_condition_clbits(instructions_native, index_native, &clbits_native, &clbit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(clbits_native, clbit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_instructions_get_condition_values(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const uint64_t *values_native = NULL;
    size_t value_count_native = 0;
    QraceStatus status = qrace_instructions_get_condition_values(instructions_native, index_native, &values_native, &value_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_uint64_array(values_native, value_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_instructions_get_count(SEXP instructions_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t count_native = 0;
    QraceStatus status = qrace_instructions_get_count(instructions_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_instructions_get_else_block(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceInstructions *block_native = NULL;
    SEXP block_owner = PROTECT(make_owner("QraceInstructions", free_QraceInstructions));
    QraceStatus status = qrace_instructions_get_else_block(instructions_native, index_native, &block_native);
    R_SetExternalPtrAddr(block_owner, block_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(block_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_instructions_get_if_block(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceInstructions *block_native = NULL;
    SEXP block_owner = PROTECT(make_owner("QraceInstructions", free_QraceInstructions));
    QraceStatus status = qrace_instructions_get_if_block(instructions_native, index_native, &block_native);
    R_SetExternalPtrAddr(block_owner, block_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(block_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_instructions_get_name(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    QraceStatus status = qrace_instructions_get_name(instructions_native, index_native, &name_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(name_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_instructions_get_params(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const double *params_native = NULL;
    size_t param_count_native = 0;
    QraceStatus status = qrace_instructions_get_params(instructions_native, index_native, &params_native, &param_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_double_array(params_native, param_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_instructions_get_qubits(SEXP instructions_value, SEXP index_value) {
    QraceInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    QraceStatus status = qrace_instructions_get_qubits(instructions_native, index_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_cancel(SEXP job_value) {
    QraceJob *job_native = read_handle(job_value, "job", "QraceJob");
    QraceStatus status = qrace_job_cancel(job_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_job_data_get_info(SEXP data_value) {
    QraceJobData *data_native = read_handle(data_value, "data", "QraceJobData");
    QraceJobDataInfo info_native;
    memset(&info_native, 0, sizeof(info_native));
    QraceStatus status = qrace_job_data_get_info(data_native, &info_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceJobDataInfo(&info_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_data_get_measurement(SEXP data_value, SEXP index_value) {
    QraceJobData *data_native = read_handle(data_value, "data", "QraceJobData");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceMeasurement measurement_native;
    memset(&measurement_native, 0, sizeof(measurement_native));
    QraceStatus status = qrace_job_data_get_measurement(data_native, index_native, &measurement_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceMeasurement(&measurement_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_data_get_points(SEXP data_value, SEXP index_value) {
    QraceJobData *data_native = read_handle(data_value, "data", "QraceJobData");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const QraceComplex *points_native = NULL;
    size_t point_count_native = 0;
    QraceStatus status = qrace_job_data_get_points(data_native, index_native, &points_native, &point_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceComplex_array(points_native, point_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_data_read(SEXP path_value) {
    const char *path_native = read_text_or_null(path_value, "path");
    QraceJobData *data_native = NULL;
    SEXP data_owner = PROTECT(make_owner("QraceJobData", free_QraceJobData));
    QraceStatus status = qrace_job_data_read(path_native, &data_native);
    R_SetExternalPtrAddr(data_owner, data_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(data_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_job_get_data(SEXP job_value) {
    QraceJob *job_native = read_handle(job_value, "job", "QraceJob");
    QraceJobData *data_native = NULL;
    SEXP data_owner = PROTECT(make_owner("QraceJobData", free_QraceJobData));
    QraceStatus status = qrace_job_get_data(job_native, &data_native);
    R_SetExternalPtrAddr(data_owner, data_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(data_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_job_get_id(SEXP job_value) {
    QraceJob *job_native = read_handle(job_value, "job", "QraceJob");
    const char *job_id_native = NULL;
    QraceStatus status = qrace_job_get_id(job_native, &job_id_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(job_id_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_get_result(SEXP job_value) {
    QraceJob *job_native = read_handle(job_value, "job", "QraceJob");
    QraceJobResult *result_native = NULL;
    SEXP result_owner = PROTECT(make_owner("QraceJobResult", free_QraceJobResult));
    QraceStatus status = qrace_job_get_result(job_native, &result_native);
    R_SetExternalPtrAddr(result_owner, result_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(result_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_job_get_status(SEXP job_value) {
    QraceJob *job_native = read_handle(job_value, "job", "QraceJob");
    QraceJobStatus job_status_native = (QraceJobStatus)0;
    QraceStatus status = qrace_job_get_status(job_native, &job_status_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(get_QraceJobStatus_name(job_status_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_result_get_circuit_count(SEXP result_value) {
    QraceJobResult *result_native = read_handle(result_value, "result", "QraceJobResult");
    size_t count_native = 0;
    QraceStatus status = qrace_job_result_get_circuit_count(result_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_result_get_counts(SEXP result_value, SEXP index_value) {
    QraceJobResult *result_native = read_handle(result_value, "result", "QraceJobResult");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("QraceCounts", free_QraceCounts));
    QraceStatus status = qrace_job_result_get_counts(result_native, index_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_job_result_get_meas_level(SEXP result_value) {
    QraceJobResult *result_native = read_handle(result_value, "result", "QraceJobResult");
    QraceMeasLevel meas_level_native = (QraceMeasLevel)0;
    QraceStatus status = qrace_job_result_get_meas_level(result_native, &meas_level_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(get_QraceMeasLevel_name(meas_level_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_result_get_measured_bit_count(SEXP result_value, SEXP index_value) {
    QraceJobResult *result_native = read_handle(result_value, "result", "QraceJobResult");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    size_t count_native = 0;
    QraceStatus status = qrace_job_result_get_measured_bit_count(result_native, index_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_result_get_memory(SEXP result_value, SEXP index_value) {
    QraceJobResult *result_native = read_handle(result_value, "result", "QraceJobResult");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    char *memory_native = NULL;
    SEXP memory_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_job_result_get_memory(result_native, index_native, &memory_native);
    R_SetExternalPtrAddr(memory_owner, memory_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(memory_native));
    free_text(memory_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_job_result_get_points(SEXP result_value, SEXP index_value, SEXP measured_bit_value) {
    QraceJobResult *result_native = read_handle(result_value, "result", "QraceJobResult");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    size_t measured_bit_native = (size_t)read_whole(get_only(measured_bit_value, "measured_bit"), 0, "measured_bit", 0, MAX_WHOLE);
    const QraceComplex *points_native = NULL;
    size_t point_count_native = 0;
    QraceStatus status = qrace_job_result_get_points(result_native, index_native, measured_bit_native, &points_native, &point_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceComplex_array(points_native, point_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_result_get_shots(SEXP result_value) {
    QraceJobResult *result_native = read_handle(result_value, "result", "QraceJobResult");
    uint64_t shots_native = 0;
    QraceStatus status = qrace_job_result_get_shots(result_native, &shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)shots_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_job_save_data(SEXP job_value, SEXP path_value) {
    QraceJob *job_native = read_handle(job_value, "job", "QraceJob");
    const char *path_native = read_text_or_null(path_value, "path");
    QraceStatus status = qrace_job_save_data(job_native, path_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_job_wait(SEXP job_value, SEXP timeout_value) {
    QraceJob *job_native = read_handle(job_value, "job", "QraceJob");
    double timeout_native = read_number(get_only(timeout_value, "timeout"), 0, "timeout");
    QraceJobStatus job_status_native = (QraceJobStatus)0;
    QraceStatus status = qrace_job_wait(job_native, timeout_native, &job_status_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(get_QraceJobStatus_name(job_status_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_latex_options_new(void) {
    QraceLatexOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceLatexOptions", free_QraceLatexOptions));
    QraceStatus status = qrace_latex_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_latex_options_set_fold(SEXP options_value, SEXP fold_value) {
    QraceLatexOptions *options_native = read_handle(options_value, "options", "QraceLatexOptions");
    int32_t fold_native = (int32_t)read_whole(get_only(fold_value, "fold"), 0, "fold", INT32_MIN, INT32_MAX);
    QraceStatus status = qrace_latex_options_set_fold(options_native, fold_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_measured_bits_new(void) {
    QraceMeasuredBits *measured_native = NULL;
    SEXP measured_owner = PROTECT(make_owner("QraceMeasuredBits", free_QraceMeasuredBits));
    QraceStatus status = qrace_measured_bits_new(&measured_native);
    R_SetExternalPtrAddr(measured_owner, measured_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(measured_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_measured_bits_set(SEXP measured_value, SEXP name_value, SEXP values_value) {
    QraceMeasuredBits *measured_native = read_handle(measured_value, "measured", "QraceMeasuredBits");
    const char *name_native = read_text_or_null(name_value, "name");
    const double *values_native = read_double_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    QraceStatus status = qrace_measured_bits_set(measured_native, name_native, values_native, value_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_measured_state_get_statevector(SEXP measured_value) {
    QraceMeasuredState *measured_native = read_handle(measured_value, "measured", "QraceMeasuredState");
    QraceStatevector *statevector_native = NULL;
    SEXP statevector_owner = PROTECT(make_owner("QraceStatevector", free_QraceStatevector));
    QraceStatus status = qrace_measured_state_get_statevector(measured_native, &statevector_native);
    R_SetExternalPtrAddr(statevector_owner, statevector_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(statevector_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_measured_state_get_value(SEXP measured_value) {
    QraceMeasuredState *measured_native = read_handle(measured_value, "measured", "QraceMeasuredState");
    char *value_native = NULL;
    SEXP value_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_measured_state_get_value(measured_native, &value_native);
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

static SEXP C_qrace_multiplier(SEXP num_state_qubits_value) {
    size_t num_state_qubits_native = (size_t)read_whole(get_only(num_state_qubits_value, "num_state_qubits"), 0, "num_state_qubits", 0, MAX_WHOLE);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_multiplier(num_state_qubits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_noise_model_add_local(SEXP noise_value, SEXP gate_value, SEXP qubits_value, SEXP local_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    const char *gate_native = read_text_or_null(gate_value, "gate");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    QraceNoiseModel *local_native = read_handle(local_value, "local", "QraceNoiseModel");
    QraceStatus status = qrace_noise_model_add_local(noise_native, gate_native, qubits_native, qubit_count_native, local_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_new(void) {
    QraceNoiseModel *noise_native = NULL;
    SEXP noise_owner = PROTECT(make_owner("QraceNoiseModel", free_QraceNoiseModel));
    QraceStatus status = qrace_noise_model_new(&noise_native);
    R_SetExternalPtrAddr(noise_owner, noise_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(noise_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_noise_model_set_bit_flip(SEXP noise_value, SEXP chance_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    QraceStatus status = qrace_noise_model_set_bit_flip(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_set_depolarizing(SEXP noise_value, SEXP chance_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    QraceStatus status = qrace_noise_model_set_depolarizing(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_set_depolarizing_pair(SEXP noise_value, SEXP chance_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    QraceStatus status = qrace_noise_model_set_depolarizing_pair(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_set_depolarizing_two_qubit(SEXP noise_value, SEXP chance_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    QraceStatus status = qrace_noise_model_set_depolarizing_two_qubit(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_set_phase_flip(SEXP noise_value, SEXP chance_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    QraceStatus status = qrace_noise_model_set_phase_flip(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_set_readout_0_as_1(SEXP noise_value, SEXP chance_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    QraceStatus status = qrace_noise_model_set_readout_0_as_1(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_set_readout_1_as_0(SEXP noise_value, SEXP chance_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double chance_native = read_number(get_only(chance_value, "chance"), 0, "chance");
    QraceStatus status = qrace_noise_model_set_readout_1_as_0(noise_native, chance_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_noise_model_set_relaxation(SEXP noise_value, SEXP t1_value, SEXP t2_value, SEXP gate_seconds_value) {
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    double t1_native = read_number(get_only(t1_value, "t1"), 0, "t1");
    double t2_native = read_number(get_only(t2_value, "t2"), 0, "t2");
    double gate_seconds_native = read_number(get_only(gate_seconds_value, "gate_seconds"), 0, "gate_seconds");
    QraceStatus status = qrace_noise_model_set_relaxation(noise_native, t1_native, t2_native, gate_seconds_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_optimal_num_iterations(SEXP num_solutions_value, SEXP num_qubits_value) {
    uint64_t num_solutions_native = (uint64_t)read_whole(get_only(num_solutions_value, "num_solutions"), 0, "num_solutions", 0, MAX_WHOLE);
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    uint32_t num_iterations_native = 0;
    QraceStatus status = qrace_optimal_num_iterations(num_solutions_native, num_qubits_native, &num_iterations_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(num_iterations_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_phase_estimation(SEXP num_evaluation_qubits_value, SEXP unitary_value) {
    size_t num_evaluation_qubits_native = (size_t)read_whole(get_only(num_evaluation_qubits_value, "num_evaluation_qubits"), 0, "num_evaluation_qubits", 0, MAX_WHOLE);
    QraceQuantumCircuit *unitary_native = read_handle(unitary_value, "unitary", "QraceQuantumCircuit");
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_phase_estimation(num_evaluation_qubits_native, unitary_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_prepare_state(SEXP amplitudes_value) {
    const QraceComplex *amplitudes_native = read_QraceComplex_array(amplitudes_value, "amplitudes");
    size_t amplitude_count_native = 0;
    amplitude_count_native = (size_t)Rf_xlength(amplitudes_value);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_prepare_state(amplitudes_native, amplitude_count_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_projects_get_count(SEXP projects_value) {
    QraceProjects *projects_native = read_handle(projects_value, "projects", "QraceProjects");
    size_t count_native = 0;
    QraceStatus status = qrace_projects_get_count(projects_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_projects_get_project(SEXP projects_value, SEXP index_value) {
    QraceProjects *projects_native = read_handle(projects_value, "projects", "QraceProjects");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceProject project_native;
    memset(&project_native, 0, sizeof(project_native));
    QraceStatus status = qrace_projects_get_project(projects_native, index_native, &project_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceProject(&project_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_provider_create_time_request(SEXP provider_value, SEXP project_id_value, SEXP qpu_seconds_value, SEXP reason_value) {
    QraceProvider *provider_native = read_handle(provider_value, "provider", "QraceProvider");
    const char *project_id_native = read_text_or_null(project_id_value, "project_id");
    double qpu_seconds_native = read_number(get_only(qpu_seconds_value, "qpu_seconds"), 0, "qpu_seconds");
    const char *reason_native = read_text_or_null(reason_value, "reason");
    char *request_id_native = NULL;
    SEXP request_id_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_provider_create_time_request(provider_native, project_id_native, qpu_seconds_native, reason_native, &request_id_native);
    R_SetExternalPtrAddr(request_id_owner, request_id_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(request_id_native));
    free_text(request_id_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_get_backend(SEXP provider_value, SEXP name_value) {
    QraceProvider *provider_native = read_handle(provider_value, "provider", "QraceProvider");
    const char *name_native = read_text_or_null(name_value, "name");
    QraceBackend *backend_native = NULL;
    SEXP backend_owner = PROTECT(make_owner("QraceBackend", free_QraceBackend));
    QraceStatus status = qrace_provider_get_backend(provider_native, name_native, &backend_native);
    R_SetExternalPtrAddr(backend_owner, backend_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(backend_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_get_backends(SEXP provider_value) {
    QraceProvider *provider_native = read_handle(provider_value, "provider", "QraceProvider");
    QraceBackends *backends_native = NULL;
    SEXP backends_owner = PROTECT(make_owner("QraceBackends", free_QraceBackends));
    QraceStatus status = qrace_provider_get_backends(provider_native, &backends_native);
    R_SetExternalPtrAddr(backends_owner, backends_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(backends_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_get_for_user(SEXP provider_value, SEXP user_value) {
    QraceProvider *provider_native = read_handle(provider_value, "provider", "QraceProvider");
    const char *user_native = read_text_or_null(user_value, "user");
    QraceProvider *user_provider_native = NULL;
    SEXP user_provider_owner = PROTECT(make_owner("QraceProvider", free_QraceProvider));
    QraceStatus status = qrace_provider_get_for_user(provider_native, user_native, &user_provider_native);
    R_SetExternalPtrAddr(user_provider_owner, user_provider_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(user_provider_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_get_job(SEXP provider_value, SEXP job_id_value) {
    QraceProvider *provider_native = read_handle(provider_value, "provider", "QraceProvider");
    const char *job_id_native = read_text_or_null(job_id_value, "job_id");
    QraceJob *job_native = NULL;
    SEXP job_owner = PROTECT(make_owner("QraceJob", free_QraceJob));
    QraceStatus status = qrace_provider_get_job(provider_native, job_id_native, &job_native);
    R_SetExternalPtrAddr(job_owner, job_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(job_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_get_projects(SEXP provider_value) {
    QraceProvider *provider_native = read_handle(provider_value, "provider", "QraceProvider");
    QraceProjects *projects_native = NULL;
    SEXP projects_owner = PROTECT(make_owner("QraceProjects", free_QraceProjects));
    QraceStatus status = qrace_provider_get_projects(provider_native, &projects_native);
    R_SetExternalPtrAddr(projects_owner, projects_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(projects_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_get_requests(SEXP provider_value) {
    QraceProvider *provider_native = read_handle(provider_value, "provider", "QraceProvider");
    QraceRequests *requests_native = NULL;
    SEXP requests_owner = PROTECT(make_owner("QraceRequests", free_QraceRequests));
    QraceStatus status = qrace_provider_get_requests(provider_native, &requests_native);
    R_SetExternalPtrAddr(requests_owner, requests_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(requests_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_new(SEXP url_value, SEXP token_value) {
    const char *url_native = read_text_or_null(url_value, "url");
    const char *token_native = read_text_or_null(token_value, "token");
    QraceProvider *provider_native = NULL;
    SEXP provider_owner = PROTECT(make_owner("QraceProvider", free_QraceProvider));
    QraceStatus status = qrace_provider_new(url_native, token_native, &provider_native);
    R_SetExternalPtrAddr(provider_owner, provider_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(provider_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_provider_new_with_key(SEXP url_value, SEXP client_value, SEXP key_file_value) {
    const char *url_native = read_text_or_null(url_value, "url");
    const char *client_native = read_text_or_null(client_value, "client");
    const char *key_file_native = read_text_or_null(key_file_value, "key_file");
    QraceProvider *provider_native = NULL;
    SEXP provider_owner = PROTECT(make_owner("QraceProvider", free_QraceProvider));
    QraceStatus status = qrace_provider_new_with_key(url_native, client_native, key_file_native, &provider_native);
    R_SetExternalPtrAddr(provider_owner, provider_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(provider_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_qaoa_ansatz(SEXP cost_operator_value, SEXP reps_value) {
    QraceSparsePauliOp *cost_operator_native = read_handle(cost_operator_value, "cost_operator", "QraceSparsePauliOp");
    size_t reps_native = (size_t)read_whole(get_only(reps_value, "reps"), 0, "reps", 0, MAX_WHOLE);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_qaoa_ansatz(cost_operator_native, reps_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_qft(SEXP num_qubits_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_qft(num_qubits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_add_classical_register(SEXP circuit_value, SEXP size_value, SEXP name_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t size_native = (size_t)read_whole(get_only(size_value, "size"), 0, "size", 0, MAX_WHOLE);
    const char *name_native = read_text_or_null(name_value, "name");
    QraceStatus status = qrace_quantum_circuit_add_classical_register(circuit_native, size_native, name_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_add_quantum_register(SEXP circuit_value, SEXP size_value, SEXP name_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t size_native = (size_t)read_whole(get_only(size_value, "size"), 0, "size", 0, MAX_WHOLE);
    const char *name_native = read_text_or_null(name_value, "name");
    QraceStatus status = qrace_quantum_circuit_add_quantum_register(circuit_native, size_native, name_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_append(SEXP circuit_value, SEXP name_value, SEXP params_value, SEXP qubits_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    const char *name_native = read_text_or_null(name_value, "name");
    const double *params_native = read_double_array(params_value, "params");
    size_t param_count_native = 0;
    param_count_native = (size_t)Rf_xlength(params_value);
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    QraceStatus status = qrace_quantum_circuit_append(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_append_expressions(SEXP circuit_value, SEXP name_value, SEXP params_value, SEXP qubits_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    const char *name_native = read_text_or_null(name_value, "name");
    const char *const *params_native = read_text_array(params_value, "params");
    size_t param_count_native = 0;
    param_count_native = (size_t)Rf_xlength(params_value);
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    QraceStatus status = qrace_quantum_circuit_append_expressions(circuit_native, name_native, params_native, param_count_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_assign_parameters(SEXP circuit_value, SEXP names_value, SEXP values_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    const char *const *names_native = read_text_array(names_value, "names");
    size_t name_count_native = 0;
    name_count_native = (size_t)Rf_xlength(names_value);
    const double *values_native = read_double_array(values_value, "values");
    size_t value_count_native = 0;
    value_count_native = (size_t)Rf_xlength(values_value);
    QraceQuantumCircuit *assigned_native = NULL;
    SEXP assigned_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_assign_parameters(circuit_native, names_native, name_count_native, values_native, value_count_native, &assigned_native);
    R_SetExternalPtrAddr(assigned_owner, assigned_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(assigned_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_barrier(SEXP circuit_value, SEXP qubits_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    QraceStatus status = qrace_quantum_circuit_barrier(circuit_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_compose(SEXP circuit_value, SEXP other_value, SEXP qubits_value, SEXP clbits_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceQuantumCircuit *other_native = read_handle(other_value, "other", "QraceQuantumCircuit");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const size_t *clbits_native = read_size_array(clbits_value, "clbits");
    size_t clbit_count_native = 0;
    clbit_count_native = (size_t)Rf_xlength(clbits_value);
    QraceQuantumCircuit *composed_native = NULL;
    SEXP composed_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_compose(circuit_native, other_native, qubits_native, qubit_count_native, clbits_native, clbit_count_native, &composed_native);
    R_SetExternalPtrAddr(composed_owner, composed_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(composed_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_control(SEXP circuit_value, SEXP num_ctrl_qubits_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t num_ctrl_qubits_native = (size_t)read_whole(get_only(num_ctrl_qubits_value, "num_ctrl_qubits"), 0, "num_ctrl_qubits", 0, MAX_WHOLE);
    QraceQuantumCircuit *controlled_native = NULL;
    SEXP controlled_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_control(circuit_native, num_ctrl_qubits_native, &controlled_native);
    R_SetExternalPtrAddr(controlled_owner, controlled_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(controlled_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_copy(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceQuantumCircuit *copy_native = NULL;
    SEXP copy_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_copy(circuit_native, &copy_native);
    R_SetExternalPtrAddr(copy_owner, copy_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(copy_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_count_ops(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("QraceCounts", free_QraceCounts));
    QraceStatus status = qrace_quantum_circuit_count_ops(circuit_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_delay(SEXP circuit_value, SEXP duration_value, SEXP qubits_value, SEXP unit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const char *unit_native = read_text_or_null(unit_value, "unit");
    QraceStatus status = qrace_quantum_circuit_delay(circuit_native, duration_native, qubits_native, qubit_count_native, unit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_depth(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t depth_native = 0;
    QraceStatus status = qrace_quantum_circuit_depth(circuit_native, &depth_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)depth_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_from_qasm(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_from_qasm(qasm_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_from_qasm_file(SEXP path_value) {
    const char *path_native = read_text_or_null(path_value, "path");
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_from_qasm_file(path_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_get_creg(SEXP circuit_value, SEXP index_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceRegister creg_native;
    memset(&creg_native, 0, sizeof(creg_native));
    QraceStatus status = qrace_quantum_circuit_get_creg(circuit_native, index_native, &creg_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceRegister(&creg_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_get_creg_count(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t count_native = 0;
    QraceStatus status = qrace_quantum_circuit_get_creg_count(circuit_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_get_instructions(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceInstructions *instructions_native = NULL;
    SEXP instructions_owner = PROTECT(make_owner("QraceInstructions", free_QraceInstructions));
    QraceStatus status = qrace_quantum_circuit_get_instructions(circuit_native, &instructions_native);
    R_SetExternalPtrAddr(instructions_owner, instructions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(instructions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_get_parameter(SEXP circuit_value, SEXP index_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    QraceStatus status = qrace_quantum_circuit_get_parameter(circuit_native, index_native, &name_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(name_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_get_parameter_count(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t count_native = 0;
    QraceStatus status = qrace_quantum_circuit_get_parameter_count(circuit_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_get_qreg(SEXP circuit_value, SEXP index_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceRegister qreg_native;
    memset(&qreg_native, 0, sizeof(qreg_native));
    QraceStatus status = qrace_quantum_circuit_get_qreg(circuit_native, index_native, &qreg_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceRegister(&qreg_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_get_qreg_count(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t count_native = 0;
    QraceStatus status = qrace_quantum_circuit_get_qreg_count(circuit_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_inverse(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceQuantumCircuit *inverse_native = NULL;
    SEXP inverse_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_inverse(circuit_native, &inverse_native);
    R_SetExternalPtrAddr(inverse_owner, inverse_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(inverse_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_measure(SEXP circuit_value, SEXP qubit_value, SEXP clbit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t qubit_native = (size_t)read_whole(get_only(qubit_value, "qubit"), 0, "qubit", 0, MAX_WHOLE);
    size_t clbit_native = (size_t)read_whole(get_only(clbit_value, "clbit"), 0, "clbit", 0, MAX_WHOLE);
    QraceStatus status = qrace_quantum_circuit_measure(circuit_native, qubit_native, clbit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_measure_all(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceStatus status = qrace_quantum_circuit_measure_all(circuit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_new(SEXP num_qubits_value, SEXP num_clbits_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    size_t num_clbits_native = (size_t)read_whole(get_only(num_clbits_value, "num_clbits"), 0, "num_clbits", 0, MAX_WHOLE);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_new(num_qubits_native, num_clbits_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_num_clbits(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t num_clbits_native = 0;
    QraceStatus status = qrace_quantum_circuit_num_clbits(circuit_native, &num_clbits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_clbits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_num_qubits(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t num_qubits_native = 0;
    QraceStatus status = qrace_quantum_circuit_num_qubits(circuit_native, &num_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_qubits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_power(SEXP circuit_value, SEXP exponent_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    int32_t exponent_native = (int32_t)read_whole(get_only(exponent_value, "exponent"), 0, "exponent", INT32_MIN, INT32_MAX);
    QraceQuantumCircuit *power_native = NULL;
    SEXP power_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_quantum_circuit_power(circuit_native, exponent_native, &power_native);
    R_SetExternalPtrAddr(power_owner, power_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(power_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_quantum_circuit_reset(SEXP circuit_value, SEXP qubit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t qubit_native = (size_t)read_whole(get_only(qubit_value, "qubit"), 0, "qubit", 0, MAX_WHOLE);
    QraceStatus status = qrace_quantum_circuit_reset(circuit_native, qubit_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_quantum_circuit_size(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    size_t size_native = 0;
    QraceStatus status = qrace_quantum_circuit_size(circuit_native, &size_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)size_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_quantum_circuit_to_qasm(SEXP circuit_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    char *qasm_native = NULL;
    SEXP qasm_owner = PROTECT(make_owner("text", free_text));
    QraceStatus status = qrace_quantum_circuit_to_qasm(circuit_native, &qasm_native);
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

static SEXP C_qrace_real_amplitudes(SEXP num_qubits_value, SEXP entanglement_value, SEXP reps_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    QraceEntanglement entanglement_native = read_QraceEntanglement(get_only(entanglement_value, "entanglement"), 0, "entanglement");
    size_t reps_native = (size_t)read_whole(get_only(reps_value, "reps"), 0, "reps", 0, MAX_WHOLE);
    QraceQuantumCircuit *circuit_native = NULL;
    SEXP circuit_owner = PROTECT(make_owner("QraceQuantumCircuit", free_QraceQuantumCircuit));
    QraceStatus status = qrace_real_amplitudes(num_qubits_native, entanglement_native, reps_native, &circuit_native);
    R_SetExternalPtrAddr(circuit_owner, circuit_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(circuit_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_requests_get_count(SEXP requests_value) {
    QraceRequests *requests_native = read_handle(requests_value, "requests", "QraceRequests");
    size_t count_native = 0;
    QraceStatus status = qrace_requests_get_count(requests_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_requests_get_request(SEXP requests_value, SEXP index_value) {
    QraceRequests *requests_native = read_handle(requests_value, "requests", "QraceRequests");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceRequest request_native;
    memset(&request_native, 0, sizeof(request_native));
    QraceStatus status = qrace_requests_get_request(requests_native, index_native, &request_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceRequest(&request_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_run_options_new(void) {
    QraceRunOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceRunOptions", free_QraceRunOptions));
    QraceStatus status = qrace_run_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_run_options_set_meas_level(SEXP options_value, SEXP meas_level_value) {
    QraceRunOptions *options_native = read_handle(options_value, "options", "QraceRunOptions");
    QraceMeasLevel meas_level_native = read_QraceMeasLevel(get_only(meas_level_value, "meas_level"), 0, "meas_level");
    QraceStatus status = qrace_run_options_set_meas_level(options_native, meas_level_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_run_options_set_meas_return(SEXP options_value, SEXP meas_return_value) {
    QraceRunOptions *options_native = read_handle(options_value, "options", "QraceRunOptions");
    QraceMeasReturnType meas_return_native = read_QraceMeasReturnType(get_only(meas_return_value, "meas_return"), 0, "meas_return");
    QraceStatus status = qrace_run_options_set_meas_return(options_native, meas_return_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_run_options_set_project_id(SEXP options_value, SEXP project_id_value) {
    QraceRunOptions *options_native = read_handle(options_value, "options", "QraceRunOptions");
    const char *project_id_native = read_text_or_null(project_id_value, "project_id");
    QraceStatus status = qrace_run_options_set_project_id(options_native, project_id_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_run_options_set_shots(SEXP options_value, SEXP shots_value) {
    QraceRunOptions *options_native = read_handle(options_value, "options", "QraceRunOptions");
    uint64_t shots_native = (uint64_t)read_whole(get_only(shots_value, "shots"), 0, "shots", 0, MAX_WHOLE);
    QraceStatus status = qrace_run_options_set_shots(options_native, shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_simulate(SEXP circuit_value, SEXP options_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceSimulationOptions *options_native = read_handle(options_value, "options", "QraceSimulationOptions");
    QraceSimulationResult *result_native = NULL;
    SEXP result_owner = PROTECT(make_owner("QraceSimulationResult", free_QraceSimulationResult));
    QraceStatus status = qrace_simulate(circuit_native, options_native, &result_native);
    R_SetExternalPtrAddr(result_owner, result_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(result_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_simulation_options_new(void) {
    QraceSimulationOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceSimulationOptions", free_QraceSimulationOptions));
    QraceStatus status = qrace_simulation_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_simulation_options_set_max_qubits(SEXP options_value, SEXP max_qubits_value) {
    QraceSimulationOptions *options_native = read_handle(options_value, "options", "QraceSimulationOptions");
    size_t max_qubits_native = (size_t)read_whole(get_only(max_qubits_value, "max_qubits"), 0, "max_qubits", 0, MAX_WHOLE);
    QraceStatus status = qrace_simulation_options_set_max_qubits(options_native, max_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_simulation_options_set_noise(SEXP options_value, SEXP noise_value) {
    QraceSimulationOptions *options_native = read_handle(options_value, "options", "QraceSimulationOptions");
    QraceNoiseModel *noise_native = read_handle(noise_value, "noise", "QraceNoiseModel");
    QraceStatus status = qrace_simulation_options_set_noise(options_native, noise_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_simulation_options_set_seed(SEXP options_value, SEXP seed_value) {
    QraceSimulationOptions *options_native = read_handle(options_value, "options", "QraceSimulationOptions");
    uint64_t seed_native = (uint64_t)read_whole(get_only(seed_value, "seed"), 0, "seed", 0, MAX_WHOLE);
    QraceStatus status = qrace_simulation_options_set_seed(options_native, seed_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_simulation_options_set_shots(SEXP options_value, SEXP shots_value) {
    QraceSimulationOptions *options_native = read_handle(options_value, "options", "QraceSimulationOptions");
    uint64_t shots_native = (uint64_t)read_whole(get_only(shots_value, "shots"), 0, "shots", 0, MAX_WHOLE);
    QraceStatus status = qrace_simulation_options_set_shots(options_native, shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_simulation_result_get_counts(SEXP result_value) {
    QraceSimulationResult *result_native = read_handle(result_value, "result", "QraceSimulationResult");
    QraceCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("QraceCounts", free_QraceCounts));
    QraceStatus status = qrace_simulation_result_get_counts(result_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_simulation_result_get_seed(SEXP result_value) {
    QraceSimulationResult *result_native = read_handle(result_value, "result", "QraceSimulationResult");
    uint64_t seed_native = 0;
    QraceStatus status = qrace_simulation_result_get_seed(result_native, &seed_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)seed_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_simulation_result_get_shots(SEXP result_value) {
    QraceSimulationResult *result_native = read_handle(result_value, "result", "QraceSimulationResult");
    uint64_t shots_native = 0;
    QraceStatus status = qrace_simulation_result_get_shots(result_native, &shots_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)shots_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_sparse_pauli_op_copy(SEXP observable_value) {
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    QraceSparsePauliOp *copy_native = NULL;
    SEXP copy_owner = PROTECT(make_owner("QraceSparsePauliOp", free_QraceSparsePauliOp));
    QraceStatus status = qrace_sparse_pauli_op_copy(observable_native, &copy_native);
    R_SetExternalPtrAddr(copy_owner, copy_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(copy_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_sparse_pauli_op_from_list(SEXP labels_value, SEXP coefficients_value) {
    const char *const *labels_native = read_text_array(labels_value, "labels");
    size_t label_count_native = 0;
    label_count_native = (size_t)Rf_xlength(labels_value);
    const double *coefficients_native = read_double_array(coefficients_value, "coefficients");
    size_t coefficient_count_native = 0;
    coefficient_count_native = (size_t)Rf_xlength(coefficients_value);
    QraceSparsePauliOp *observable_native = NULL;
    SEXP observable_owner = PROTECT(make_owner("QraceSparsePauliOp", free_QraceSparsePauliOp));
    QraceStatus status = qrace_sparse_pauli_op_from_list(labels_native, label_count_native, coefficients_native, coefficient_count_native, &observable_native);
    R_SetExternalPtrAddr(observable_owner, observable_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(observable_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_sparse_pauli_op_get_term(SEXP observable_value, SEXP index_value) {
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QracePauliTerm term_native;
    memset(&term_native, 0, sizeof(term_native));
    QraceStatus status = qrace_sparse_pauli_op_get_term(observable_native, index_native, &term_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QracePauliTerm(&term_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_sparse_pauli_op_get_term_count(SEXP observable_value) {
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    size_t count_native = 0;
    QraceStatus status = qrace_sparse_pauli_op_get_term_count(observable_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_sparse_pauli_op_num_qubits(SEXP observable_value) {
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    size_t num_qubits_native = 0;
    QraceStatus status = qrace_sparse_pauli_op_num_qubits(observable_native, &num_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_qubits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_statevector_evolve(SEXP statevector_value, SEXP circuit_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceStatevector *evolved_native = NULL;
    SEXP evolved_owner = PROTECT(make_owner("QraceStatevector", free_QraceStatevector));
    QraceStatus status = qrace_statevector_evolve(statevector_native, circuit_native, &evolved_native);
    R_SetExternalPtrAddr(evolved_owner, evolved_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(evolved_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_statevector_expectation_value(SEXP statevector_value, SEXP observable_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    QraceSparsePauliOp *observable_native = read_handle(observable_value, "observable", "QraceSparsePauliOp");
    double value_native = 0;
    QraceStatus status = qrace_statevector_expectation_value(statevector_native, observable_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_statevector_from_label(SEXP label_value) {
    const char *label_native = read_text_or_null(label_value, "label");
    QraceStatevector *statevector_native = NULL;
    SEXP statevector_owner = PROTECT(make_owner("QraceStatevector", free_QraceStatevector));
    QraceStatus status = qrace_statevector_from_label(label_native, &statevector_native);
    R_SetExternalPtrAddr(statevector_owner, statevector_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(statevector_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_statevector_get_amplitude(SEXP statevector_value, SEXP index_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceComplex amplitude_native;
    memset(&amplitude_native, 0, sizeof(amplitude_native));
    QraceStatus status = qrace_statevector_get_amplitude(statevector_native, index_native, &amplitude_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceComplex(&amplitude_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_statevector_get_amplitudes(SEXP statevector_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    const QraceComplex *amplitudes_native = NULL;
    size_t amplitude_count_native = 0;
    QraceStatus status = qrace_statevector_get_amplitudes(statevector_native, &amplitudes_native, &amplitude_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceComplex_array(amplitudes_native, amplitude_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_statevector_get_memory_size(SEXP statevector_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    size_t returned = qrace_statevector_get_memory_size(statevector_native);
    return Rf_ScalarReal(get_exact((double)returned));
}

static SEXP C_qrace_statevector_get_probabilities(SEXP statevector_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    const double *probabilities_native = NULL;
    size_t probabilities_count_native = 0;
    QraceStatus status = qrace_statevector_get_probabilities(statevector_native, &probabilities_native, &probabilities_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_double_array(probabilities_native, probabilities_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_statevector_measure(SEXP statevector_value, SEXP qubits_value, SEXP seed_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const uint64_t *seed_native = read_uint64_array(get_only_or_null(seed_value, "seed"), "seed");
    QraceMeasuredState *measured_native = NULL;
    SEXP measured_owner = PROTECT(make_owner("QraceMeasuredState", free_QraceMeasuredState));
    QraceStatus status = qrace_statevector_measure(statevector_native, qubits_native, qubit_count_native, seed_native, &measured_native);
    R_SetExternalPtrAddr(measured_owner, measured_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(measured_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_statevector_num_qubits(SEXP statevector_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    size_t num_qubits_native = 0;
    QraceStatus status = qrace_statevector_num_qubits(statevector_native, &num_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)num_qubits_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_statevector_sample_counts(SEXP statevector_value, SEXP shots_value, SEXP seed_value) {
    QraceStatevector *statevector_native = read_handle(statevector_value, "statevector", "QraceStatevector");
    uint64_t shots_native = (uint64_t)read_whole(get_only(shots_value, "shots"), 0, "shots", 0, MAX_WHOLE);
    const uint64_t *seed_native = read_uint64_array(get_only_or_null(seed_value, "seed"), "seed");
    QraceCounts *counts_native = NULL;
    SEXP counts_owner = PROTECT(make_owner("QraceCounts", free_QraceCounts));
    QraceStatus status = qrace_statevector_sample_counts(statevector_native, shots_native, seed_native, &counts_native);
    R_SetExternalPtrAddr(counts_owner, counts_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(counts_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_svg_options_new(void) {
    QraceSvgOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceSvgOptions", free_QraceSvgOptions));
    QraceStatus status = qrace_svg_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_svg_options_set_fold(SEXP options_value, SEXP fold_value) {
    QraceSvgOptions *options_native = read_handle(options_value, "options", "QraceSvgOptions");
    int32_t fold_native = (int32_t)read_whole(get_only(fold_value, "fold"), 0, "fold", INT32_MIN, INT32_MAX);
    QraceStatus status = qrace_svg_options_set_fold(options_native, fold_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_svg_options_set_scale(SEXP options_value, SEXP scale_value) {
    QraceSvgOptions *options_native = read_handle(options_value, "options", "QraceSvgOptions");
    double scale_native = read_number(get_only(scale_value, "scale"), 0, "scale");
    QraceStatus status = qrace_svg_options_set_scale(options_native, scale_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_svg_options_set_theme(SEXP options_value, SEXP theme_value) {
    QraceSvgOptions *options_native = read_handle(options_value, "options", "QraceSvgOptions");
    QraceTheme theme_native = read_QraceTheme(get_only(theme_value, "theme"), 0, "theme");
    QraceStatus status = qrace_svg_options_set_theme(options_native, theme_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_svg_options_set_width(SEXP options_value, SEXP width_value) {
    QraceSvgOptions *options_native = read_handle(options_value, "options", "QraceSvgOptions");
    double width_native = read_number(get_only(width_value, "width"), 0, "width");
    QraceStatus status = qrace_svg_options_set_width(options_native, width_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_target_copy(SEXP target_value) {
    QraceTarget *target_native = read_handle(target_value, "target", "QraceTarget");
    QraceTarget *copy_native = NULL;
    SEXP copy_owner = PROTECT(make_owner("QraceTarget", free_QraceTarget));
    QraceStatus status = qrace_target_copy(target_native, &copy_native);
    R_SetExternalPtrAddr(copy_owner, copy_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(copy_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_target_from_device_config(SEXP text_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    QraceTarget *target_native = NULL;
    SEXP target_owner = PROTECT(make_owner("QraceTarget", free_QraceTarget));
    QraceStatus status = qrace_target_from_device_config(text_native, &target_native);
    R_SetExternalPtrAddr(target_owner, target_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(target_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_target_get_coupling(SEXP target_value, SEXP index_value) {
    QraceTarget *target_native = read_handle(target_value, "target", "QraceTarget");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceCoupling coupling_native;
    memset(&coupling_native, 0, sizeof(coupling_native));
    QraceStatus status = qrace_target_get_coupling(target_native, index_native, &coupling_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceCoupling(&coupling_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_target_get_coupling_count(SEXP target_value) {
    QraceTarget *target_native = read_handle(target_value, "target", "QraceTarget");
    size_t count_native = 0;
    QraceStatus status = qrace_target_get_coupling_count(target_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_target_get_qubits(SEXP target_value) {
    QraceTarget *target_native = read_handle(target_value, "target", "QraceTarget");
    const size_t *qubits_native = NULL;
    size_t qubit_count_native = 0;
    QraceStatus status = qrace_target_get_qubits(target_native, &qubits_native, &qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_size_array(qubits_native, qubit_count_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_target_new(SEXP num_qubits_value, SEXP couplings_value, SEXP basis_gates_value) {
    size_t num_qubits_native = (size_t)read_whole(get_only(num_qubits_value, "num_qubits"), 0, "num_qubits", 0, MAX_WHOLE);
    const QraceCoupling *couplings_native = read_QraceCoupling_array(couplings_value, "couplings");
    size_t coupling_count_native = 0;
    coupling_count_native = (size_t)Rf_xlength(couplings_value);
    const char *const *basis_gates_native = read_text_array(basis_gates_value, "basis_gates");
    size_t basis_gate_count_native = 0;
    basis_gate_count_native = (size_t)Rf_xlength(basis_gates_value);
    QraceTarget *target_native = NULL;
    SEXP target_owner = PROTECT(make_owner("QraceTarget", free_QraceTarget));
    QraceStatus status = qrace_target_new(num_qubits_native, couplings_native, coupling_count_native, basis_gates_native, basis_gate_count_native, &target_native);
    R_SetExternalPtrAddr(target_owner, target_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(target_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_transpile(SEXP circuit_value, SEXP target_value, SEXP options_value) {
    QraceQuantumCircuit *circuit_native = read_handle(circuit_value, "circuit", "QraceQuantumCircuit");
    QraceTarget *target_native = read_handle(target_value, "target", "QraceTarget");
    QraceTranspileOptions *options_native = read_handle(options_value, "options", "QraceTranspileOptions");
    QraceFittedCircuit *fitted_native = NULL;
    SEXP fitted_owner = PROTECT(make_owner("QraceFittedCircuit", free_QraceFittedCircuit));
    QraceStatus status = qrace_transpile(circuit_native, target_native, options_native, &fitted_native);
    R_SetExternalPtrAddr(fitted_owner, fitted_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(fitted_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_transpile_options_new(void) {
    QraceTranspileOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceTranspileOptions", free_QraceTranspileOptions));
    QraceStatus status = qrace_transpile_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_transpile_options_set_initial_layout(SEXP options_value, SEXP qubits_value) {
    QraceTranspileOptions *options_native = read_handle(options_value, "options", "QraceTranspileOptions");
    const size_t *qubits_native = read_size_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    QraceStatus status = qrace_transpile_options_set_initial_layout(options_native, qubits_native, qubit_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_transpile_options_set_optimization_level(SEXP options_value, SEXP level_value) {
    QraceTranspileOptions *options_native = read_handle(options_value, "options", "QraceTranspileOptions");
    uint8_t level_native = (uint8_t)read_whole(get_only(level_value, "level"), 0, "level", 0, UINT8_MAX);
    QraceStatus status = qrace_transpile_options_set_optimization_level(options_native, level_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_transpile_options_set_should_reset_qubits(SEXP options_value, SEXP should_reset_qubits_value) {
    QraceTranspileOptions *options_native = read_handle(options_value, "options", "QraceTranspileOptions");
    bool should_reset_qubits_native = read_flag(get_only(should_reset_qubits_value, "should_reset_qubits"), 0, "should_reset_qubits");
    QraceStatus status = qrace_transpile_options_set_should_reset_qubits(options_native, should_reset_qubits_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

const R_CallMethodDef qrace_functions[] = {
    {"C_qrace_backend_free", (DL_FUNC)&C_qrace_backend_free, 1},
    {"C_qrace_backends_free", (DL_FUNC)&C_qrace_backends_free, 1},
    {"C_qrace_bookings_free", (DL_FUNC)&C_qrace_bookings_free, 1},
    {"C_qrace_circuits_free", (DL_FUNC)&C_qrace_circuits_free, 1},
    {"C_qrace_counts_free", (DL_FUNC)&C_qrace_counts_free, 1},
    {"C_qrace_draw_options_free", (DL_FUNC)&C_qrace_draw_options_free, 1},
    {"C_qrace_fitted_circuit_free", (DL_FUNC)&C_qrace_fitted_circuit_free, 1},
    {"C_qrace_gradient_free", (DL_FUNC)&C_qrace_gradient_free, 1},
    {"C_qrace_histogram_options_free", (DL_FUNC)&C_qrace_histogram_options_free, 1},
    {"C_qrace_histogram_runs_free", (DL_FUNC)&C_qrace_histogram_runs_free, 1},
    {"C_qrace_instructions_free", (DL_FUNC)&C_qrace_instructions_free, 1},
    {"C_qrace_job_free", (DL_FUNC)&C_qrace_job_free, 1},
    {"C_qrace_job_data_free", (DL_FUNC)&C_qrace_job_data_free, 1},
    {"C_qrace_job_result_free", (DL_FUNC)&C_qrace_job_result_free, 1},
    {"C_qrace_latex_options_free", (DL_FUNC)&C_qrace_latex_options_free, 1},
    {"C_qrace_measured_bits_free", (DL_FUNC)&C_qrace_measured_bits_free, 1},
    {"C_qrace_measured_state_free", (DL_FUNC)&C_qrace_measured_state_free, 1},
    {"C_qrace_noise_model_free", (DL_FUNC)&C_qrace_noise_model_free, 1},
    {"C_qrace_projects_free", (DL_FUNC)&C_qrace_projects_free, 1},
    {"C_qrace_provider_free", (DL_FUNC)&C_qrace_provider_free, 1},
    {"C_qrace_quantum_circuit_free", (DL_FUNC)&C_qrace_quantum_circuit_free, 1},
    {"C_qrace_requests_free", (DL_FUNC)&C_qrace_requests_free, 1},
    {"C_qrace_run_options_free", (DL_FUNC)&C_qrace_run_options_free, 1},
    {"C_qrace_simulation_options_free", (DL_FUNC)&C_qrace_simulation_options_free, 1},
    {"C_qrace_simulation_result_free", (DL_FUNC)&C_qrace_simulation_result_free, 1},
    {"C_qrace_sparse_pauli_op_free", (DL_FUNC)&C_qrace_sparse_pauli_op_free, 1},
    {"C_qrace_statevector_free", (DL_FUNC)&C_qrace_statevector_free, 1},
    {"C_qrace_svg_options_free", (DL_FUNC)&C_qrace_svg_options_free, 1},
    {"C_qrace_target_free", (DL_FUNC)&C_qrace_target_free, 1},
    {"C_qrace_transpile_options_free", (DL_FUNC)&C_qrace_transpile_options_free, 1},
    {"C_qrace_adder", (DL_FUNC)&C_qrace_adder, 1},
    {"C_qrace_backend_cancel_booking", (DL_FUNC)&C_qrace_backend_cancel_booking, 2},
    {"C_qrace_backend_change_booking", (DL_FUNC)&C_qrace_backend_change_booking, 4},
    {"C_qrace_backend_create_booking", (DL_FUNC)&C_qrace_backend_create_booking, 3},
    {"C_qrace_backend_get_booking_rules", (DL_FUNC)&C_qrace_backend_get_booking_rules, 1},
    {"C_qrace_backend_get_bookings", (DL_FUNC)&C_qrace_backend_get_bookings, 1},
    {"C_qrace_backend_get_info", (DL_FUNC)&C_qrace_backend_get_info, 1},
    {"C_qrace_backend_get_my_bookings", (DL_FUNC)&C_qrace_backend_get_my_bookings, 1},
    {"C_qrace_backend_get_target", (DL_FUNC)&C_qrace_backend_get_target, 1},
    {"C_qrace_backend_run", (DL_FUNC)&C_qrace_backend_run, 3},
    {"C_qrace_backends_get_backend", (DL_FUNC)&C_qrace_backends_get_backend, 2},
    {"C_qrace_backends_get_count", (DL_FUNC)&C_qrace_backends_get_count, 1},
    {"C_qrace_bookings_get_booking", (DL_FUNC)&C_qrace_bookings_get_booking, 2},
    {"C_qrace_bookings_get_count", (DL_FUNC)&C_qrace_bookings_get_count, 1},
    {"C_qrace_circuits_add", (DL_FUNC)&C_qrace_circuits_add, 2},
    {"C_qrace_circuits_new", (DL_FUNC)&C_qrace_circuits_new, 0},
    {"C_qrace_convert_qasm2", (DL_FUNC)&C_qrace_convert_qasm2, 1},
    {"C_qrace_counts_from_list", (DL_FUNC)&C_qrace_counts_from_list, 2},
    {"C_qrace_counts_get", (DL_FUNC)&C_qrace_counts_get, 2},
    {"C_qrace_counts_get_count", (DL_FUNC)&C_qrace_counts_get_count, 1},
    {"C_qrace_draw", (DL_FUNC)&C_qrace_draw, 2},
    {"C_qrace_draw_histogram_of_runs_svg", (DL_FUNC)&C_qrace_draw_histogram_of_runs_svg, 2},
    {"C_qrace_draw_histogram_svg", (DL_FUNC)&C_qrace_draw_histogram_svg, 2},
    {"C_qrace_draw_latex", (DL_FUNC)&C_qrace_draw_latex, 2},
    {"C_qrace_draw_options_new", (DL_FUNC)&C_qrace_draw_options_new, 0},
    {"C_qrace_draw_options_set_fold", (DL_FUNC)&C_qrace_draw_options_set_fold, 2},
    {"C_qrace_draw_svg", (DL_FUNC)&C_qrace_draw_svg, 2},
    {"C_qrace_efficient_su2", (DL_FUNC)&C_qrace_efficient_su2, 3},
    {"C_qrace_estimate_expectation_value", (DL_FUNC)&C_qrace_estimate_expectation_value, 3},
    {"C_qrace_fitted_circuit_get_circuit", (DL_FUNC)&C_qrace_fitted_circuit_get_circuit, 1},
    {"C_qrace_fitted_circuit_get_final_layout", (DL_FUNC)&C_qrace_fitted_circuit_get_final_layout, 1},
    {"C_qrace_fitted_circuit_get_initial_layout", (DL_FUNC)&C_qrace_fitted_circuit_get_initial_layout, 1},
    {"C_qrace_format_qasm", (DL_FUNC)&C_qrace_format_qasm, 1},
    {"C_qrace_get_counts_of_shots", (DL_FUNC)&C_qrace_get_counts_of_shots, 2},
    {"C_qrace_get_expectation_value", (DL_FUNC)&C_qrace_get_expectation_value, 2},
    {"C_qrace_get_expectation_value_of_counts", (DL_FUNC)&C_qrace_get_expectation_value_of_counts, 2},
    {"C_qrace_get_gradient", (DL_FUNC)&C_qrace_get_gradient, 4},
    {"C_qrace_get_statevector", (DL_FUNC)&C_qrace_get_statevector, 1},
    {"C_qrace_get_version", (DL_FUNC)&C_qrace_get_version, 0},
    {"C_qrace_gradient_get_values", (DL_FUNC)&C_qrace_gradient_get_values, 1},
    {"C_qrace_grover_operator", (DL_FUNC)&C_qrace_grover_operator, 2},
    {"C_qrace_grover_oracle", (DL_FUNC)&C_qrace_grover_oracle, 1},
    {"C_qrace_histogram_options_new", (DL_FUNC)&C_qrace_histogram_options_new, 0},
    {"C_qrace_histogram_options_set_scale", (DL_FUNC)&C_qrace_histogram_options_set_scale, 2},
    {"C_qrace_histogram_options_set_should_show_probabilities", (DL_FUNC)&C_qrace_histogram_options_set_should_show_probabilities, 2},
    {"C_qrace_histogram_options_set_theme", (DL_FUNC)&C_qrace_histogram_options_set_theme, 2},
    {"C_qrace_histogram_runs_add", (DL_FUNC)&C_qrace_histogram_runs_add, 3},
    {"C_qrace_histogram_runs_new", (DL_FUNC)&C_qrace_histogram_runs_new, 0},
    {"C_qrace_instructions_get_clbits", (DL_FUNC)&C_qrace_instructions_get_clbits, 2},
    {"C_qrace_instructions_get_condition_clbits", (DL_FUNC)&C_qrace_instructions_get_condition_clbits, 2},
    {"C_qrace_instructions_get_condition_values", (DL_FUNC)&C_qrace_instructions_get_condition_values, 2},
    {"C_qrace_instructions_get_count", (DL_FUNC)&C_qrace_instructions_get_count, 1},
    {"C_qrace_instructions_get_else_block", (DL_FUNC)&C_qrace_instructions_get_else_block, 2},
    {"C_qrace_instructions_get_if_block", (DL_FUNC)&C_qrace_instructions_get_if_block, 2},
    {"C_qrace_instructions_get_name", (DL_FUNC)&C_qrace_instructions_get_name, 2},
    {"C_qrace_instructions_get_params", (DL_FUNC)&C_qrace_instructions_get_params, 2},
    {"C_qrace_instructions_get_qubits", (DL_FUNC)&C_qrace_instructions_get_qubits, 2},
    {"C_qrace_job_cancel", (DL_FUNC)&C_qrace_job_cancel, 1},
    {"C_qrace_job_data_get_info", (DL_FUNC)&C_qrace_job_data_get_info, 1},
    {"C_qrace_job_data_get_measurement", (DL_FUNC)&C_qrace_job_data_get_measurement, 2},
    {"C_qrace_job_data_get_points", (DL_FUNC)&C_qrace_job_data_get_points, 2},
    {"C_qrace_job_data_read", (DL_FUNC)&C_qrace_job_data_read, 1},
    {"C_qrace_job_get_data", (DL_FUNC)&C_qrace_job_get_data, 1},
    {"C_qrace_job_get_id", (DL_FUNC)&C_qrace_job_get_id, 1},
    {"C_qrace_job_get_result", (DL_FUNC)&C_qrace_job_get_result, 1},
    {"C_qrace_job_get_status", (DL_FUNC)&C_qrace_job_get_status, 1},
    {"C_qrace_job_result_get_circuit_count", (DL_FUNC)&C_qrace_job_result_get_circuit_count, 1},
    {"C_qrace_job_result_get_counts", (DL_FUNC)&C_qrace_job_result_get_counts, 2},
    {"C_qrace_job_result_get_meas_level", (DL_FUNC)&C_qrace_job_result_get_meas_level, 1},
    {"C_qrace_job_result_get_measured_bit_count", (DL_FUNC)&C_qrace_job_result_get_measured_bit_count, 2},
    {"C_qrace_job_result_get_memory", (DL_FUNC)&C_qrace_job_result_get_memory, 2},
    {"C_qrace_job_result_get_points", (DL_FUNC)&C_qrace_job_result_get_points, 3},
    {"C_qrace_job_result_get_shots", (DL_FUNC)&C_qrace_job_result_get_shots, 1},
    {"C_qrace_job_save_data", (DL_FUNC)&C_qrace_job_save_data, 2},
    {"C_qrace_job_wait", (DL_FUNC)&C_qrace_job_wait, 2},
    {"C_qrace_latex_options_new", (DL_FUNC)&C_qrace_latex_options_new, 0},
    {"C_qrace_latex_options_set_fold", (DL_FUNC)&C_qrace_latex_options_set_fold, 2},
    {"C_qrace_measured_bits_new", (DL_FUNC)&C_qrace_measured_bits_new, 0},
    {"C_qrace_measured_bits_set", (DL_FUNC)&C_qrace_measured_bits_set, 3},
    {"C_qrace_measured_state_get_statevector", (DL_FUNC)&C_qrace_measured_state_get_statevector, 1},
    {"C_qrace_measured_state_get_value", (DL_FUNC)&C_qrace_measured_state_get_value, 1},
    {"C_qrace_multiplier", (DL_FUNC)&C_qrace_multiplier, 1},
    {"C_qrace_noise_model_add_local", (DL_FUNC)&C_qrace_noise_model_add_local, 4},
    {"C_qrace_noise_model_new", (DL_FUNC)&C_qrace_noise_model_new, 0},
    {"C_qrace_noise_model_set_bit_flip", (DL_FUNC)&C_qrace_noise_model_set_bit_flip, 2},
    {"C_qrace_noise_model_set_depolarizing", (DL_FUNC)&C_qrace_noise_model_set_depolarizing, 2},
    {"C_qrace_noise_model_set_depolarizing_pair", (DL_FUNC)&C_qrace_noise_model_set_depolarizing_pair, 2},
    {"C_qrace_noise_model_set_depolarizing_two_qubit", (DL_FUNC)&C_qrace_noise_model_set_depolarizing_two_qubit, 2},
    {"C_qrace_noise_model_set_phase_flip", (DL_FUNC)&C_qrace_noise_model_set_phase_flip, 2},
    {"C_qrace_noise_model_set_readout_0_as_1", (DL_FUNC)&C_qrace_noise_model_set_readout_0_as_1, 2},
    {"C_qrace_noise_model_set_readout_1_as_0", (DL_FUNC)&C_qrace_noise_model_set_readout_1_as_0, 2},
    {"C_qrace_noise_model_set_relaxation", (DL_FUNC)&C_qrace_noise_model_set_relaxation, 4},
    {"C_qrace_optimal_num_iterations", (DL_FUNC)&C_qrace_optimal_num_iterations, 2},
    {"C_qrace_phase_estimation", (DL_FUNC)&C_qrace_phase_estimation, 2},
    {"C_qrace_prepare_state", (DL_FUNC)&C_qrace_prepare_state, 1},
    {"C_qrace_projects_get_count", (DL_FUNC)&C_qrace_projects_get_count, 1},
    {"C_qrace_projects_get_project", (DL_FUNC)&C_qrace_projects_get_project, 2},
    {"C_qrace_provider_create_time_request", (DL_FUNC)&C_qrace_provider_create_time_request, 4},
    {"C_qrace_provider_get_backend", (DL_FUNC)&C_qrace_provider_get_backend, 2},
    {"C_qrace_provider_get_backends", (DL_FUNC)&C_qrace_provider_get_backends, 1},
    {"C_qrace_provider_get_for_user", (DL_FUNC)&C_qrace_provider_get_for_user, 2},
    {"C_qrace_provider_get_job", (DL_FUNC)&C_qrace_provider_get_job, 2},
    {"C_qrace_provider_get_projects", (DL_FUNC)&C_qrace_provider_get_projects, 1},
    {"C_qrace_provider_get_requests", (DL_FUNC)&C_qrace_provider_get_requests, 1},
    {"C_qrace_provider_new", (DL_FUNC)&C_qrace_provider_new, 2},
    {"C_qrace_provider_new_with_key", (DL_FUNC)&C_qrace_provider_new_with_key, 3},
    {"C_qrace_qaoa_ansatz", (DL_FUNC)&C_qrace_qaoa_ansatz, 2},
    {"C_qrace_qft", (DL_FUNC)&C_qrace_qft, 1},
    {"C_qrace_quantum_circuit_add_classical_register", (DL_FUNC)&C_qrace_quantum_circuit_add_classical_register, 3},
    {"C_qrace_quantum_circuit_add_quantum_register", (DL_FUNC)&C_qrace_quantum_circuit_add_quantum_register, 3},
    {"C_qrace_quantum_circuit_append", (DL_FUNC)&C_qrace_quantum_circuit_append, 4},
    {"C_qrace_quantum_circuit_append_expressions", (DL_FUNC)&C_qrace_quantum_circuit_append_expressions, 4},
    {"C_qrace_quantum_circuit_assign_parameters", (DL_FUNC)&C_qrace_quantum_circuit_assign_parameters, 3},
    {"C_qrace_quantum_circuit_barrier", (DL_FUNC)&C_qrace_quantum_circuit_barrier, 2},
    {"C_qrace_quantum_circuit_compose", (DL_FUNC)&C_qrace_quantum_circuit_compose, 4},
    {"C_qrace_quantum_circuit_control", (DL_FUNC)&C_qrace_quantum_circuit_control, 2},
    {"C_qrace_quantum_circuit_copy", (DL_FUNC)&C_qrace_quantum_circuit_copy, 1},
    {"C_qrace_quantum_circuit_count_ops", (DL_FUNC)&C_qrace_quantum_circuit_count_ops, 1},
    {"C_qrace_quantum_circuit_delay", (DL_FUNC)&C_qrace_quantum_circuit_delay, 4},
    {"C_qrace_quantum_circuit_depth", (DL_FUNC)&C_qrace_quantum_circuit_depth, 1},
    {"C_qrace_quantum_circuit_from_qasm", (DL_FUNC)&C_qrace_quantum_circuit_from_qasm, 1},
    {"C_qrace_quantum_circuit_from_qasm_file", (DL_FUNC)&C_qrace_quantum_circuit_from_qasm_file, 1},
    {"C_qrace_quantum_circuit_get_creg", (DL_FUNC)&C_qrace_quantum_circuit_get_creg, 2},
    {"C_qrace_quantum_circuit_get_creg_count", (DL_FUNC)&C_qrace_quantum_circuit_get_creg_count, 1},
    {"C_qrace_quantum_circuit_get_instructions", (DL_FUNC)&C_qrace_quantum_circuit_get_instructions, 1},
    {"C_qrace_quantum_circuit_get_parameter", (DL_FUNC)&C_qrace_quantum_circuit_get_parameter, 2},
    {"C_qrace_quantum_circuit_get_parameter_count", (DL_FUNC)&C_qrace_quantum_circuit_get_parameter_count, 1},
    {"C_qrace_quantum_circuit_get_qreg", (DL_FUNC)&C_qrace_quantum_circuit_get_qreg, 2},
    {"C_qrace_quantum_circuit_get_qreg_count", (DL_FUNC)&C_qrace_quantum_circuit_get_qreg_count, 1},
    {"C_qrace_quantum_circuit_inverse", (DL_FUNC)&C_qrace_quantum_circuit_inverse, 1},
    {"C_qrace_quantum_circuit_measure", (DL_FUNC)&C_qrace_quantum_circuit_measure, 3},
    {"C_qrace_quantum_circuit_measure_all", (DL_FUNC)&C_qrace_quantum_circuit_measure_all, 1},
    {"C_qrace_quantum_circuit_new", (DL_FUNC)&C_qrace_quantum_circuit_new, 2},
    {"C_qrace_quantum_circuit_num_clbits", (DL_FUNC)&C_qrace_quantum_circuit_num_clbits, 1},
    {"C_qrace_quantum_circuit_num_qubits", (DL_FUNC)&C_qrace_quantum_circuit_num_qubits, 1},
    {"C_qrace_quantum_circuit_power", (DL_FUNC)&C_qrace_quantum_circuit_power, 2},
    {"C_qrace_quantum_circuit_reset", (DL_FUNC)&C_qrace_quantum_circuit_reset, 2},
    {"C_qrace_quantum_circuit_size", (DL_FUNC)&C_qrace_quantum_circuit_size, 1},
    {"C_qrace_quantum_circuit_to_qasm", (DL_FUNC)&C_qrace_quantum_circuit_to_qasm, 1},
    {"C_qrace_real_amplitudes", (DL_FUNC)&C_qrace_real_amplitudes, 3},
    {"C_qrace_requests_get_count", (DL_FUNC)&C_qrace_requests_get_count, 1},
    {"C_qrace_requests_get_request", (DL_FUNC)&C_qrace_requests_get_request, 2},
    {"C_qrace_run_options_new", (DL_FUNC)&C_qrace_run_options_new, 0},
    {"C_qrace_run_options_set_meas_level", (DL_FUNC)&C_qrace_run_options_set_meas_level, 2},
    {"C_qrace_run_options_set_meas_return", (DL_FUNC)&C_qrace_run_options_set_meas_return, 2},
    {"C_qrace_run_options_set_project_id", (DL_FUNC)&C_qrace_run_options_set_project_id, 2},
    {"C_qrace_run_options_set_shots", (DL_FUNC)&C_qrace_run_options_set_shots, 2},
    {"C_qrace_simulate", (DL_FUNC)&C_qrace_simulate, 2},
    {"C_qrace_simulation_options_new", (DL_FUNC)&C_qrace_simulation_options_new, 0},
    {"C_qrace_simulation_options_set_max_qubits", (DL_FUNC)&C_qrace_simulation_options_set_max_qubits, 2},
    {"C_qrace_simulation_options_set_noise", (DL_FUNC)&C_qrace_simulation_options_set_noise, 2},
    {"C_qrace_simulation_options_set_seed", (DL_FUNC)&C_qrace_simulation_options_set_seed, 2},
    {"C_qrace_simulation_options_set_shots", (DL_FUNC)&C_qrace_simulation_options_set_shots, 2},
    {"C_qrace_simulation_result_get_counts", (DL_FUNC)&C_qrace_simulation_result_get_counts, 1},
    {"C_qrace_simulation_result_get_seed", (DL_FUNC)&C_qrace_simulation_result_get_seed, 1},
    {"C_qrace_simulation_result_get_shots", (DL_FUNC)&C_qrace_simulation_result_get_shots, 1},
    {"C_qrace_sparse_pauli_op_copy", (DL_FUNC)&C_qrace_sparse_pauli_op_copy, 1},
    {"C_qrace_sparse_pauli_op_from_list", (DL_FUNC)&C_qrace_sparse_pauli_op_from_list, 2},
    {"C_qrace_sparse_pauli_op_get_term", (DL_FUNC)&C_qrace_sparse_pauli_op_get_term, 2},
    {"C_qrace_sparse_pauli_op_get_term_count", (DL_FUNC)&C_qrace_sparse_pauli_op_get_term_count, 1},
    {"C_qrace_sparse_pauli_op_num_qubits", (DL_FUNC)&C_qrace_sparse_pauli_op_num_qubits, 1},
    {"C_qrace_statevector_evolve", (DL_FUNC)&C_qrace_statevector_evolve, 2},
    {"C_qrace_statevector_expectation_value", (DL_FUNC)&C_qrace_statevector_expectation_value, 2},
    {"C_qrace_statevector_from_label", (DL_FUNC)&C_qrace_statevector_from_label, 1},
    {"C_qrace_statevector_get_amplitude", (DL_FUNC)&C_qrace_statevector_get_amplitude, 2},
    {"C_qrace_statevector_get_amplitudes", (DL_FUNC)&C_qrace_statevector_get_amplitudes, 1},
    {"C_qrace_statevector_get_memory_size", (DL_FUNC)&C_qrace_statevector_get_memory_size, 1},
    {"C_qrace_statevector_get_probabilities", (DL_FUNC)&C_qrace_statevector_get_probabilities, 1},
    {"C_qrace_statevector_measure", (DL_FUNC)&C_qrace_statevector_measure, 3},
    {"C_qrace_statevector_num_qubits", (DL_FUNC)&C_qrace_statevector_num_qubits, 1},
    {"C_qrace_statevector_sample_counts", (DL_FUNC)&C_qrace_statevector_sample_counts, 3},
    {"C_qrace_svg_options_new", (DL_FUNC)&C_qrace_svg_options_new, 0},
    {"C_qrace_svg_options_set_fold", (DL_FUNC)&C_qrace_svg_options_set_fold, 2},
    {"C_qrace_svg_options_set_scale", (DL_FUNC)&C_qrace_svg_options_set_scale, 2},
    {"C_qrace_svg_options_set_theme", (DL_FUNC)&C_qrace_svg_options_set_theme, 2},
    {"C_qrace_svg_options_set_width", (DL_FUNC)&C_qrace_svg_options_set_width, 2},
    {"C_qrace_target_copy", (DL_FUNC)&C_qrace_target_copy, 1},
    {"C_qrace_target_from_device_config", (DL_FUNC)&C_qrace_target_from_device_config, 1},
    {"C_qrace_target_get_coupling", (DL_FUNC)&C_qrace_target_get_coupling, 2},
    {"C_qrace_target_get_coupling_count", (DL_FUNC)&C_qrace_target_get_coupling_count, 1},
    {"C_qrace_target_get_qubits", (DL_FUNC)&C_qrace_target_get_qubits, 1},
    {"C_qrace_target_new", (DL_FUNC)&C_qrace_target_new, 3},
    {"C_qrace_transpile", (DL_FUNC)&C_qrace_transpile, 3},
    {"C_qrace_transpile_options_new", (DL_FUNC)&C_qrace_transpile_options_new, 0},
    {"C_qrace_transpile_options_set_initial_layout", (DL_FUNC)&C_qrace_transpile_options_set_initial_layout, 2},
    {"C_qrace_transpile_options_set_optimization_level", (DL_FUNC)&C_qrace_transpile_options_set_optimization_level, 2},
    {"C_qrace_transpile_options_set_should_reset_qubits", (DL_FUNC)&C_qrace_transpile_options_set_should_reset_qubits, 2},
    {NULL, NULL, 0},
};
