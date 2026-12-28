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
//
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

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

#include "rfqontrol_twin.h"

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

static inline RfqFormat read_RfqFormat(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"json", "yaml", "toml"};
    static const RfqFormat variants[] = {RFQ_FORMAT_JSON, RFQ_FORMAT_YAML, RFQ_FORMAT_TOML};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_RfqFormat_name(RfqFormat variant) {
    switch (variant) {
    case RFQ_FORMAT_JSON: return "json";
    case RFQ_FORMAT_YAML: return "yaml";
    case RFQ_FORMAT_TOML: return "toml";
    }
    Rf_error("the library gave %d, which is no RfqFormat: it is of another version", (int)variant);
}

static inline RfqTwinModuleType read_RfqTwinModuleType(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"qcm", "qcm_rf", "qrm", "qrm_rf", "qtm"};
    static const RfqTwinModuleType variants[] = {RFQ_TWIN_QCM, RFQ_TWIN_QCM_RF, RFQ_TWIN_QRM, RFQ_TWIN_QRM_RF, RFQ_TWIN_QTM};
    return variants[read_choice(value, index, name, choices, 5)];
}

static inline const char *get_RfqTwinModuleType_name(RfqTwinModuleType variant) {
    switch (variant) {
    case RFQ_TWIN_QCM: return "qcm";
    case RFQ_TWIN_QCM_RF: return "qcm_rf";
    case RFQ_TWIN_QRM: return "qrm";
    case RFQ_TWIN_QRM_RF: return "qrm_rf";
    case RFQ_TWIN_QTM: return "qtm";
    }
    Rf_error("the library gave %d, which is no RfqTwinModuleType: it is of another version", (int)variant);
}

static inline RfqTwinPhaseDirection read_RfqTwinPhaseDirection(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"behind", "ahead"};
    static const RfqTwinPhaseDirection variants[] = {RFQ_TWIN_PHASE_BEHIND, RFQ_TWIN_PHASE_AHEAD};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_RfqTwinPhaseDirection_name(RfqTwinPhaseDirection variant) {
    switch (variant) {
    case RFQ_TWIN_PHASE_BEHIND: return "behind";
    case RFQ_TWIN_PHASE_AHEAD: return "ahead";
    }
    Rf_error("the library gave %d, which is no RfqTwinPhaseDirection: it is of another version", (int)variant);
}

static inline const char *get_RfqTwinStatus_name(RfqTwinStatus variant) {
    switch (variant) {
    case RFQ_TWIN_OK: return "ok";
    case RFQ_TWIN_INVALID_INPUT: return "invalid_input";
    case RFQ_TWIN_LISTEN_ERROR: return "listen_error";
    case RFQ_TWIN_INTERNAL_ERROR: return "internal_error";
    }
    Rf_error("the library gave %d, which is no RfqTwinStatus: it is of another version", (int)variant);
}

static inline const double *read_double_array(SEXP array, const char *name);
static inline const RfqTwinTransmon *read_RfqTwinTransmon_array(SEXP array, const char *name);
static inline const RfqTwinResonator *read_RfqTwinResonator_array(SEXP array, const char *name);
static inline const RfqTwinCoupler *read_RfqTwinCoupler_array(SEXP array, const char *name);
static inline const bool *read_bool_array(SEXP array, const char *name);
static inline const uint64_t *read_uint64_array(SEXP array, const char *name);
static inline const uint32_t *read_uint32_array(SEXP array, const char *name);
static inline const RfqTwinModule *read_RfqTwinModule_array(SEXP array, const char *name);
static inline const char *const *read_text_array(SEXP array, const char *name);
static inline const RfqTwinCluster *read_RfqTwinCluster_array(SEXP array, const char *name);
static inline const RfqTwinDrive *read_RfqTwinDrive_array(SEXP array, const char *name);
static inline const RfqTwinFeedline *read_RfqTwinFeedline_array(SEXP array, const char *name);
static inline const RfqTwinFluxLine *read_RfqTwinFluxLine_array(SEXP array, const char *name);
static inline const RfqTwinBiasLine *read_RfqTwinBiasLine_array(SEXP array, const char *name);
static inline const RfqTwinCrosstalk *read_RfqTwinCrosstalk_array(SEXP array, const char *name);
static inline SEXP make_RfqTwinRack_array(const RfqTwinRack *values, size_t count);
static inline SEXP make_RfqTwinClusterAddress_array(const RfqTwinClusterAddress *values, size_t count);
static inline SEXP make_RfqTwinTransmon_array(const RfqTwinTransmon *values, size_t count);
static inline SEXP make_RfqTwinResonator_array(const RfqTwinResonator *values, size_t count);
static inline SEXP make_RfqTwinCoupler_array(const RfqTwinCoupler *values, size_t count);
static inline SEXP make_text_array(const char *const *values, size_t count);
static inline SEXP make_double_array(const double *values, size_t count);
static inline SEXP make_RfqTwinDrive_array(const RfqTwinDrive *values, size_t count);
static inline SEXP make_RfqTwinFeedline_array(const RfqTwinFeedline *values, size_t count);
static inline SEXP make_RfqTwinFluxLine_array(const RfqTwinFluxLine *values, size_t count);
static inline SEXP make_RfqTwinBiasLine_array(const RfqTwinBiasLine *values, size_t count);
static inline SEXP make_RfqTwinCrosstalk_array(const RfqTwinCrosstalk *values, size_t count);
static inline SEXP make_RfqTwinAddresses(const RfqTwinAddresses *native);
static inline RfqTwinBiasLine read_RfqTwinBiasLine(SEXP list, const char *name);
static inline SEXP make_RfqTwinBiasLine(const RfqTwinBiasLine *native);
static inline RfqTwinChipValues read_RfqTwinChipValues(SEXP list, const char *name);
static inline SEXP make_RfqTwinChipValues(const RfqTwinChipValues *native);
static inline RfqTwinCluster read_RfqTwinCluster(SEXP list, const char *name);
static inline SEXP make_RfqTwinClusterAddress(const RfqTwinClusterAddress *native);
static inline RfqTwinConnector read_RfqTwinConnector(SEXP list, const char *name);
static inline SEXP make_RfqTwinConnector(const RfqTwinConnector *native);
static inline RfqTwinCoupler read_RfqTwinCoupler(SEXP list, const char *name);
static inline SEXP make_RfqTwinCoupler(const RfqTwinCoupler *native);
static inline RfqTwinCrosstalk read_RfqTwinCrosstalk(SEXP list, const char *name);
static inline SEXP make_RfqTwinCrosstalk(const RfqTwinCrosstalk *native);
static inline RfqTwinDrive read_RfqTwinDrive(SEXP list, const char *name);
static inline SEXP make_RfqTwinDrive(const RfqTwinDrive *native);
static inline RfqTwinFeedline read_RfqTwinFeedline(SEXP list, const char *name);
static inline SEXP make_RfqTwinFeedline(const RfqTwinFeedline *native);
static inline RfqTwinFluxLine read_RfqTwinFluxLine(SEXP list, const char *name);
static inline SEXP make_RfqTwinFluxLine(const RfqTwinFluxLine *native);
static inline RfqTwinModule read_RfqTwinModule(SEXP list, const char *name);
static inline RfqTwinOptions read_RfqTwinOptions(SEXP list, const char *name);
static inline SEXP make_RfqTwinRack(const RfqTwinRack *native);
static inline RfqTwinResonator read_RfqTwinResonator(SEXP list, const char *name);
static inline SEXP make_RfqTwinResonator(const RfqTwinResonator *native);
static inline RfqTwinTransmon read_RfqTwinTransmon(SEXP list, const char *name);
static inline SEXP make_RfqTwinTransmon(const RfqTwinTransmon *native);
static inline RfqTwinWiringValues read_RfqTwinWiringValues(SEXP list, const char *name);
static inline SEXP make_RfqTwinWiringValues(const RfqTwinWiringValues *native);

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

static inline const RfqTwinTransmon *read_RfqTwinTransmon_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinTransmon *values = (RfqTwinTransmon *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinTransmon));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinTransmon(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTwinResonator *read_RfqTwinResonator_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinResonator *values = (RfqTwinResonator *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinResonator));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinResonator(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTwinCoupler *read_RfqTwinCoupler_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinCoupler *values = (RfqTwinCoupler *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinCoupler));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinCoupler(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const bool *read_bool_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    bool *values = (bool *)R_alloc((size_t)Rf_xlength(array), sizeof(bool));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_flag(array, index, name);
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

static inline const uint32_t *read_uint32_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    uint32_t *values = (uint32_t *)R_alloc((size_t)Rf_xlength(array), sizeof(uint32_t));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = (uint32_t)read_whole(array, index, name, 0, UINT32_MAX);
    }
    return values;
}

static inline const RfqTwinModule *read_RfqTwinModule_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinModule *values = (RfqTwinModule *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinModule));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinModule(VECTOR_ELT(array, index), name);
    }
    return values;
}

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

static inline const RfqTwinCluster *read_RfqTwinCluster_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinCluster *values = (RfqTwinCluster *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinCluster));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinCluster(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTwinDrive *read_RfqTwinDrive_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinDrive *values = (RfqTwinDrive *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinDrive));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinDrive(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTwinFeedline *read_RfqTwinFeedline_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinFeedline *values = (RfqTwinFeedline *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinFeedline));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinFeedline(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTwinFluxLine *read_RfqTwinFluxLine_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinFluxLine *values = (RfqTwinFluxLine *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinFluxLine));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinFluxLine(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTwinBiasLine *read_RfqTwinBiasLine_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinBiasLine *values = (RfqTwinBiasLine *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinBiasLine));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinBiasLine(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTwinCrosstalk *read_RfqTwinCrosstalk_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTwinCrosstalk *values = (RfqTwinCrosstalk *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTwinCrosstalk));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTwinCrosstalk(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline SEXP make_RfqTwinRack_array(const RfqTwinRack *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinRack(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinClusterAddress_array(const RfqTwinClusterAddress *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinClusterAddress(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinTransmon_array(const RfqTwinTransmon *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinTransmon(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinResonator_array(const RfqTwinResonator *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinResonator(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinCoupler_array(const RfqTwinCoupler *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinCoupler(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_text_array(const char *const *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(STRSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_STRING_ELT(array, index, make_string(values[index]));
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

static inline SEXP make_RfqTwinDrive_array(const RfqTwinDrive *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinDrive(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinFeedline_array(const RfqTwinFeedline *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinFeedline(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinFluxLine_array(const RfqTwinFluxLine *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinFluxLine(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinBiasLine_array(const RfqTwinBiasLine *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinBiasLine(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_RfqTwinCrosstalk_array(const RfqTwinCrosstalk *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqTwinCrosstalk(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline const RfqTwinChipValues *read_RfqTwinChipValues_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    RfqTwinChipValues *copy = (RfqTwinChipValues *)R_alloc(1, sizeof(RfqTwinChipValues));
    *copy = read_RfqTwinChipValues(value, name);
    return copy;
}

static inline const RfqTwinOptions *read_RfqTwinOptions_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    RfqTwinOptions *copy = (RfqTwinOptions *)R_alloc(1, sizeof(RfqTwinOptions));
    *copy = read_RfqTwinOptions(value, name);
    return copy;
}

static inline const RfqTwinWiringValues *read_RfqTwinWiringValues_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    RfqTwinWiringValues *copy = (RfqTwinWiringValues *)R_alloc(1, sizeof(RfqTwinWiringValues));
    *copy = read_RfqTwinWiringValues(value, name);
    return copy;
}

static inline SEXP make_RfqTwinAddresses(const RfqTwinAddresses *native) {
    const char *names[] = {"cluster", "racks", "other_clusters", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->cluster));
    SET_VECTOR_ELT(list, 1, make_RfqTwinRack_array(native->racks, native->rack_count));
    SET_VECTOR_ELT(list, 2, make_RfqTwinClusterAddress_array(native->other_clusters, native->other_cluster_count));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinBiasLine read_RfqTwinBiasLine(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinBiasLine native;
    memset(&native, 0, sizeof(native));
    SEXP coupler_value = get_member(list, "coupler");
    SEXP component_value = get_member(list, "component");
    SEXP module_value = get_member(list, "module");
    SEXP dac_value = get_member(list, "dac");
    SEXP resistance_value = get_member(list, "resistance");
    if (!Rf_isNull(coupler_value)) {
        native.coupler = read_text_or_null(coupler_value, "coupler");
    }
    if (!Rf_isNull(component_value)) {
        native.component = read_text_or_null(component_value, "component");
    }
    if (!Rf_isNull(module_value)) {
        native.module = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    }
    if (!Rf_isNull(dac_value)) {
        native.dac = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    }
    native.resistance = read_double_array(get_only_or_null(resistance_value, "resistance"), "resistance");
    return native;
}

static inline SEXP make_RfqTwinBiasLine(const RfqTwinBiasLine *native) {
    const char *names[] = {"coupler", "component", "module", "dac", "resistance", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->coupler));
    SET_VECTOR_ELT(list, 1, make_text(native->component));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->module));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->dac));
    SET_VECTOR_ELT(list, 4, native->resistance == NULL ? R_NilValue : Rf_ScalarReal((*native->resistance)));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinChipValues read_RfqTwinChipValues(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinChipValues native;
    memset(&native, 0, sizeof(native));
    SEXP transmons_value = get_member(list, "transmons");
    SEXP resonators_value = get_member(list, "resonators");
    SEXP couplers_value = get_member(list, "couplers");
    SEXP static_zz_value = get_member(list, "static_zz");
    SEXP noise_seed_value = get_member(list, "noise_seed");
    SEXP flux_phase_bins_value = get_member(list, "flux_phase_bins");
    native.transmons = read_RfqTwinTransmon_array(transmons_value, "transmons");
    native.transmon_count = (size_t)Rf_xlength(transmons_value);
    native.resonators = read_RfqTwinResonator_array(resonators_value, "resonators");
    native.resonator_count = (size_t)Rf_xlength(resonators_value);
    native.couplers = read_RfqTwinCoupler_array(couplers_value, "couplers");
    native.coupler_count = (size_t)Rf_xlength(couplers_value);
    native.static_zz = read_bool_array(get_only_or_null(static_zz_value, "static_zz"), "static_zz");
    native.noise_seed = read_uint64_array(get_only_or_null(noise_seed_value, "noise_seed"), "noise_seed");
    native.flux_phase_bins = read_uint32_array(get_only_or_null(flux_phase_bins_value, "flux_phase_bins"), "flux_phase_bins");
    return native;
}

static inline SEXP make_RfqTwinChipValues(const RfqTwinChipValues *native) {
    const char *names[] = {"transmons", "resonators", "couplers", "static_zz", "noise_seed", "flux_phase_bins", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_RfqTwinTransmon_array(native->transmons, native->transmon_count));
    SET_VECTOR_ELT(list, 1, make_RfqTwinResonator_array(native->resonators, native->resonator_count));
    SET_VECTOR_ELT(list, 2, make_RfqTwinCoupler_array(native->couplers, native->coupler_count));
    SET_VECTOR_ELT(list, 3, native->static_zz == NULL ? R_NilValue : Rf_ScalarLogical((*native->static_zz)));
    SET_VECTOR_ELT(list, 4, native->noise_seed == NULL ? R_NilValue : Rf_ScalarReal(get_exact((double)(*native->noise_seed))));
    SET_VECTOR_ELT(list, 5, native->flux_phase_bins == NULL ? R_NilValue : Rf_ScalarReal((*native->flux_phase_bins)));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinCluster read_RfqTwinCluster(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinCluster native;
    memset(&native, 0, sizeof(native));
    SEXP name_value = get_member(list, "name");
    SEXP port_value = get_member(list, "port");
    SEXP modules_value = get_member(list, "modules");
    if (!Rf_isNull(name_value)) {
        native.name = read_text_or_null(name_value, "name");
    }
    if (!Rf_isNull(port_value)) {
        native.port = (uint16_t)read_whole(get_only(port_value, "port"), 0, "port", 0, UINT16_MAX);
    }
    native.modules = read_RfqTwinModule_array(modules_value, "modules");
    native.module_count = (size_t)Rf_xlength(modules_value);
    return native;
}

static inline SEXP make_RfqTwinClusterAddress(const RfqTwinClusterAddress *native) {
    const char *names[] = {"name", "address", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_text(native->address));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinConnector read_RfqTwinConnector(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinConnector native;
    memset(&native, 0, sizeof(native));
    SEXP component_value = get_member(list, "component");
    SEXP slot_value = get_member(list, "slot");
    SEXP index_value = get_member(list, "index");
    SEXP gain_value = get_member(list, "gain");
    if (!Rf_isNull(component_value)) {
        native.component = read_text_or_null(component_value, "component");
    }
    if (!Rf_isNull(slot_value)) {
        native.slot = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    }
    if (!Rf_isNull(index_value)) {
        native.index = (uint32_t)read_whole(get_only(index_value, "index"), 0, "index", 0, UINT32_MAX);
    }
    if (!Rf_isNull(gain_value)) {
        native.gain = read_number(get_only(gain_value, "gain"), 0, "gain");
    }
    return native;
}

static inline SEXP make_RfqTwinConnector(const RfqTwinConnector *native) {
    const char *names[] = {"component", "slot", "index", "gain", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->component));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->slot));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->index));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->gain));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinCoupler read_RfqTwinCoupler(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinCoupler native;
    memset(&native, 0, sizeof(native));
    SEXP name_value = get_member(list, "name");
    SEXP transmons_value = get_member(list, "transmons");
    SEXP max_frequency_value = get_member(list, "max_frequency");
    SEXP asymmetry_value = get_member(list, "asymmetry");
    SEXP anharmonicity_value = get_member(list, "anharmonicity");
    SEXP couplings_value = get_member(list, "couplings");
    SEXP direct_coupling_value = get_member(list, "direct_coupling");
    SEXP t1_value = get_member(list, "t1");
    SEXP t2_value = get_member(list, "t2");
    SEXP flux_offset_value = get_member(list, "flux_offset");
    SEXP flux_per_current_value = get_member(list, "flux_per_current");
    SEXP flux_per_amplitude_value = get_member(list, "flux_per_amplitude");
    if (!Rf_isNull(name_value)) {
        native.name = read_text_or_null(name_value, "name");
    }
    if (!Rf_isNull(transmons_value)) {
        check_count(transmons_value, 2, "transmons");
        for (R_xlen_t index = 0; index < Rf_xlength(transmons_value); index++) {
            native.transmons[index] = read_text(transmons_value, index, "transmons");
        }
    }
    if (!Rf_isNull(max_frequency_value)) {
        native.max_frequency = read_number(get_only(max_frequency_value, "max_frequency"), 0, "max_frequency");
    }
    if (!Rf_isNull(asymmetry_value)) {
        native.asymmetry = read_number(get_only(asymmetry_value, "asymmetry"), 0, "asymmetry");
    }
    if (!Rf_isNull(anharmonicity_value)) {
        native.anharmonicity = read_number(get_only(anharmonicity_value, "anharmonicity"), 0, "anharmonicity");
    }
    if (!Rf_isNull(couplings_value)) {
        check_count(couplings_value, 2, "couplings");
        for (R_xlen_t index = 0; index < Rf_xlength(couplings_value); index++) {
            native.couplings[index] = read_number(couplings_value, index, "couplings");
        }
    }
    if (!Rf_isNull(direct_coupling_value)) {
        native.direct_coupling = read_number(get_only(direct_coupling_value, "direct_coupling"), 0, "direct_coupling");
    }
    native.t1 = read_double_array(get_only_or_null(t1_value, "t1"), "t1");
    native.t2 = read_double_array(get_only_or_null(t2_value, "t2"), "t2");
    if (!Rf_isNull(flux_offset_value)) {
        native.flux_offset = read_number(get_only(flux_offset_value, "flux_offset"), 0, "flux_offset");
    }
    if (!Rf_isNull(flux_per_current_value)) {
        native.flux_per_current = read_number(get_only(flux_per_current_value, "flux_per_current"), 0, "flux_per_current");
    }
    if (!Rf_isNull(flux_per_amplitude_value)) {
        native.flux_per_amplitude = read_number(get_only(flux_per_amplitude_value, "flux_per_amplitude"), 0, "flux_per_amplitude");
    }
    return native;
}

static inline SEXP make_RfqTwinCoupler(const RfqTwinCoupler *native) {
    const char *names[] = {"name", "transmons", "max_frequency", "asymmetry", "anharmonicity", "couplings", "direct_coupling", "t1", "t2", "flux_offset", "flux_per_current", "flux_per_amplitude", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_text_array(native->transmons, 2));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->max_frequency));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->asymmetry));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(native->anharmonicity));
    SET_VECTOR_ELT(list, 5, make_double_array(native->couplings, 2));
    SET_VECTOR_ELT(list, 6, Rf_ScalarReal(native->direct_coupling));
    SET_VECTOR_ELT(list, 7, native->t1 == NULL ? R_NilValue : Rf_ScalarReal((*native->t1)));
    SET_VECTOR_ELT(list, 8, native->t2 == NULL ? R_NilValue : Rf_ScalarReal((*native->t2)));
    SET_VECTOR_ELT(list, 9, Rf_ScalarReal(native->flux_offset));
    SET_VECTOR_ELT(list, 10, Rf_ScalarReal(native->flux_per_current));
    SET_VECTOR_ELT(list, 11, Rf_ScalarReal(native->flux_per_amplitude));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinCrosstalk read_RfqTwinCrosstalk(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinCrosstalk native;
    memset(&native, 0, sizeof(native));
    SEXP line_value = get_member(list, "line");
    SEXP transmon_value = get_member(list, "transmon");
    SEXP gain_value = get_member(list, "gain");
    SEXP phase_value = get_member(list, "phase");
    if (!Rf_isNull(line_value)) {
        native.line = read_text_or_null(line_value, "line");
    }
    if (!Rf_isNull(transmon_value)) {
        native.transmon = read_text_or_null(transmon_value, "transmon");
    }
    if (!Rf_isNull(gain_value)) {
        native.gain = read_number(get_only(gain_value, "gain"), 0, "gain");
    }
    if (!Rf_isNull(phase_value)) {
        native.phase = read_number(get_only(phase_value, "phase"), 0, "phase");
    }
    return native;
}

static inline SEXP make_RfqTwinCrosstalk(const RfqTwinCrosstalk *native) {
    const char *names[] = {"line", "transmon", "gain", "phase", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->line));
    SET_VECTOR_ELT(list, 1, make_text(native->transmon));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->gain));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->phase));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinDrive read_RfqTwinDrive(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinDrive native;
    memset(&native, 0, sizeof(native));
    SEXP transmon_value = get_member(list, "transmon");
    SEXP connector_value = get_member(list, "connector");
    if (!Rf_isNull(transmon_value)) {
        native.transmon = read_text_or_null(transmon_value, "transmon");
    }
    if (!Rf_isNull(connector_value)) {
        native.connector = read_RfqTwinConnector(connector_value, "connector");
    }
    return native;
}

static inline SEXP make_RfqTwinDrive(const RfqTwinDrive *native) {
    const char *names[] = {"transmon", "connector", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->transmon));
    SET_VECTOR_ELT(list, 1, make_RfqTwinConnector(&native->connector));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinFeedline read_RfqTwinFeedline(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinFeedline native;
    memset(&native, 0, sizeof(native));
    SEXP transmons_value = get_member(list, "transmons");
    SEXP source_value = get_member(list, "source");
    SEXP sink_value = get_member(list, "sink");
    SEXP noise_value = get_member(list, "noise");
    SEXP delay_value = get_member(list, "delay");
    native.transmons = read_text_array(transmons_value, "transmons");
    native.transmon_count = (size_t)Rf_xlength(transmons_value);
    if (!Rf_isNull(source_value)) {
        native.source = read_RfqTwinConnector(source_value, "source");
    }
    if (!Rf_isNull(sink_value)) {
        native.sink = read_RfqTwinConnector(sink_value, "sink");
    }
    if (!Rf_isNull(noise_value)) {
        native.noise = read_number(get_only(noise_value, "noise"), 0, "noise");
    }
    if (!Rf_isNull(delay_value)) {
        native.delay = (int64_t)read_whole(get_only(delay_value, "delay"), 0, "delay", -MAX_WHOLE, MAX_WHOLE);
    }
    return native;
}

static inline SEXP make_RfqTwinFeedline(const RfqTwinFeedline *native) {
    const char *names[] = {"transmons", "source", "sink", "noise", "delay", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text_array(native->transmons, native->transmon_count));
    SET_VECTOR_ELT(list, 1, make_RfqTwinConnector(&native->source));
    SET_VECTOR_ELT(list, 2, make_RfqTwinConnector(&native->sink));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->noise));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(get_exact((double)native->delay)));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinFluxLine read_RfqTwinFluxLine(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinFluxLine native;
    memset(&native, 0, sizeof(native));
    SEXP coupler_value = get_member(list, "coupler");
    SEXP port_value = get_member(list, "port");
    SEXP mixer_frequency_value = get_member(list, "mixer_frequency");
    if (!Rf_isNull(coupler_value)) {
        native.coupler = read_text_or_null(coupler_value, "coupler");
    }
    if (!Rf_isNull(port_value)) {
        native.port = read_RfqTwinConnector(port_value, "port");
    }
    native.mixer_frequency = read_double_array(get_only_or_null(mixer_frequency_value, "mixer_frequency"), "mixer_frequency");
    return native;
}

static inline SEXP make_RfqTwinFluxLine(const RfqTwinFluxLine *native) {
    const char *names[] = {"coupler", "port", "mixer_frequency", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->coupler));
    SET_VECTOR_ELT(list, 1, make_RfqTwinConnector(&native->port));
    SET_VECTOR_ELT(list, 2, native->mixer_frequency == NULL ? R_NilValue : Rf_ScalarReal((*native->mixer_frequency)));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinModule read_RfqTwinModule(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinModule native;
    memset(&native, 0, sizeof(native));
    SEXP slot_value = get_member(list, "slot");
    SEXP module_type_value = get_member(list, "module_type");
    if (!Rf_isNull(slot_value)) {
        native.slot = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    }
    if (!Rf_isNull(module_type_value)) {
        native.module_type = read_RfqTwinModuleType(get_only(module_type_value, "module_type"), 0, "module_type");
    }
    return native;
}

static inline RfqTwinOptions read_RfqTwinOptions(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinOptions native;
    memset(&native, 0, sizeof(native));
    SEXP cluster_value = get_member(list, "cluster");
    SEXP port_value = get_member(list, "port");
    SEXP seed_value = get_member(list, "seed");
    SEXP modules_value = get_member(list, "modules");
    SEXP idn_value = get_member(list, "idn");
    SEXP other_clusters_value = get_member(list, "other_clusters");
    if (!Rf_isNull(cluster_value)) {
        native.cluster = read_text_or_null(cluster_value, "cluster");
    }
    if (!Rf_isNull(port_value)) {
        native.port = (uint16_t)read_whole(get_only(port_value, "port"), 0, "port", 0, UINT16_MAX);
    }
    native.seed = read_uint64_array(get_only_or_null(seed_value, "seed"), "seed");
    native.modules = read_RfqTwinModule_array(modules_value, "modules");
    native.module_count = (size_t)Rf_xlength(modules_value);
    if (!Rf_isNull(idn_value)) {
        native.idn = read_text_or_null(idn_value, "idn");
    }
    native.other_clusters = read_RfqTwinCluster_array(other_clusters_value, "other_clusters");
    native.other_cluster_count = (size_t)Rf_xlength(other_clusters_value);
    return native;
}

static inline SEXP make_RfqTwinRack(const RfqTwinRack *native) {
    const char *names[] = {"name", "address", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_text(native->address));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinResonator read_RfqTwinResonator(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinResonator native;
    memset(&native, 0, sizeof(native));
    SEXP name_value = get_member(list, "name");
    SEXP frequency_value = get_member(list, "frequency");
    SEXP dispersive_shift_value = get_member(list, "dispersive_shift");
    SEXP bare_frequency_value = get_member(list, "bare_frequency");
    SEXP critical_amplitude_value = get_member(list, "critical_amplitude");
    SEXP internal_quality_value = get_member(list, "internal_quality");
    SEXP coupling_quality_value = get_member(list, "coupling_quality");
    if (!Rf_isNull(name_value)) {
        native.name = read_text_or_null(name_value, "name");
    }
    if (!Rf_isNull(frequency_value)) {
        native.frequency = read_number(get_only(frequency_value, "frequency"), 0, "frequency");
    }
    if (!Rf_isNull(dispersive_shift_value)) {
        native.dispersive_shift = read_number(get_only(dispersive_shift_value, "dispersive_shift"), 0, "dispersive_shift");
    }
    if (!Rf_isNull(bare_frequency_value)) {
        native.bare_frequency = read_number(get_only(bare_frequency_value, "bare_frequency"), 0, "bare_frequency");
    }
    if (!Rf_isNull(critical_amplitude_value)) {
        native.critical_amplitude = read_number(get_only(critical_amplitude_value, "critical_amplitude"), 0, "critical_amplitude");
    }
    if (!Rf_isNull(internal_quality_value)) {
        native.internal_quality = read_number(get_only(internal_quality_value, "internal_quality"), 0, "internal_quality");
    }
    if (!Rf_isNull(coupling_quality_value)) {
        native.coupling_quality = read_number(get_only(coupling_quality_value, "coupling_quality"), 0, "coupling_quality");
    }
    return native;
}

static inline SEXP make_RfqTwinResonator(const RfqTwinResonator *native) {
    const char *names[] = {"name", "frequency", "dispersive_shift", "bare_frequency", "critical_amplitude", "internal_quality", "coupling_quality", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->frequency));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->dispersive_shift));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->bare_frequency));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(native->critical_amplitude));
    SET_VECTOR_ELT(list, 5, Rf_ScalarReal(native->internal_quality));
    SET_VECTOR_ELT(list, 6, Rf_ScalarReal(native->coupling_quality));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinTransmon read_RfqTwinTransmon(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinTransmon native;
    memset(&native, 0, sizeof(native));
    SEXP name_value = get_member(list, "name");
    SEXP frequency_value = get_member(list, "frequency");
    SEXP anharmonicity_value = get_member(list, "anharmonicity");
    SEXP rabi_frequency_value = get_member(list, "rabi_frequency");
    SEXP t1_value = get_member(list, "t1");
    SEXP t2_value = get_member(list, "t2");
    SEXP phase_direction_value = get_member(list, "phase_direction");
    SEXP residual_population_value = get_member(list, "residual_population");
    SEXP frequency_drift_value = get_member(list, "frequency_drift");
    if (!Rf_isNull(name_value)) {
        native.name = read_text_or_null(name_value, "name");
    }
    if (!Rf_isNull(frequency_value)) {
        native.frequency = read_number(get_only(frequency_value, "frequency"), 0, "frequency");
    }
    if (!Rf_isNull(anharmonicity_value)) {
        native.anharmonicity = read_number(get_only(anharmonicity_value, "anharmonicity"), 0, "anharmonicity");
    }
    if (!Rf_isNull(rabi_frequency_value)) {
        native.rabi_frequency = read_number(get_only(rabi_frequency_value, "rabi_frequency"), 0, "rabi_frequency");
    }
    if (!Rf_isNull(t1_value)) {
        native.t1 = read_number(get_only(t1_value, "t1"), 0, "t1");
    }
    if (!Rf_isNull(t2_value)) {
        native.t2 = read_number(get_only(t2_value, "t2"), 0, "t2");
    }
    if (!Rf_isNull(phase_direction_value)) {
        native.phase_direction = read_RfqTwinPhaseDirection(get_only(phase_direction_value, "phase_direction"), 0, "phase_direction");
    }
    if (!Rf_isNull(residual_population_value)) {
        native.residual_population = read_number(get_only(residual_population_value, "residual_population"), 0, "residual_population");
    }
    if (!Rf_isNull(frequency_drift_value)) {
        native.frequency_drift = read_number(get_only(frequency_drift_value, "frequency_drift"), 0, "frequency_drift");
    }
    return native;
}

static inline SEXP make_RfqTwinTransmon(const RfqTwinTransmon *native) {
    const char *names[] = {"name", "frequency", "anharmonicity", "rabi_frequency", "t1", "t2", "phase_direction", "residual_population", "frequency_drift", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->frequency));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->anharmonicity));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->rabi_frequency));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(native->t1));
    SET_VECTOR_ELT(list, 5, Rf_ScalarReal(native->t2));
    SET_VECTOR_ELT(list, 6, make_text(get_RfqTwinPhaseDirection_name(native->phase_direction)));
    SET_VECTOR_ELT(list, 7, Rf_ScalarReal(native->residual_population));
    SET_VECTOR_ELT(list, 8, Rf_ScalarReal(native->frequency_drift));
    UNPROTECT(1);
    return list;
}

static inline RfqTwinWiringValues read_RfqTwinWiringValues(SEXP list, const char *name) {
    read_list(list, name);
    RfqTwinWiringValues native;
    memset(&native, 0, sizeof(native));
    SEXP drives_value = get_member(list, "drives");
    SEXP feedlines_value = get_member(list, "feedlines");
    SEXP fluxes_value = get_member(list, "fluxes");
    SEXP biases_value = get_member(list, "biases");
    SEXP crosstalk_value = get_member(list, "crosstalk");
    SEXP synq_value = get_member(list, "synq");
    native.drives = read_RfqTwinDrive_array(drives_value, "drives");
    native.drive_count = (size_t)Rf_xlength(drives_value);
    native.feedlines = read_RfqTwinFeedline_array(feedlines_value, "feedlines");
    native.feedline_count = (size_t)Rf_xlength(feedlines_value);
    native.fluxes = read_RfqTwinFluxLine_array(fluxes_value, "fluxes");
    native.flux_count = (size_t)Rf_xlength(fluxes_value);
    native.biases = read_RfqTwinBiasLine_array(biases_value, "biases");
    native.bias_count = (size_t)Rf_xlength(biases_value);
    native.crosstalk = read_RfqTwinCrosstalk_array(crosstalk_value, "crosstalk");
    native.crosstalk_count = (size_t)Rf_xlength(crosstalk_value);
    native.synq = read_text_array(synq_value, "synq");
    native.synq_count = (size_t)Rf_xlength(synq_value);
    return native;
}

static inline SEXP make_RfqTwinWiringValues(const RfqTwinWiringValues *native) {
    const char *names[] = {"drives", "feedlines", "fluxes", "biases", "crosstalk", "synq", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_RfqTwinDrive_array(native->drives, native->drive_count));
    SET_VECTOR_ELT(list, 1, make_RfqTwinFeedline_array(native->feedlines, native->feedline_count));
    SET_VECTOR_ELT(list, 2, make_RfqTwinFluxLine_array(native->fluxes, native->flux_count));
    SET_VECTOR_ELT(list, 3, make_RfqTwinBiasLine_array(native->biases, native->bias_count));
    SET_VECTOR_ELT(list, 4, make_RfqTwinCrosstalk_array(native->crosstalk, native->crosstalk_count));
    SET_VECTOR_ELT(list, 5, make_text_array(native->synq, native->synq_count));
    UNPROTECT(1);
    return list;
}

static SEXP make_failure(RfqTwinStatus status) {
    char *message = copy_text(rfq_twin_last_error_message());
    char *detail = NULL;
    double line = 0;
    double column = 0;
    const char *names[] = {"status", "message", "line", "column", "detail", ""};
    SEXP failure = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(failure, 0, make_text(get_RfqTwinStatus_name(status)));
    SET_VECTOR_ELT(failure, 1, make_text(message));
    SET_VECTOR_ELT(failure, 2, Rf_ScalarReal(line));
    SET_VECTOR_ELT(failure, 3, Rf_ScalarReal(column));
    SET_VECTOR_ELT(failure, 4, make_text(detail));
    free(message);
    free(detail);
    Rf_setAttrib(failure, R_ClassSymbol, PROTECT(Rf_mkString("rfqontrol_twin_failure")));
    UNPROTECT(2);
    return failure;
}

static void free_text(SEXP owner) {
    char *content = (char *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_twin_free_string(content);
}

static void free_RfqTwin(SEXP owner) {
    RfqTwin *content = (RfqTwin *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_twin_stop(content);
}

static SEXP C_rfq_twin_stop(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTwin")) {
        Rf_error("it must be a handle of the type RfqTwin");
    }
    free_RfqTwin(handle);
    return R_NilValue;
}

static void free_RfqTwinChip(SEXP owner) {
    RfqTwinChip *content = (RfqTwinChip *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_twin_chip_free(content);
}

static SEXP C_rfq_twin_chip_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTwinChip")) {
        Rf_error("it must be a handle of the type RfqTwinChip");
    }
    free_RfqTwinChip(handle);
    return R_NilValue;
}

static void free_RfqTwinWiring(SEXP owner) {
    RfqTwinWiring *content = (RfqTwinWiring *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_twin_wiring_free(content);
}

static SEXP C_rfq_twin_wiring_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTwinWiring")) {
        Rf_error("it must be a handle of the type RfqTwinWiring");
    }
    free_RfqTwinWiring(handle);
    return R_NilValue;
}

static SEXP C_rfq_twin_chip_get_values(SEXP chip_value) {
    RfqTwinChip *chip_native = read_handle(chip_value, "chip", "RfqTwinChip");
    RfqTwinChipValues values_native;
    memset(&values_native, 0, sizeof(values_native));
    RfqTwinStatus status = rfq_twin_chip_get_values(chip_native, &values_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTwinChipValues(&values_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_twin_chip_new(SEXP values_value) {
    const RfqTwinChipValues *values_native = read_RfqTwinChipValues_or_null(values_value, "values");
    RfqTwinChip *chip_native = NULL;
    SEXP chip_owner = PROTECT(make_owner("RfqTwinChip", free_RfqTwinChip));
    RfqTwinStatus status = rfq_twin_chip_new(values_native, &chip_native);
    R_SetExternalPtrAddr(chip_owner, chip_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(chip_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_twin_chip_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTwinChip *chip_native = NULL;
    SEXP chip_owner = PROTECT(make_owner("RfqTwinChip", free_RfqTwinChip));
    RfqTwinStatus status = rfq_twin_chip_read(text_native, format_native, &chip_native);
    R_SetExternalPtrAddr(chip_owner, chip_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(chip_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_twin_chip_to_json(SEXP chip_value) {
    RfqTwinChip *chip_native = read_handle(chip_value, "chip", "RfqTwinChip");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqTwinStatus status = rfq_twin_chip_to_json(chip_native, &json_native);
    R_SetExternalPtrAddr(json_owner, json_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(json_native));
    free_text(json_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_twin_get_addresses(SEXP twin_value) {
    RfqTwin *twin_native = read_handle(twin_value, "twin", "RfqTwin");
    RfqTwinAddresses addresses_native;
    memset(&addresses_native, 0, sizeof(addresses_native));
    RfqTwinStatus status = rfq_twin_get_addresses(twin_native, &addresses_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTwinAddresses(&addresses_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_twin_get_version(void) {
    char *version_native = NULL;
    SEXP version_owner = PROTECT(make_owner("text", free_text));
    RfqTwinStatus status = rfq_twin_get_version(&version_native);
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

static SEXP C_rfq_twin_start(SEXP chip_value, SEXP wiring_value, SEXP options_value) {
    RfqTwinChip *chip_native = read_handle(chip_value, "chip", "RfqTwinChip");
    RfqTwinWiring *wiring_native = read_handle(wiring_value, "wiring", "RfqTwinWiring");
    const RfqTwinOptions *options_native = read_RfqTwinOptions_or_null(options_value, "options");
    RfqTwin *twin_native = NULL;
    SEXP twin_owner = PROTECT(make_owner("RfqTwin", free_RfqTwin));
    RfqTwinStatus status = rfq_twin_start(chip_native, wiring_native, options_native, &twin_native);
    R_SetExternalPtrAddr(twin_owner, twin_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(twin_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_twin_wiring_get_values(SEXP wiring_value) {
    RfqTwinWiring *wiring_native = read_handle(wiring_value, "wiring", "RfqTwinWiring");
    RfqTwinWiringValues values_native;
    memset(&values_native, 0, sizeof(values_native));
    RfqTwinStatus status = rfq_twin_wiring_get_values(wiring_native, &values_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTwinWiringValues(&values_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_twin_wiring_new(SEXP values_value) {
    const RfqTwinWiringValues *values_native = read_RfqTwinWiringValues_or_null(values_value, "values");
    RfqTwinWiring *wiring_native = NULL;
    SEXP wiring_owner = PROTECT(make_owner("RfqTwinWiring", free_RfqTwinWiring));
    RfqTwinStatus status = rfq_twin_wiring_new(values_native, &wiring_native);
    R_SetExternalPtrAddr(wiring_owner, wiring_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(wiring_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_twin_wiring_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTwinWiring *wiring_native = NULL;
    SEXP wiring_owner = PROTECT(make_owner("RfqTwinWiring", free_RfqTwinWiring));
    RfqTwinStatus status = rfq_twin_wiring_read(text_native, format_native, &wiring_native);
    R_SetExternalPtrAddr(wiring_owner, wiring_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(wiring_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_twin_wiring_to_json(SEXP wiring_value) {
    RfqTwinWiring *wiring_native = read_handle(wiring_value, "wiring", "RfqTwinWiring");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqTwinStatus status = rfq_twin_wiring_to_json(wiring_native, &json_native);
    R_SetExternalPtrAddr(json_owner, json_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(json_native));
    free_text(json_owner);
    UNPROTECT(2);
    return result;
}

const R_CallMethodDef rfqontrol_twin_functions[] = {
    {"C_rfq_twin_stop", (DL_FUNC)&C_rfq_twin_stop, 1},
    {"C_rfq_twin_chip_free", (DL_FUNC)&C_rfq_twin_chip_free, 1},
    {"C_rfq_twin_wiring_free", (DL_FUNC)&C_rfq_twin_wiring_free, 1},
    {"C_rfq_twin_chip_get_values", (DL_FUNC)&C_rfq_twin_chip_get_values, 1},
    {"C_rfq_twin_chip_new", (DL_FUNC)&C_rfq_twin_chip_new, 1},
    {"C_rfq_twin_chip_read", (DL_FUNC)&C_rfq_twin_chip_read, 2},
    {"C_rfq_twin_chip_to_json", (DL_FUNC)&C_rfq_twin_chip_to_json, 1},
    {"C_rfq_twin_get_addresses", (DL_FUNC)&C_rfq_twin_get_addresses, 1},
    {"C_rfq_twin_get_version", (DL_FUNC)&C_rfq_twin_get_version, 0},
    {"C_rfq_twin_start", (DL_FUNC)&C_rfq_twin_start, 3},
    {"C_rfq_twin_wiring_get_values", (DL_FUNC)&C_rfq_twin_wiring_get_values, 1},
    {"C_rfq_twin_wiring_new", (DL_FUNC)&C_rfq_twin_wiring_new, 1},
    {"C_rfq_twin_wiring_read", (DL_FUNC)&C_rfq_twin_wiring_read, 2},
    {"C_rfq_twin_wiring_to_json", (DL_FUNC)&C_rfq_twin_wiring_to_json, 1},
    {NULL, NULL, 0},
};
