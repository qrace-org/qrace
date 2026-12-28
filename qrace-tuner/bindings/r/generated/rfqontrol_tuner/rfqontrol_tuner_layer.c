// This code is part of rfqontrol-tuner.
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
// Generated from the abi.json of rfqontrol_tuner by rfqontrol-bindgen. Do not edit.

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

#include "rfqontrol_tuner.h"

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

static inline RfqTunerEventKind read_RfqTunerEventKind(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"started", "finished"};
    static const RfqTunerEventKind variants[] = {RFQ_TUNER_STARTED, RFQ_TUNER_FINISHED};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_RfqTunerEventKind_name(RfqTunerEventKind variant) {
    switch (variant) {
    case RFQ_TUNER_STARTED: return "started";
    case RFQ_TUNER_FINISHED: return "finished";
    }
    Rf_error("the library gave %d, which is no RfqTunerEventKind: it is of another version", (int)variant);
}

static inline const char *get_RfqTunerStatus_name(RfqTunerStatus variant) {
    switch (variant) {
    case RFQ_TUNER_OK: return "ok";
    case RFQ_TUNER_CONNECTION_ERROR: return "connection_error";
    case RFQ_TUNER_TIMEOUT: return "timeout";
    case RFQ_TUNER_PROTOCOL_ERROR: return "protocol_error";
    case RFQ_TUNER_INSTRUMENT_ERROR: return "instrument_error";
    case RFQ_TUNER_UNSUPPORTED: return "unsupported";
    case RFQ_TUNER_INVALID_INPUT: return "invalid_input";
    case RFQ_TUNER_INTERNAL_ERROR: return "internal_error";
    case RFQ_TUNER_STOPPED: return "stopped";
    case RFQ_TUNER_IO_ERROR: return "io_error";
    case RFQ_TUNER_ANALYSIS_FAILED: return "analysis_failed";
    }
    Rf_error("the library gave %d, which is no RfqTunerStatus: it is of another version", (int)variant);
}

static inline const char *const *read_text_array(SEXP array, const char *name);
static inline SEXP make_double_array(const double *values, size_t count);
static inline SEXP make_text_array(const char *const *values, size_t count);
static inline SEXP make_RfqTunerAxis(const RfqTunerAxis *native);
static inline SEXP make_RfqTunerEvent(const RfqTunerEvent *native);
static inline SEXP make_RfqTunerFit(const RfqTunerFit *native);
static inline SEXP make_RfqTunerOutcome(const RfqTunerOutcome *native);
static inline SEXP make_RfqTunerVariable(const RfqTunerVariable *native);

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

static inline SEXP make_RfqTunerAxis(const RfqTunerAxis *native) {
    const char *names[] = {"name", "values", "attributes", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_double_array(native->values, native->length));
    SET_VECTOR_ELT(list, 2, make_text(native->attributes));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqTunerEvent(const RfqTunerEvent *native) {
    const char *names[] = {"kind", "node", "elements", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(get_RfqTunerEventKind_name(native->kind)));
    SET_VECTOR_ELT(list, 1, make_text(native->node));
    SET_VECTOR_ELT(list, 2, make_text_array(native->elements, native->element_count));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqTunerFit(const RfqTunerFit *native) {
    const char *names[] = {"name", "value", "error", "has_error", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->value));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->error));
    SET_VECTOR_ELT(list, 3, Rf_ScalarLogical(native->has_error));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqTunerOutcome(const RfqTunerOutcome *native) {
    const char *names[] = {"element", "status", "message", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->element));
    SET_VECTOR_ELT(list, 1, make_text(get_RfqTunerStatus_name(native->status)));
    SET_VECTOR_ELT(list, 2, make_text(native->message));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqTunerVariable(const RfqTunerVariable *native) {
    const char *names[] = {"name", "axes", "real", "imaginary", "attributes", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_text_array(native->axes, native->axis_count));
    SET_VECTOR_ELT(list, 2, make_double_array(native->real, native->length));
    SET_VECTOR_ELT(list, 3, make_double_array(native->imaginary, native->length));
    SET_VECTOR_ELT(list, 4, make_text(native->attributes));
    UNPROTECT(1);
    return list;
}

static SEXP make_failure(RfqTunerStatus status) {
    char *message = copy_text(rfq_tuner_last_error_message());
    char *detail = NULL;
    double line = 0;
    double column = 0;
    const char *names[] = {"status", "message", "line", "column", "detail", ""};
    SEXP failure = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(failure, 0, make_text(get_RfqTunerStatus_name(status)));
    SET_VECTOR_ELT(failure, 1, make_text(message));
    SET_VECTOR_ELT(failure, 2, Rf_ScalarReal(line));
    SET_VECTOR_ELT(failure, 3, Rf_ScalarReal(column));
    SET_VECTOR_ELT(failure, 4, make_text(detail));
    free(message);
    free(detail);
    Rf_setAttrib(failure, R_ClassSymbol, PROTECT(Rf_mkString("rfqontrol_tuner_failure")));
    UNPROTECT(2);
    return failure;
}

static void free_text(SEXP owner) {
    char *content = (char *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_free_string(content);
}

static void free_RfqTunerDataset(SEXP owner) {
    RfqTunerDataset *content = (RfqTunerDataset *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_dataset_free(content);
}

static SEXP C_rfq_tuner_dataset_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerDataset")) {
        Rf_error("it must be a handle of the type RfqTunerDataset");
    }
    free_RfqTunerDataset(handle);
    return R_NilValue;
}

static void free_RfqTunerDeviceConfig(SEXP owner) {
    RfqTunerDeviceConfig *content = (RfqTunerDeviceConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_device_config_free(content);
}

static SEXP C_rfq_tuner_device_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerDeviceConfig")) {
        Rf_error("it must be a handle of the type RfqTunerDeviceConfig");
    }
    free_RfqTunerDeviceConfig(handle);
    return R_NilValue;
}

static void free_RfqTunerDeviceState(SEXP owner) {
    RfqTunerDeviceState *content = (RfqTunerDeviceState *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_device_state_free(content);
}

static SEXP C_rfq_tuner_device_state_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerDeviceState")) {
        Rf_error("it must be a handle of the type RfqTunerDeviceState");
    }
    free_RfqTunerDeviceState(handle);
    return R_NilValue;
}

static void free_RfqTunerFits(SEXP owner) {
    RfqTunerFits *content = (RfqTunerFits *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_fits_free(content);
}

static SEXP C_rfq_tuner_fits_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerFits")) {
        Rf_error("it must be a handle of the type RfqTunerFits");
    }
    free_RfqTunerFits(handle);
    return R_NilValue;
}

static void free_RfqTunerHardwareConfig(SEXP owner) {
    RfqTunerHardwareConfig *content = (RfqTunerHardwareConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_hardware_config_free(content);
}

static SEXP C_rfq_tuner_hardware_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerHardwareConfig")) {
        Rf_error("it must be a handle of the type RfqTunerHardwareConfig");
    }
    free_RfqTunerHardwareConfig(handle);
    return R_NilValue;
}

static void free_RfqTunerNodeConfig(SEXP owner) {
    RfqTunerNodeConfig *content = (RfqTunerNodeConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_node_config_free(content);
}

static SEXP C_rfq_tuner_node_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerNodeConfig")) {
        Rf_error("it must be a handle of the type RfqTunerNodeConfig");
    }
    free_RfqTunerNodeConfig(handle);
    return R_NilValue;
}

static void free_RfqTunerRun(SEXP owner) {
    RfqTunerRun *content = (RfqTunerRun *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_run_free(content);
}

static SEXP C_rfq_tuner_run_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerRun")) {
        Rf_error("it must be a handle of the type RfqTunerRun");
    }
    free_RfqTunerRun(handle);
    return R_NilValue;
}

static void free_RfqTunerSession(SEXP owner) {
    RfqTunerSession *content = (RfqTunerSession *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_close(content);
}

static SEXP C_rfq_tuner_close(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerSession")) {
        Rf_error("it must be a handle of the type RfqTunerSession");
    }
    free_RfqTunerSession(handle);
    return R_NilValue;
}

static void free_RfqTunerSessionConfig(SEXP owner) {
    RfqTunerSessionConfig *content = (RfqTunerSessionConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_session_config_free(content);
}

static SEXP C_rfq_tuner_session_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerSessionConfig")) {
        Rf_error("it must be a handle of the type RfqTunerSessionConfig");
    }
    free_RfqTunerSessionConfig(handle);
    return R_NilValue;
}

static void free_RfqTunerSpiConfig(SEXP owner) {
    RfqTunerSpiConfig *content = (RfqTunerSpiConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_spi_config_free(content);
}

static SEXP C_rfq_tuner_spi_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerSpiConfig")) {
        Rf_error("it must be a handle of the type RfqTunerSpiConfig");
    }
    free_RfqTunerSpiConfig(handle);
    return R_NilValue;
}

static void free_RfqTunerTune(SEXP owner) {
    RfqTunerTune *content = (RfqTunerTune *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_tuner_tune_free(content);
}

static SEXP C_rfq_tuner_tune_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTunerTune")) {
        Rf_error("it must be a handle of the type RfqTunerTune");
    }
    free_RfqTunerTune(handle);
    return R_NilValue;
}

static SEXP C_rfq_tuner_analyse(SEXP node_value, SEXP dataset_value, SEXP element_value) {
    const char *node_native = read_text_or_null(node_value, "node");
    RfqTunerDataset *dataset_native = read_handle(dataset_value, "dataset", "RfqTunerDataset");
    const char *element_native = read_text_or_null(element_value, "element");
    RfqTunerFits *fits_native = NULL;
    SEXP fits_owner = PROTECT(make_owner("RfqTunerFits", free_RfqTunerFits));
    RfqTunerStatus status = rfq_tuner_analyse(node_native, dataset_native, element_native, &fits_native);
    R_SetExternalPtrAddr(fits_owner, fits_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(fits_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_dataset_get_attributes(SEXP dataset_value) {
    RfqTunerDataset *dataset_native = read_handle(dataset_value, "dataset", "RfqTunerDataset");
    const char *attributes_native = NULL;
    RfqTunerStatus status = rfq_tuner_dataset_get_attributes(dataset_native, &attributes_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(attributes_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_dataset_get_axis(SEXP dataset_value, SEXP index_value) {
    RfqTunerDataset *dataset_native = read_handle(dataset_value, "dataset", "RfqTunerDataset");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqTunerAxis axis_native;
    memset(&axis_native, 0, sizeof(axis_native));
    RfqTunerStatus status = rfq_tuner_dataset_get_axis(dataset_native, index_native, &axis_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTunerAxis(&axis_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_dataset_get_axis_count(SEXP dataset_value) {
    RfqTunerDataset *dataset_native = read_handle(dataset_value, "dataset", "RfqTunerDataset");
    size_t count_native = 0;
    RfqTunerStatus status = rfq_tuner_dataset_get_axis_count(dataset_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_dataset_get_variable(SEXP dataset_value, SEXP index_value) {
    RfqTunerDataset *dataset_native = read_handle(dataset_value, "dataset", "RfqTunerDataset");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqTunerVariable variable_native;
    memset(&variable_native, 0, sizeof(variable_native));
    RfqTunerStatus status = rfq_tuner_dataset_get_variable(dataset_native, index_native, &variable_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTunerVariable(&variable_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_dataset_get_variable_count(SEXP dataset_value) {
    RfqTunerDataset *dataset_native = read_handle(dataset_value, "dataset", "RfqTunerDataset");
    size_t count_native = 0;
    RfqTunerStatus status = rfq_tuner_dataset_get_variable_count(dataset_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_dataset_read(SEXP path_value) {
    const char *path_native = read_text_or_null(path_value, "path");
    RfqTunerDataset *dataset_native = NULL;
    SEXP dataset_owner = PROTECT(make_owner("RfqTunerDataset", free_RfqTunerDataset));
    RfqTunerStatus status = rfq_tuner_dataset_read(path_native, &dataset_native);
    R_SetExternalPtrAddr(dataset_owner, dataset_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(dataset_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_device_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTunerDeviceConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("RfqTunerDeviceConfig", free_RfqTunerDeviceConfig));
    RfqTunerStatus status = rfq_tuner_device_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_device_config_to_json(SEXP config_value) {
    RfqTunerDeviceConfig *config_native = read_handle(config_value, "config", "RfqTunerDeviceConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqTunerStatus status = rfq_tuner_device_config_to_json(config_native, &json_native);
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

static SEXP C_rfq_tuner_device_state_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTunerDeviceState *state_native = NULL;
    SEXP state_owner = PROTECT(make_owner("RfqTunerDeviceState", free_RfqTunerDeviceState));
    RfqTunerStatus status = rfq_tuner_device_state_read(text_native, format_native, &state_native);
    R_SetExternalPtrAddr(state_owner, state_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(state_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_device_state_to_json(SEXP state_value) {
    RfqTunerDeviceState *state_native = read_handle(state_value, "state", "RfqTunerDeviceState");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqTunerStatus status = rfq_tuner_device_state_to_json(state_native, &json_native);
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

static SEXP C_rfq_tuner_fits_get(SEXP fits_value, SEXP index_value) {
    RfqTunerFits *fits_native = read_handle(fits_value, "fits", "RfqTunerFits");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqTunerFit fit_native;
    memset(&fit_native, 0, sizeof(fit_native));
    RfqTunerStatus status = rfq_tuner_fits_get(fits_native, index_native, &fit_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTunerFit(&fit_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_fits_get_count(SEXP fits_value) {
    RfqTunerFits *fits_native = read_handle(fits_value, "fits", "RfqTunerFits");
    size_t count_native = 0;
    RfqTunerStatus status = rfq_tuner_fits_get_count(fits_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_get_device_file(SEXP session_value) {
    RfqTunerSession *session_native = read_handle(session_value, "session", "RfqTunerSession");
    char *openpulse_native = NULL;
    SEXP openpulse_owner = PROTECT(make_owner("text", free_text));
    RfqTunerStatus status = rfq_tuner_get_device_file(session_native, &openpulse_native);
    R_SetExternalPtrAddr(openpulse_owner, openpulse_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(openpulse_native));
    free_text(openpulse_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_get_device_state(SEXP session_value) {
    RfqTunerSession *session_native = read_handle(session_value, "session", "RfqTunerSession");
    RfqTunerDeviceState *state_native = NULL;
    SEXP state_owner = PROTECT(make_owner("RfqTunerDeviceState", free_RfqTunerDeviceState));
    RfqTunerStatus status = rfq_tuner_get_device_state(session_native, &state_native);
    R_SetExternalPtrAddr(state_owner, state_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(state_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_hardware_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTunerHardwareConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("RfqTunerHardwareConfig", free_RfqTunerHardwareConfig));
    RfqTunerStatus status = rfq_tuner_hardware_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_hardware_config_to_json(SEXP config_value) {
    RfqTunerHardwareConfig *config_native = read_handle(config_value, "config", "RfqTunerHardwareConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqTunerStatus status = rfq_tuner_hardware_config_to_json(config_native, &json_native);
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

static SEXP C_rfq_tuner_node_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTunerNodeConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("RfqTunerNodeConfig", free_RfqTunerNodeConfig));
    RfqTunerStatus status = rfq_tuner_node_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_node_config_to_json(SEXP config_value) {
    RfqTunerNodeConfig *config_native = read_handle(config_value, "config", "RfqTunerNodeConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqTunerStatus status = rfq_tuner_node_config_to_json(config_native, &json_native);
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

static SEXP C_rfq_tuner_open(SEXP config_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    RfqTunerSession *session_native = NULL;
    SEXP session_owner = PROTECT(make_owner("RfqTunerSession", free_RfqTunerSession));
    RfqTunerStatus status = rfq_tuner_open(config_native, &session_native);
    R_SetExternalPtrAddr(session_owner, session_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(session_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_run_get(SEXP run_value, SEXP index_value) {
    RfqTunerRun *run_native = read_handle(run_value, "run", "RfqTunerRun");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqTunerOutcome outcome_native;
    memset(&outcome_native, 0, sizeof(outcome_native));
    RfqTunerStatus status = rfq_tuner_run_get(run_native, index_native, &outcome_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTunerOutcome(&outcome_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_run_get_count(SEXP run_value) {
    RfqTunerRun *run_native = read_handle(run_value, "run", "RfqTunerRun");
    size_t count_native = 0;
    RfqTunerStatus status = rfq_tuner_run_get_count(run_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_run_get_dataset(SEXP run_value) {
    RfqTunerRun *run_native = read_handle(run_value, "run", "RfqTunerRun");
    RfqTunerDataset *dataset_native = NULL;
    SEXP dataset_owner = PROTECT(make_owner("RfqTunerDataset", free_RfqTunerDataset));
    RfqTunerStatus status = rfq_tuner_run_get_dataset(run_native, &dataset_native);
    R_SetExternalPtrAddr(dataset_owner, dataset_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(dataset_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_run_get_fits(SEXP run_value, SEXP index_value) {
    RfqTunerRun *run_native = read_handle(run_value, "run", "RfqTunerRun");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqTunerFits *fits_native = NULL;
    SEXP fits_owner = PROTECT(make_owner("RfqTunerFits", free_RfqTunerFits));
    RfqTunerStatus status = rfq_tuner_run_get_fits(run_native, index_native, &fits_native);
    R_SetExternalPtrAddr(fits_owner, fits_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(fits_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_run_get_node(SEXP run_value) {
    RfqTunerRun *run_native = read_handle(run_value, "run", "RfqTunerRun");
    const char *node_native = NULL;
    RfqTunerStatus status = rfq_tuner_run_get_node(run_native, &node_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(node_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_run_node(SEXP session_value, SEXP node_value) {
    RfqTunerSession *session_native = read_handle(session_value, "session", "RfqTunerSession");
    const char *node_native = read_text_or_null(node_value, "node");
    RfqTunerRun *run_native = NULL;
    SEXP run_owner = PROTECT(make_owner("RfqTunerRun", free_RfqTunerRun));
    RfqTunerStatus status = rfq_tuner_run_node(session_native, node_native, &run_native);
    R_SetExternalPtrAddr(run_owner, run_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(run_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_session_config_add_cluster(SEXP config_value, SEXP name_value, SEXP address_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    const char *name_native = read_text_or_null(name_value, "name");
    const char *address_native = read_text_or_null(address_value, "address");
    RfqTunerStatus status = rfq_tuner_session_config_add_cluster(config_native, name_native, address_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_session_config_add_dependency(SEXP config_value, SEXP node_value, SEXP nodes_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    const char *node_native = read_text_or_null(node_value, "node");
    const char *const *nodes_native = read_text_array(nodes_value, "nodes");
    size_t node_count_native = 0;
    node_count_native = (size_t)Rf_xlength(nodes_value);
    RfqTunerStatus status = rfq_tuner_session_config_add_dependency(config_native, node_native, nodes_native, node_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_session_config_new(SEXP qubits_value, SEXP device_config_value, SEXP hardware_config_value) {
    const char *const *qubits_native = read_text_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    RfqTunerDeviceConfig *device_config_native = read_handle(device_config_value, "device_config", "RfqTunerDeviceConfig");
    RfqTunerHardwareConfig *hardware_config_native = read_handle(hardware_config_value, "hardware_config", "RfqTunerHardwareConfig");
    RfqTunerSessionConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("RfqTunerSessionConfig", free_RfqTunerSessionConfig));
    RfqTunerStatus status = rfq_tuner_session_config_new(qubits_native, qubit_count_native, device_config_native, hardware_config_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_session_config_set_couplers(SEXP config_value, SEXP couplers_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    const char *const *couplers_native = read_text_array(couplers_value, "couplers");
    size_t coupler_count_native = 0;
    coupler_count_native = (size_t)Rf_xlength(couplers_value);
    RfqTunerStatus status = rfq_tuner_session_config_set_couplers(config_native, couplers_native, coupler_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_session_config_set_node_config(SEXP config_value, SEXP node_config_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    RfqTunerNodeConfig *node_config_native = read_handle(node_config_value, "node_config", "RfqTunerNodeConfig");
    RfqTunerStatus status = rfq_tuner_session_config_set_node_config(config_native, node_config_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_session_config_set_output(SEXP config_value, SEXP output_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    const char *output_native = read_text_or_null(output_value, "output");
    RfqTunerStatus status = rfq_tuner_session_config_set_output(config_native, output_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_session_config_set_spi(SEXP config_value, SEXP spi_config_value, SEXP spi_port_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    RfqTunerSpiConfig *spi_config_native = read_handle(spi_config_value, "spi_config", "RfqTunerSpiConfig");
    const char *spi_port_native = read_text_or_null(spi_port_value, "spi_port");
    RfqTunerStatus status = rfq_tuner_session_config_set_spi(config_native, spi_config_native, spi_port_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_session_config_set_start(SEXP config_value, SEXP start_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    RfqTunerDeviceState *start_native = read_handle(start_value, "start", "RfqTunerDeviceState");
    RfqTunerStatus status = rfq_tuner_session_config_set_start(config_native, start_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_session_config_set_timeout(SEXP config_value, SEXP timeout_ms_value) {
    RfqTunerSessionConfig *config_native = read_handle(config_value, "config", "RfqTunerSessionConfig");
    uint64_t timeout_ms_native = (uint64_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, MAX_WHOLE);
    RfqTunerStatus status = rfq_tuner_session_config_set_timeout(config_native, timeout_ms_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_spi_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTunerSpiConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("RfqTunerSpiConfig", free_RfqTunerSpiConfig));
    RfqTunerStatus status = rfq_tuner_spi_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_spi_config_to_json(SEXP config_value) {
    RfqTunerSpiConfig *config_native = read_handle(config_value, "config", "RfqTunerSpiConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqTunerStatus status = rfq_tuner_spi_config_to_json(config_native, &json_native);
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

static SEXP C_rfq_tuner_start_nodes(SEXP session_value, SEXP nodes_value) {
    RfqTunerSession *session_native = read_handle(session_value, "session", "RfqTunerSession");
    const char *const *nodes_native = read_text_array(nodes_value, "nodes");
    size_t node_count_native = 0;
    node_count_native = (size_t)Rf_xlength(nodes_value);
    RfqTunerTune *tune_native = NULL;
    SEXP tune_owner = PROTECT(make_owner("RfqTunerTune", free_RfqTunerTune));
    RfqTunerStatus status = rfq_tuner_start_nodes(session_native, nodes_native, node_count_native, &tune_native);
    R_SetExternalPtrAddr(tune_owner, tune_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(tune_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_start_tune(SEXP session_value, SEXP target_value) {
    RfqTunerSession *session_native = read_handle(session_value, "session", "RfqTunerSession");
    const char *target_native = read_text_or_null(target_value, "target");
    RfqTunerTune *tune_native = NULL;
    SEXP tune_owner = PROTECT(make_owner("RfqTunerTune", free_RfqTunerTune));
    RfqTunerStatus status = rfq_tuner_start_tune(session_native, target_native, &tune_native);
    R_SetExternalPtrAddr(tune_owner, tune_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(tune_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_tuner_stop(SEXP session_value) {
    RfqTunerSession *session_native = read_handle(session_value, "session", "RfqTunerSession");
    rfq_tuner_stop(session_native);
    return R_NilValue;
}

static SEXP C_rfq_tuner_tune_advance(SEXP tune_value) {
    RfqTunerTune *tune_native = read_handle(tune_value, "tune", "RfqTunerTune");
    bool has_event_native = 0;
    RfqTunerStatus status = rfq_tuner_tune_advance(tune_native, &has_event_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarLogical(has_event_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_tune_end(SEXP tune_value) {
    RfqTunerTune *tune_native = read_handle(tune_value, "tune", "RfqTunerTune");
    RfqTunerStatus status = rfq_tuner_tune_end(tune_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_tuner_tune_get_event(SEXP tune_value) {
    RfqTunerTune *tune_native = read_handle(tune_value, "tune", "RfqTunerTune");
    RfqTunerEvent event_native;
    memset(&event_native, 0, sizeof(event_native));
    RfqTunerStatus status = rfq_tuner_tune_get_event(tune_native, &event_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqTunerEvent(&event_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_tuner_tune_get_run(SEXP tune_value) {
    RfqTunerTune *tune_native = read_handle(tune_value, "tune", "RfqTunerTune");
    RfqTunerRun *run_native = NULL;
    SEXP run_owner = PROTECT(make_owner("RfqTunerRun", free_RfqTunerRun));
    RfqTunerStatus status = rfq_tuner_tune_get_run(tune_native, &run_native);
    R_SetExternalPtrAddr(run_owner, run_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(run_owner);
    UNPROTECT(2);
    return result;
}

const R_CallMethodDef rfqontrol_tuner_functions[] = {
    {"C_rfq_tuner_dataset_free", (DL_FUNC)&C_rfq_tuner_dataset_free, 1},
    {"C_rfq_tuner_device_config_free", (DL_FUNC)&C_rfq_tuner_device_config_free, 1},
    {"C_rfq_tuner_device_state_free", (DL_FUNC)&C_rfq_tuner_device_state_free, 1},
    {"C_rfq_tuner_fits_free", (DL_FUNC)&C_rfq_tuner_fits_free, 1},
    {"C_rfq_tuner_hardware_config_free", (DL_FUNC)&C_rfq_tuner_hardware_config_free, 1},
    {"C_rfq_tuner_node_config_free", (DL_FUNC)&C_rfq_tuner_node_config_free, 1},
    {"C_rfq_tuner_run_free", (DL_FUNC)&C_rfq_tuner_run_free, 1},
    {"C_rfq_tuner_close", (DL_FUNC)&C_rfq_tuner_close, 1},
    {"C_rfq_tuner_session_config_free", (DL_FUNC)&C_rfq_tuner_session_config_free, 1},
    {"C_rfq_tuner_spi_config_free", (DL_FUNC)&C_rfq_tuner_spi_config_free, 1},
    {"C_rfq_tuner_tune_free", (DL_FUNC)&C_rfq_tuner_tune_free, 1},
    {"C_rfq_tuner_analyse", (DL_FUNC)&C_rfq_tuner_analyse, 3},
    {"C_rfq_tuner_dataset_get_attributes", (DL_FUNC)&C_rfq_tuner_dataset_get_attributes, 1},
    {"C_rfq_tuner_dataset_get_axis", (DL_FUNC)&C_rfq_tuner_dataset_get_axis, 2},
    {"C_rfq_tuner_dataset_get_axis_count", (DL_FUNC)&C_rfq_tuner_dataset_get_axis_count, 1},
    {"C_rfq_tuner_dataset_get_variable", (DL_FUNC)&C_rfq_tuner_dataset_get_variable, 2},
    {"C_rfq_tuner_dataset_get_variable_count", (DL_FUNC)&C_rfq_tuner_dataset_get_variable_count, 1},
    {"C_rfq_tuner_dataset_read", (DL_FUNC)&C_rfq_tuner_dataset_read, 1},
    {"C_rfq_tuner_device_config_read", (DL_FUNC)&C_rfq_tuner_device_config_read, 2},
    {"C_rfq_tuner_device_config_to_json", (DL_FUNC)&C_rfq_tuner_device_config_to_json, 1},
    {"C_rfq_tuner_device_state_read", (DL_FUNC)&C_rfq_tuner_device_state_read, 2},
    {"C_rfq_tuner_device_state_to_json", (DL_FUNC)&C_rfq_tuner_device_state_to_json, 1},
    {"C_rfq_tuner_fits_get", (DL_FUNC)&C_rfq_tuner_fits_get, 2},
    {"C_rfq_tuner_fits_get_count", (DL_FUNC)&C_rfq_tuner_fits_get_count, 1},
    {"C_rfq_tuner_get_device_file", (DL_FUNC)&C_rfq_tuner_get_device_file, 1},
    {"C_rfq_tuner_get_device_state", (DL_FUNC)&C_rfq_tuner_get_device_state, 1},
    {"C_rfq_tuner_hardware_config_read", (DL_FUNC)&C_rfq_tuner_hardware_config_read, 2},
    {"C_rfq_tuner_hardware_config_to_json", (DL_FUNC)&C_rfq_tuner_hardware_config_to_json, 1},
    {"C_rfq_tuner_node_config_read", (DL_FUNC)&C_rfq_tuner_node_config_read, 2},
    {"C_rfq_tuner_node_config_to_json", (DL_FUNC)&C_rfq_tuner_node_config_to_json, 1},
    {"C_rfq_tuner_open", (DL_FUNC)&C_rfq_tuner_open, 1},
    {"C_rfq_tuner_run_get", (DL_FUNC)&C_rfq_tuner_run_get, 2},
    {"C_rfq_tuner_run_get_count", (DL_FUNC)&C_rfq_tuner_run_get_count, 1},
    {"C_rfq_tuner_run_get_dataset", (DL_FUNC)&C_rfq_tuner_run_get_dataset, 1},
    {"C_rfq_tuner_run_get_fits", (DL_FUNC)&C_rfq_tuner_run_get_fits, 2},
    {"C_rfq_tuner_run_get_node", (DL_FUNC)&C_rfq_tuner_run_get_node, 1},
    {"C_rfq_tuner_run_node", (DL_FUNC)&C_rfq_tuner_run_node, 2},
    {"C_rfq_tuner_session_config_add_cluster", (DL_FUNC)&C_rfq_tuner_session_config_add_cluster, 3},
    {"C_rfq_tuner_session_config_add_dependency", (DL_FUNC)&C_rfq_tuner_session_config_add_dependency, 3},
    {"C_rfq_tuner_session_config_new", (DL_FUNC)&C_rfq_tuner_session_config_new, 3},
    {"C_rfq_tuner_session_config_set_couplers", (DL_FUNC)&C_rfq_tuner_session_config_set_couplers, 2},
    {"C_rfq_tuner_session_config_set_node_config", (DL_FUNC)&C_rfq_tuner_session_config_set_node_config, 2},
    {"C_rfq_tuner_session_config_set_output", (DL_FUNC)&C_rfq_tuner_session_config_set_output, 2},
    {"C_rfq_tuner_session_config_set_spi", (DL_FUNC)&C_rfq_tuner_session_config_set_spi, 3},
    {"C_rfq_tuner_session_config_set_start", (DL_FUNC)&C_rfq_tuner_session_config_set_start, 2},
    {"C_rfq_tuner_session_config_set_timeout", (DL_FUNC)&C_rfq_tuner_session_config_set_timeout, 2},
    {"C_rfq_tuner_spi_config_read", (DL_FUNC)&C_rfq_tuner_spi_config_read, 2},
    {"C_rfq_tuner_spi_config_to_json", (DL_FUNC)&C_rfq_tuner_spi_config_to_json, 1},
    {"C_rfq_tuner_start_nodes", (DL_FUNC)&C_rfq_tuner_start_nodes, 2},
    {"C_rfq_tuner_start_tune", (DL_FUNC)&C_rfq_tuner_start_tune, 2},
    {"C_rfq_tuner_stop", (DL_FUNC)&C_rfq_tuner_stop, 1},
    {"C_rfq_tuner_tune_advance", (DL_FUNC)&C_rfq_tuner_tune_advance, 1},
    {"C_rfq_tuner_tune_end", (DL_FUNC)&C_rfq_tuner_tune_end, 1},
    {"C_rfq_tuner_tune_get_event", (DL_FUNC)&C_rfq_tuner_tune_get_event, 1},
    {"C_rfq_tuner_tune_get_run", (DL_FUNC)&C_rfq_tuner_tune_get_run, 1},
    {NULL, NULL, 0},
};
