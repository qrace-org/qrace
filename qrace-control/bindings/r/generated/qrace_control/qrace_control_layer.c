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
// Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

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

#include "qrace_control.h"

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

static inline QraceControlAcquisitionProtocol read_QraceControlAcquisitionProtocol(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"ssb_integration_complex", "numerical_separated_weighted_integration", "thresholded_iq_integration", "trace", "trigger_count", "thresholded_trigger_count", "timetag", "timetag_trace"};
    static const QraceControlAcquisitionProtocol variants[] = {QRACE_CONTROL_SSB_INTEGRATION_COMPLEX, QRACE_CONTROL_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION, QRACE_CONTROL_THRESHOLDED_IQ_INTEGRATION, QRACE_CONTROL_TRACE, QRACE_CONTROL_TRIGGER_COUNT, QRACE_CONTROL_THRESHOLDED_TRIGGER_COUNT, QRACE_CONTROL_TIMETAG, QRACE_CONTROL_TIMETAG_TRACE};
    return variants[read_choice(value, index, name, choices, 8)];
}

static inline const char *get_QraceControlAcquisitionProtocol_name(QraceControlAcquisitionProtocol variant) {
    switch (variant) {
    case QRACE_CONTROL_SSB_INTEGRATION_COMPLEX: return "ssb_integration_complex";
    case QRACE_CONTROL_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION: return "numerical_separated_weighted_integration";
    case QRACE_CONTROL_THRESHOLDED_IQ_INTEGRATION: return "thresholded_iq_integration";
    case QRACE_CONTROL_TRACE: return "trace";
    case QRACE_CONTROL_TRIGGER_COUNT: return "trigger_count";
    case QRACE_CONTROL_THRESHOLDED_TRIGGER_COUNT: return "thresholded_trigger_count";
    case QRACE_CONTROL_TIMETAG: return "timetag";
    case QRACE_CONTROL_TIMETAG_TRACE: return "timetag_trace";
    }
    Rf_error("the library gave %d, which is no QraceControlAcquisitionProtocol: it is of another version", (int)variant);
}

static inline QraceControlBinMode read_QraceControlBinMode(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"average", "append", "distribution"};
    static const QraceControlBinMode variants[] = {QRACE_CONTROL_BIN_MODE_AVERAGE, QRACE_CONTROL_BIN_MODE_APPEND, QRACE_CONTROL_BIN_MODE_DISTRIBUTION};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_QraceControlBinMode_name(QraceControlBinMode variant) {
    switch (variant) {
    case QRACE_CONTROL_BIN_MODE_AVERAGE: return "average";
    case QRACE_CONTROL_BIN_MODE_APPEND: return "append";
    case QRACE_CONTROL_BIN_MODE_DISTRIBUTION: return "distribution";
    }
    Rf_error("the library gave %d, which is no QraceControlBinMode: it is of another version", (int)variant);
}

static inline QraceControlFormat read_QraceControlFormat(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"json", "yaml", "toml"};
    static const QraceControlFormat variants[] = {QRACE_CONTROL_FORMAT_JSON, QRACE_CONTROL_FORMAT_YAML, QRACE_CONTROL_FORMAT_TOML};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_QraceControlFormat_name(QraceControlFormat variant) {
    switch (variant) {
    case QRACE_CONTROL_FORMAT_JSON: return "json";
    case QRACE_CONTROL_FORMAT_YAML: return "yaml";
    case QRACE_CONTROL_FORMAT_TOML: return "toml";
    }
    Rf_error("the library gave %d, which is no QraceControlFormat: it is of another version", (int)variant);
}

static inline QraceControlGate read_QraceControlGate(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"x", "y", "x90", "y90", "z", "z90", "s", "s_dagger", "t", "t_dagger", "h", "reset", "cz", "cnot"};
    static const QraceControlGate variants[] = {QRACE_CONTROL_GATE_X, QRACE_CONTROL_GATE_Y, QRACE_CONTROL_GATE_X90, QRACE_CONTROL_GATE_Y90, QRACE_CONTROL_GATE_Z, QRACE_CONTROL_GATE_Z90, QRACE_CONTROL_GATE_S, QRACE_CONTROL_GATE_S_DAGGER, QRACE_CONTROL_GATE_T, QRACE_CONTROL_GATE_T_DAGGER, QRACE_CONTROL_GATE_H, QRACE_CONTROL_GATE_RESET, QRACE_CONTROL_GATE_CZ, QRACE_CONTROL_GATE_CNOT};
    return variants[read_choice(value, index, name, choices, 14)];
}

static inline const char *get_QraceControlGate_name(QraceControlGate variant) {
    switch (variant) {
    case QRACE_CONTROL_GATE_X: return "x";
    case QRACE_CONTROL_GATE_Y: return "y";
    case QRACE_CONTROL_GATE_X90: return "x90";
    case QRACE_CONTROL_GATE_Y90: return "y90";
    case QRACE_CONTROL_GATE_Z: return "z";
    case QRACE_CONTROL_GATE_Z90: return "z90";
    case QRACE_CONTROL_GATE_S: return "s";
    case QRACE_CONTROL_GATE_S_DAGGER: return "s_dagger";
    case QRACE_CONTROL_GATE_T: return "t";
    case QRACE_CONTROL_GATE_T_DAGGER: return "t_dagger";
    case QRACE_CONTROL_GATE_H: return "h";
    case QRACE_CONTROL_GATE_RESET: return "reset";
    case QRACE_CONTROL_GATE_CZ: return "cz";
    case QRACE_CONTROL_GATE_CNOT: return "cnot";
    }
    Rf_error("the library gave %d, which is no QraceControlGate: it is of another version", (int)variant);
}

static inline QraceControlInterpolation read_QraceControlInterpolation(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"linear", "nearest", "zero", "slinear", "quadratic", "cubic"};
    static const QraceControlInterpolation variants[] = {QRACE_CONTROL_INTERPOLATION_LINEAR, QRACE_CONTROL_INTERPOLATION_NEAREST, QRACE_CONTROL_INTERPOLATION_ZERO, QRACE_CONTROL_INTERPOLATION_SLINEAR, QRACE_CONTROL_INTERPOLATION_QUADRATIC, QRACE_CONTROL_INTERPOLATION_CUBIC};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_QraceControlInterpolation_name(QraceControlInterpolation variant) {
    switch (variant) {
    case QRACE_CONTROL_INTERPOLATION_LINEAR: return "linear";
    case QRACE_CONTROL_INTERPOLATION_NEAREST: return "nearest";
    case QRACE_CONTROL_INTERPOLATION_ZERO: return "zero";
    case QRACE_CONTROL_INTERPOLATION_SLINEAR: return "slinear";
    case QRACE_CONTROL_INTERPOLATION_QUADRATIC: return "quadratic";
    case QRACE_CONTROL_INTERPOLATION_CUBIC: return "cubic";
    }
    Rf_error("the library gave %d, which is no QraceControlInterpolation: it is of another version", (int)variant);
}

static inline QraceControlLoopStrategy read_QraceControlLoopStrategy(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"realtime", "unrolled"};
    static const QraceControlLoopStrategy variants[] = {QRACE_CONTROL_LOOP_STRATEGY_REALTIME, QRACE_CONTROL_LOOP_STRATEGY_UNROLLED};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_QraceControlLoopStrategy_name(QraceControlLoopStrategy variant) {
    switch (variant) {
    case QRACE_CONTROL_LOOP_STRATEGY_REALTIME: return "realtime";
    case QRACE_CONTROL_LOOP_STRATEGY_UNROLLED: return "unrolled";
    }
    Rf_error("the library gave %d, which is no QraceControlLoopStrategy: it is of another version", (int)variant);
}

static inline QraceControlModuleParameter read_QraceControlModuleParameter(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"output_attenuation", "input_attenuation", "input_gain", "dac_offset", "output_amplifier_offset", "input_offset", "lo_frequency", "lo_enabled"};
    static const QraceControlModuleParameter variants[] = {QRACE_CONTROL_OUTPUT_ATTENUATION, QRACE_CONTROL_INPUT_ATTENUATION, QRACE_CONTROL_INPUT_GAIN, QRACE_CONTROL_DAC_OFFSET, QRACE_CONTROL_OUTPUT_AMPLIFIER_OFFSET, QRACE_CONTROL_INPUT_OFFSET, QRACE_CONTROL_LO_FREQUENCY, QRACE_CONTROL_LO_ENABLED};
    return variants[read_choice(value, index, name, choices, 8)];
}

static inline const char *get_QraceControlModuleParameter_name(QraceControlModuleParameter variant) {
    switch (variant) {
    case QRACE_CONTROL_OUTPUT_ATTENUATION: return "output_attenuation";
    case QRACE_CONTROL_INPUT_ATTENUATION: return "input_attenuation";
    case QRACE_CONTROL_INPUT_GAIN: return "input_gain";
    case QRACE_CONTROL_DAC_OFFSET: return "dac_offset";
    case QRACE_CONTROL_OUTPUT_AMPLIFIER_OFFSET: return "output_amplifier_offset";
    case QRACE_CONTROL_INPUT_OFFSET: return "input_offset";
    case QRACE_CONTROL_LO_FREQUENCY: return "lo_frequency";
    case QRACE_CONTROL_LO_ENABLED: return "lo_enabled";
    }
    Rf_error("the library gave %d, which is no QraceControlModuleParameter: it is of another version", (int)variant);
}

static inline QraceControlOutputType read_QraceControlOutputType(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"bool", "int", "uint", "float", "angle", "bit"};
    static const QraceControlOutputType variants[] = {QRACE_CONTROL_OUTPUT_BOOL, QRACE_CONTROL_OUTPUT_INT, QRACE_CONTROL_OUTPUT_UINT, QRACE_CONTROL_OUTPUT_FLOAT, QRACE_CONTROL_OUTPUT_ANGLE, QRACE_CONTROL_OUTPUT_BIT};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_QraceControlOutputType_name(QraceControlOutputType variant) {
    switch (variant) {
    case QRACE_CONTROL_OUTPUT_BOOL: return "bool";
    case QRACE_CONTROL_OUTPUT_INT: return "int";
    case QRACE_CONTROL_OUTPUT_UINT: return "uint";
    case QRACE_CONTROL_OUTPUT_FLOAT: return "float";
    case QRACE_CONTROL_OUTPUT_ANGLE: return "angle";
    case QRACE_CONTROL_OUTPUT_BIT: return "bit";
    }
    Rf_error("the library gave %d, which is no QraceControlOutputType: it is of another version", (int)variant);
}

static inline QraceControlOverrideKind read_QraceControlOverrideKind(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"number", "text", "flag"};
    static const QraceControlOverrideKind variants[] = {QRACE_CONTROL_OVERRIDE_NUMBER, QRACE_CONTROL_OVERRIDE_TEXT, QRACE_CONTROL_OVERRIDE_FLAG};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_QraceControlOverrideKind_name(QraceControlOverrideKind variant) {
    switch (variant) {
    case QRACE_CONTROL_OVERRIDE_NUMBER: return "number";
    case QRACE_CONTROL_OVERRIDE_TEXT: return "text";
    case QRACE_CONTROL_OVERRIDE_FLAG: return "flag";
    }
    Rf_error("the library gave %d, which is no QraceControlOverrideKind: it is of another version", (int)variant);
}

static inline QraceControlReferencePoint read_QraceControlReferencePoint(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"start", "center", "end"};
    static const QraceControlReferencePoint variants[] = {QRACE_CONTROL_REFERENCE_POINT_START, QRACE_CONTROL_REFERENCE_POINT_CENTER, QRACE_CONTROL_REFERENCE_POINT_END};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_QraceControlReferencePoint_name(QraceControlReferencePoint variant) {
    switch (variant) {
    case QRACE_CONTROL_REFERENCE_POINT_START: return "start";
    case QRACE_CONTROL_REFERENCE_POINT_CENTER: return "center";
    case QRACE_CONTROL_REFERENCE_POINT_END: return "end";
    }
    Rf_error("the library gave %d, which is no QraceControlReferencePoint: it is of another version", (int)variant);
}

static inline QraceControlSequencerStates read_QraceControlSequencerStates(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"idle", "armed", "running", "q1_stopped", "stopped"};
    static const QraceControlSequencerStates variants[] = {QRACE_CONTROL_SEQUENCER_STATE_IDLE, QRACE_CONTROL_SEQUENCER_STATE_ARMED, QRACE_CONTROL_SEQUENCER_STATE_RUNNING, QRACE_CONTROL_SEQUENCER_STATE_Q1_STOPPED, QRACE_CONTROL_SEQUENCER_STATE_STOPPED};
    return variants[read_choice(value, index, name, choices, 5)];
}

static inline const char *get_QraceControlSequencerStates_name(QraceControlSequencerStates variant) {
    switch (variant) {
    case QRACE_CONTROL_SEQUENCER_STATE_IDLE: return "idle";
    case QRACE_CONTROL_SEQUENCER_STATE_ARMED: return "armed";
    case QRACE_CONTROL_SEQUENCER_STATE_RUNNING: return "running";
    case QRACE_CONTROL_SEQUENCER_STATE_Q1_STOPPED: return "q1_stopped";
    case QRACE_CONTROL_SEQUENCER_STATE_STOPPED: return "stopped";
    }
    Rf_error("the library gave %d, which is no QraceControlSequencerStates: it is of another version", (int)variant);
}

static inline QraceControlSequencerStatuses read_QraceControlSequencerStatuses(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"okay", "warning", "error"};
    static const QraceControlSequencerStatuses variants[] = {QRACE_CONTROL_SEQUENCER_STATUS_OKAY, QRACE_CONTROL_SEQUENCER_STATUS_WARNING, QRACE_CONTROL_SEQUENCER_STATUS_ERROR};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_QraceControlSequencerStatuses_name(QraceControlSequencerStatuses variant) {
    switch (variant) {
    case QRACE_CONTROL_SEQUENCER_STATUS_OKAY: return "okay";
    case QRACE_CONTROL_SEQUENCER_STATUS_WARNING: return "warning";
    case QRACE_CONTROL_SEQUENCER_STATUS_ERROR: return "error";
    }
    Rf_error("the library gave %d, which is no QraceControlSequencerStatuses: it is of another version", (int)variant);
}

static inline QraceControlSpan read_QraceControlSpan(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"span_max_uni", "span_max_bi", "span_min_bi", "span_4v_uni", "span_4v_bi", "span_8v_uni", "span_8v_bi", "span_2v_bi"};
    static const QraceControlSpan variants[] = {QRACE_CONTROL_SPAN_MAX_UNI, QRACE_CONTROL_SPAN_MAX_BI, QRACE_CONTROL_SPAN_MIN_BI, QRACE_CONTROL_SPAN_4V_UNI, QRACE_CONTROL_SPAN_4V_BI, QRACE_CONTROL_SPAN_8V_UNI, QRACE_CONTROL_SPAN_8V_BI, QRACE_CONTROL_SPAN_2V_BI};
    return variants[read_choice(value, index, name, choices, 8)];
}

static inline const char *get_QraceControlSpan_name(QraceControlSpan variant) {
    switch (variant) {
    case QRACE_CONTROL_SPAN_MAX_UNI: return "span_max_uni";
    case QRACE_CONTROL_SPAN_MAX_BI: return "span_max_bi";
    case QRACE_CONTROL_SPAN_MIN_BI: return "span_min_bi";
    case QRACE_CONTROL_SPAN_4V_UNI: return "span_4v_uni";
    case QRACE_CONTROL_SPAN_4V_BI: return "span_4v_bi";
    case QRACE_CONTROL_SPAN_8V_UNI: return "span_8v_uni";
    case QRACE_CONTROL_SPAN_8V_BI: return "span_8v_bi";
    case QRACE_CONTROL_SPAN_2V_BI: return "span_2v_bi";
    }
    Rf_error("the library gave %d, which is no QraceControlSpan: it is of another version", (int)variant);
}

static inline QraceControlSpiModuleType read_QraceControlSpiModuleType(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"s4g", "d5a"};
    static const QraceControlSpiModuleType variants[] = {QRACE_CONTROL_SPI_S4G, QRACE_CONTROL_SPI_D5A};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_QraceControlSpiModuleType_name(QraceControlSpiModuleType variant) {
    switch (variant) {
    case QRACE_CONTROL_SPI_S4G: return "s4g";
    case QRACE_CONTROL_SPI_D5A: return "d5a";
    }
    Rf_error("the library gave %d, which is no QraceControlSpiModuleType: it is of another version", (int)variant);
}

static inline const char *get_QraceControlStatus_name(QraceControlStatus variant) {
    switch (variant) {
    case QRACE_CONTROL_OK: return "ok";
    case QRACE_CONTROL_CONNECTION_ERROR: return "connection_error";
    case QRACE_CONTROL_TIMEOUT: return "timeout";
    case QRACE_CONTROL_PROTOCOL_ERROR: return "protocol_error";
    case QRACE_CONTROL_INSTRUMENT_ERROR: return "instrument_error";
    case QRACE_CONTROL_UNSUPPORTED: return "unsupported";
    case QRACE_CONTROL_INVALID_INPUT: return "invalid_input";
    case QRACE_CONTROL_INTERNAL_ERROR: return "internal_error";
    case QRACE_CONTROL_STOPPED: return "stopped";
    }
    Rf_error("the library gave %d, which is no QraceControlStatus: it is of another version", (int)variant);
}

static inline QraceControlTimeRef read_QraceControlTimeRef(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"start", "end", "first", "timestamp", "port"};
    static const QraceControlTimeRef variants[] = {QRACE_CONTROL_TIME_REF_START, QRACE_CONTROL_TIME_REF_END, QRACE_CONTROL_TIME_REF_FIRST, QRACE_CONTROL_TIME_REF_TIMESTAMP, QRACE_CONTROL_TIME_REF_PORT};
    return variants[read_choice(value, index, name, choices, 5)];
}

static inline const char *get_QraceControlTimeRef_name(QraceControlTimeRef variant) {
    switch (variant) {
    case QRACE_CONTROL_TIME_REF_START: return "start";
    case QRACE_CONTROL_TIME_REF_END: return "end";
    case QRACE_CONTROL_TIME_REF_FIRST: return "first";
    case QRACE_CONTROL_TIME_REF_TIMESTAMP: return "timestamp";
    case QRACE_CONTROL_TIME_REF_PORT: return "port";
    }
    Rf_error("the library gave %d, which is no QraceControlTimeRef: it is of another version", (int)variant);
}

static inline QraceControlTimeSource read_QraceControlTimeSource(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"first", "second", "last"};
    static const QraceControlTimeSource variants[] = {QRACE_CONTROL_TIME_SOURCE_FIRST, QRACE_CONTROL_TIME_SOURCE_SECOND, QRACE_CONTROL_TIME_SOURCE_LAST};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_QraceControlTimeSource_name(QraceControlTimeSource variant) {
    switch (variant) {
    case QRACE_CONTROL_TIME_SOURCE_FIRST: return "first";
    case QRACE_CONTROL_TIME_SOURCE_SECOND: return "second";
    case QRACE_CONTROL_TIME_SOURCE_LAST: return "last";
    }
    Rf_error("the library gave %d, which is no QraceControlTimeSource: it is of another version", (int)variant);
}

static inline QraceControlTriggerCondition read_QraceControlTriggerCondition(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"less_than", "greater_than_equal_to"};
    static const QraceControlTriggerCondition variants[] = {QRACE_CONTROL_TRIGGER_CONDITION_LESS_THAN, QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_QraceControlTriggerCondition_name(QraceControlTriggerCondition variant) {
    switch (variant) {
    case QRACE_CONTROL_TRIGGER_CONDITION_LESS_THAN: return "less_than";
    case QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO: return "greater_than_equal_to";
    }
    Rf_error("the library gave %d, which is no QraceControlTriggerCondition: it is of another version", (int)variant);
}

static inline QraceControlTriggerOperator read_QraceControlTriggerOperator(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"or", "nor", "and", "nand", "xor", "xnor"};
    static const QraceControlTriggerOperator variants[] = {QRACE_CONTROL_TRIGGER_OPERATOR_OR, QRACE_CONTROL_TRIGGER_OPERATOR_NOR, QRACE_CONTROL_TRIGGER_OPERATOR_AND, QRACE_CONTROL_TRIGGER_OPERATOR_NAND, QRACE_CONTROL_TRIGGER_OPERATOR_XOR, QRACE_CONTROL_TRIGGER_OPERATOR_XNOR};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_QraceControlTriggerOperator_name(QraceControlTriggerOperator variant) {
    switch (variant) {
    case QRACE_CONTROL_TRIGGER_OPERATOR_OR: return "or";
    case QRACE_CONTROL_TRIGGER_OPERATOR_NOR: return "nor";
    case QRACE_CONTROL_TRIGGER_OPERATOR_AND: return "and";
    case QRACE_CONTROL_TRIGGER_OPERATOR_NAND: return "nand";
    case QRACE_CONTROL_TRIGGER_OPERATOR_XOR: return "xor";
    case QRACE_CONTROL_TRIGGER_OPERATOR_XNOR: return "xnor";
    }
    Rf_error("the library gave %d, which is no QraceControlTriggerOperator: it is of another version", (int)variant);
}

static inline QraceControlValuesKind read_QraceControlValuesKind(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"iq", "thresholded", "counts", "distribution", "times", "time_traces"};
    static const QraceControlValuesKind variants[] = {QRACE_CONTROL_VALUES_IQ, QRACE_CONTROL_VALUES_THRESHOLDED, QRACE_CONTROL_VALUES_COUNTS, QRACE_CONTROL_VALUES_DISTRIBUTION, QRACE_CONTROL_VALUES_TIMES, QRACE_CONTROL_VALUES_TIME_TRACES};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_QraceControlValuesKind_name(QraceControlValuesKind variant) {
    switch (variant) {
    case QRACE_CONTROL_VALUES_IQ: return "iq";
    case QRACE_CONTROL_VALUES_THRESHOLDED: return "thresholded";
    case QRACE_CONTROL_VALUES_COUNTS: return "counts";
    case QRACE_CONTROL_VALUES_DISTRIBUTION: return "distribution";
    case QRACE_CONTROL_VALUES_TIMES: return "times";
    case QRACE_CONTROL_VALUES_TIME_TRACES: return "time_traces";
    }
    Rf_error("the library gave %d, which is no QraceControlValuesKind: it is of another version", (int)variant);
}

static inline const QraceControlAcquisitionResult *read_QraceControlAcquisitionResult_array(SEXP array, const char *name);
static inline const bool *read_bool_array(SEXP array, const char *name);
static inline const size_t *read_size_array(SEXP array, const char *name);
static inline const double *read_double_array(SEXP array, const char *name);
static inline const int64_t *read_int64_array(SEXP array, const char *name);
static inline const char *const *read_text_array(SEXP array, const char *name);
static inline const QraceControlDeviceOverride *read_QraceControlDeviceOverride_array(SEXP array, const char *name);
static inline const QraceControlComplex *read_QraceControlComplex_array(SEXP array, const char *name);
static inline const QraceControlTimingConstraint *read_QraceControlTimingConstraint_array(SEXP array, const char *name);
static inline const QraceControlWaveform *read_QraceControlWaveform_array(SEXP array, const char *name);
static inline const QraceControlAcquisitionSpec *read_QraceControlAcquisitionSpec_array(SEXP array, const char *name);
static inline const uint32_t *read_uint32_array(SEXP array, const char *name);
static inline SEXP make_uint64_array(const uint64_t *values, size_t count);
static inline SEXP make_double_array(const double *values, size_t count);
static inline SEXP make_uint32_array(const uint32_t *values, size_t count);
static inline SEXP make_size_array(const size_t *values, size_t count);
static inline SEXP make_bool_array(const bool *values, size_t count);
static inline SEXP make_int64_array(const int64_t *values, size_t count);
static inline SEXP make_text_array(const char *const *values, size_t count);
static inline SEXP make_QraceControlSpiModule_array(const QraceControlSpiModule *values, size_t count);
static inline SEXP make_QraceControlAcquisition(const QraceControlAcquisition *native);
static inline QraceControlAcquisitionResult read_QraceControlAcquisitionResult(SEXP list, const char *name);
static inline SEXP make_QraceControlAcquisitionResult(const QraceControlAcquisitionResult *native);
static inline QraceControlAcquisitionSpec read_QraceControlAcquisitionSpec(SEXP list, const char *name);
static inline QraceControlChannelMap read_QraceControlChannelMap(SEXP list, const char *name);
static inline SEXP make_QraceControlChannelMap(const QraceControlChannelMap *native);
static inline QraceControlComplex read_QraceControlComplex(SEXP list, const char *name);
static inline QraceControlDeviceOverride read_QraceControlDeviceOverride(SEXP list, const char *name);
static inline SEXP make_QraceControlIdentity(const QraceControlIdentity *native);
static inline SEXP make_QraceControlModule(const QraceControlModule *native);
static inline SEXP make_QraceControlOutput(const QraceControlOutput *native);
static inline QraceControlPlacement read_QraceControlPlacement(SEXP list, const char *name);
static inline SEXP make_QraceControlScopePath(const QraceControlScopePath *native);
static inline SEXP make_QraceControlSequencerStatus(const QraceControlSequencerStatus *native);
static inline SEXP make_QraceControlSpiModule(const QraceControlSpiModule *native);
static inline SEXP make_QraceControlSpiModules(const QraceControlSpiModules *native);
static inline QraceControlTimingConstraint read_QraceControlTimingConstraint(SEXP list, const char *name);
static inline QraceControlWaveform read_QraceControlWaveform(SEXP list, const char *name);

static inline const QraceControlAcquisitionResult *read_QraceControlAcquisitionResult_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceControlAcquisitionResult *values = (QraceControlAcquisitionResult *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceControlAcquisitionResult));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceControlAcquisitionResult(VECTOR_ELT(array, index), name);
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

static inline const int64_t *read_int64_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    int64_t *values = (int64_t *)R_alloc((size_t)Rf_xlength(array), sizeof(int64_t));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = (int64_t)read_whole(array, index, name, -MAX_WHOLE, MAX_WHOLE);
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

static inline const QraceControlDeviceOverride *read_QraceControlDeviceOverride_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceControlDeviceOverride *values = (QraceControlDeviceOverride *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceControlDeviceOverride));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceControlDeviceOverride(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const QraceControlComplex *read_QraceControlComplex_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceControlComplex *values = (QraceControlComplex *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceControlComplex));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceControlComplex(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const QraceControlTimingConstraint *read_QraceControlTimingConstraint_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceControlTimingConstraint *values = (QraceControlTimingConstraint *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceControlTimingConstraint));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceControlTimingConstraint(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const QraceControlWaveform *read_QraceControlWaveform_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceControlWaveform *values = (QraceControlWaveform *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceControlWaveform));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceControlWaveform(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const QraceControlAcquisitionSpec *read_QraceControlAcquisitionSpec_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    QraceControlAcquisitionSpec *values = (QraceControlAcquisitionSpec *)R_alloc((size_t)Rf_xlength(array), sizeof(QraceControlAcquisitionSpec));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_QraceControlAcquisitionSpec(VECTOR_ELT(array, index), name);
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

static inline SEXP make_uint32_array(const uint32_t *values, size_t count) {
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

static inline SEXP make_bool_array(const bool *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(LGLSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        LOGICAL(array)[index] = values[index];
    }
    UNPROTECT(1);
    return array;
}

static inline SEXP make_int64_array(const int64_t *values, size_t count) {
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

static inline SEXP make_QraceControlSpiModule_array(const QraceControlSpiModule *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_QraceControlSpiModule(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline const QraceControlComplex *read_QraceControlComplex_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    QraceControlComplex *copy = (QraceControlComplex *)R_alloc(1, sizeof(QraceControlComplex));
    *copy = read_QraceControlComplex(value, name);
    return copy;
}

static inline const QraceControlChannelMap *read_QraceControlChannelMap_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    QraceControlChannelMap *copy = (QraceControlChannelMap *)R_alloc(1, sizeof(QraceControlChannelMap));
    *copy = read_QraceControlChannelMap(value, name);
    return copy;
}

static inline const QraceControlPlacement *read_QraceControlPlacement_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    QraceControlPlacement *copy = (QraceControlPlacement *)R_alloc(1, sizeof(QraceControlPlacement));
    *copy = read_QraceControlPlacement(value, name);
    return copy;
}

static inline SEXP make_QraceControlAcquisition(const QraceControlAcquisition *native) {
    const char *names[] = {"name", "index", "scope_path0", "scope_path1", "integration_path0", "integration_path1", "threshold", "avg_cnt", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->index));
    SET_VECTOR_ELT(list, 2, make_QraceControlScopePath(&native->scope_path0));
    SET_VECTOR_ELT(list, 3, make_QraceControlScopePath(&native->scope_path1));
    SET_VECTOR_ELT(list, 4, make_double_array(native->integration_path0, native->integration_path0_length));
    SET_VECTOR_ELT(list, 5, make_double_array(native->integration_path1, native->integration_path1_length));
    SET_VECTOR_ELT(list, 6, make_double_array(native->threshold, native->threshold_length));
    SET_VECTOR_ELT(list, 7, make_uint32_array(native->avg_cnt, native->avg_cnt_length));
    UNPROTECT(1);
    return list;
}

static inline QraceControlAcquisitionResult read_QraceControlAcquisitionResult(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlAcquisitionResult native;
    memset(&native, 0, sizeof(native));
    SEXP label_value = get_member(list, "label");
    SEXP protocol_value = get_member(list, "protocol");
    SEXP bin_mode_value = get_member(list, "bin_mode");
    SEXP repetitions_value = get_member(list, "repetitions");
    SEXP kind_value = get_member(list, "kind");
    SEXP values_value = get_member(list, "values");
    SEXP imaginary_value = get_member(list, "imaginary");
    SEXP counts_value = get_member(list, "counts");
    SEXP occurrences_value = get_member(list, "occurrences");
    SEXP trace_ends_value = get_member(list, "trace_ends");
    if (!Rf_isNull(label_value)) {
        native.label = read_text_or_null(label_value, "label");
    }
    if (!Rf_isNull(protocol_value)) {
        native.protocol = read_QraceControlAcquisitionProtocol(get_only(protocol_value, "protocol"), 0, "protocol");
    }
    if (!Rf_isNull(bin_mode_value)) {
        native.bin_mode = read_QraceControlBinMode(get_only(bin_mode_value, "bin_mode"), 0, "bin_mode");
    }
    if (!Rf_isNull(repetitions_value)) {
        native.repetitions = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    }
    if (!Rf_isNull(kind_value)) {
        native.kind = read_QraceControlValuesKind(get_only(kind_value, "kind"), 0, "kind");
    }
    native.values = read_double_array(values_value, "values");
    native.imaginary = read_double_array(imaginary_value, "imaginary");
    native.length = (size_t)Rf_xlength(values_value);
    native.length = share_length(native.length, imaginary_value, "length");
    native.counts = read_uint32_array(counts_value, "counts");
    native.occurrences = read_uint32_array(occurrences_value, "occurrences");
    native.distribution_length = (size_t)Rf_xlength(counts_value);
    native.distribution_length = share_length(native.distribution_length, occurrences_value, "distribution_length");
    native.trace_ends = read_size_array(trace_ends_value, "trace_ends");
    native.trace_count = (size_t)Rf_xlength(trace_ends_value);
    return native;
}

static inline SEXP make_QraceControlAcquisitionResult(const QraceControlAcquisitionResult *native) {
    const char *names[] = {"label", "protocol", "bin_mode", "repetitions", "kind", "values", "imaginary", "counts", "occurrences", "trace_ends", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->label));
    SET_VECTOR_ELT(list, 1, make_text(get_QraceControlAcquisitionProtocol_name(native->protocol)));
    SET_VECTOR_ELT(list, 2, make_text(get_QraceControlBinMode_name(native->bin_mode)));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->repetitions));
    SET_VECTOR_ELT(list, 4, make_text(get_QraceControlValuesKind_name(native->kind)));
    SET_VECTOR_ELT(list, 5, make_double_array(native->values, native->length));
    SET_VECTOR_ELT(list, 6, make_double_array(native->imaginary, native->length));
    SET_VECTOR_ELT(list, 7, make_uint32_array(native->counts, native->distribution_length));
    SET_VECTOR_ELT(list, 8, make_uint32_array(native->occurrences, native->distribution_length));
    SET_VECTOR_ELT(list, 9, make_size_array(native->trace_ends, native->trace_count));
    UNPROTECT(1);
    return list;
}

static inline QraceControlAcquisitionSpec read_QraceControlAcquisitionSpec(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlAcquisitionSpec native;
    memset(&native, 0, sizeof(native));
    SEXP name_value = get_member(list, "name");
    SEXP num_bins_value = get_member(list, "num_bins");
    SEXP index_value = get_member(list, "index");
    if (!Rf_isNull(name_value)) {
        native.name = read_text_or_null(name_value, "name");
    }
    if (!Rf_isNull(num_bins_value)) {
        native.num_bins = (uint32_t)read_whole(get_only(num_bins_value, "num_bins"), 0, "num_bins", 0, UINT32_MAX);
    }
    native.index = read_uint32_array(get_only_or_null(index_value, "index"), "index");
    return native;
}

static inline QraceControlChannelMap read_QraceControlChannelMap(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlChannelMap native;
    memset(&native, 0, sizeof(native));
    SEXP path0_value = get_member(list, "path0");
    SEXP path1_value = get_member(list, "path1");
    native.path0 = read_uint32_array(path0_value, "path0");
    native.path0_length = (size_t)Rf_xlength(path0_value);
    native.path1 = read_uint32_array(path1_value, "path1");
    native.path1_length = (size_t)Rf_xlength(path1_value);
    return native;
}

static inline SEXP make_QraceControlChannelMap(const QraceControlChannelMap *native) {
    const char *names[] = {"path0", "path1", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_uint32_array(native->path0, native->path0_length));
    SET_VECTOR_ELT(list, 1, make_uint32_array(native->path1, native->path1_length));
    UNPROTECT(1);
    return list;
}

static inline QraceControlComplex read_QraceControlComplex(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlComplex native;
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

static inline QraceControlDeviceOverride read_QraceControlDeviceOverride(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlDeviceOverride native;
    memset(&native, 0, sizeof(native));
    SEXP name_value = get_member(list, "name");
    SEXP kind_value = get_member(list, "kind");
    SEXP number_value = get_member(list, "number");
    SEXP text_value = get_member(list, "text");
    SEXP flag_value = get_member(list, "flag");
    if (!Rf_isNull(name_value)) {
        native.name = read_text_or_null(name_value, "name");
    }
    if (!Rf_isNull(kind_value)) {
        native.kind = (uint32_t)read_whole(get_only(kind_value, "kind"), 0, "kind", 0, UINT32_MAX);
    }
    if (!Rf_isNull(number_value)) {
        native.number = read_number(get_only(number_value, "number"), 0, "number");
    }
    if (!Rf_isNull(text_value)) {
        native.text = read_text_or_null(text_value, "text");
    }
    if (!Rf_isNull(flag_value)) {
        native.flag = read_flag(get_only(flag_value, "flag"), 0, "flag");
    }
    return native;
}

static inline SEXP make_QraceControlIdentity(const QraceControlIdentity *native) {
    const char *names[] = {"manufacturer", "model", "serial", "firmware_version", "scpi_major", "scpi_minor", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->manufacturer));
    SET_VECTOR_ELT(list, 1, make_text(native->model));
    SET_VECTOR_ELT(list, 2, make_text(native->serial));
    SET_VECTOR_ELT(list, 3, make_text(native->firmware_version));
    SET_VECTOR_ELT(list, 4, Rf_ScalarReal(native->scpi_major));
    SET_VECTOR_ELT(list, 5, Rf_ScalarReal(native->scpi_minor));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceControlModule(const QraceControlModule *native) {
    const char *names[] = {"slot", "model", "is_rf", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(native->slot));
    SET_VECTOR_ELT(list, 1, make_text(native->model));
    SET_VECTOR_ELT(list, 2, Rf_ScalarLogical(native->is_rf));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceControlOutput(const QraceControlOutput *native) {
    const char *names[] = {"name", "output_type", "width", "shape", "bools", "integers", "floats", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_text(get_QraceControlOutputType_name(native->output_type)));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->width));
    SET_VECTOR_ELT(list, 3, make_size_array(native->shape, native->dimension_count));
    SET_VECTOR_ELT(list, 4, make_bool_array(native->bools, native->length));
    SET_VECTOR_ELT(list, 5, make_int64_array(native->integers, native->length));
    SET_VECTOR_ELT(list, 6, make_double_array(native->floats, native->length));
    UNPROTECT(1);
    return list;
}

static inline QraceControlPlacement read_QraceControlPlacement(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlPlacement native;
    memset(&native, 0, sizeof(native));
    SEXP label_value = get_member(list, "label");
    SEXP rel_time_value = get_member(list, "rel_time");
    SEXP ref_op_value = get_member(list, "ref_op");
    SEXP ref_pt_value = get_member(list, "ref_pt");
    SEXP ref_pt_new_value = get_member(list, "ref_pt_new");
    if (!Rf_isNull(label_value)) {
        native.label = read_text_or_null(label_value, "label");
    }
    if (!Rf_isNull(rel_time_value)) {
        native.rel_time = read_number(get_only(rel_time_value, "rel_time"), 0, "rel_time");
    }
    if (!Rf_isNull(ref_op_value)) {
        native.ref_op = read_text_or_null(ref_op_value, "ref_op");
    }
    if (!Rf_isNull(ref_pt_value)) {
        native.ref_pt = (uint32_t)read_whole(get_only(ref_pt_value, "ref_pt"), 0, "ref_pt", 0, UINT32_MAX);
    }
    if (!Rf_isNull(ref_pt_new_value)) {
        native.ref_pt_new = (uint32_t)read_whole(get_only(ref_pt_new_value, "ref_pt_new"), 0, "ref_pt_new", 0, UINT32_MAX);
    }
    return native;
}

static inline SEXP make_QraceControlScopePath(const QraceControlScopePath *native) {
    const char *names[] = {"data", "is_out_of_range", "avg_cnt", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_double_array(native->data, native->length));
    SET_VECTOR_ELT(list, 1, Rf_ScalarLogical(native->is_out_of_range));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->avg_cnt));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceControlSequencerStatus(const QraceControlSequencerStatus *native) {
    const char *names[] = {"status", "state", "exit_code", "info_flags", "warn_flags", "err_flags", "log", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(get_QraceControlSequencerStatuses_name(native->status)));
    SET_VECTOR_ELT(list, 1, make_text(get_QraceControlSequencerStates_name(native->state)));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->exit_code));
    SET_VECTOR_ELT(list, 3, make_text_array(native->info_flags, native->info_flag_count));
    SET_VECTOR_ELT(list, 4, make_text_array(native->warn_flags, native->warn_flag_count));
    SET_VECTOR_ELT(list, 5, make_text_array(native->err_flags, native->err_flag_count));
    SET_VECTOR_ELT(list, 6, make_text(native->log));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceControlSpiModule(const QraceControlSpiModule *native) {
    const char *names[] = {"address", "module_type", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(native->address));
    SET_VECTOR_ELT(list, 1, make_text(get_QraceControlSpiModuleType_name(native->module_type)));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_QraceControlSpiModules(const QraceControlSpiModules *native) {
    const char *names[] = {"modules", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_QraceControlSpiModule_array(native->modules, native->count));
    UNPROTECT(1);
    return list;
}

static inline QraceControlTimingConstraint read_QraceControlTimingConstraint(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlTimingConstraint native;
    memset(&native, 0, sizeof(native));
    SEXP rel_time_value = get_member(list, "rel_time");
    SEXP ref_schedulable_value = get_member(list, "ref_schedulable");
    SEXP ref_pt_value = get_member(list, "ref_pt");
    SEXP ref_pt_new_value = get_member(list, "ref_pt_new");
    if (!Rf_isNull(rel_time_value)) {
        native.rel_time = read_number(get_only(rel_time_value, "rel_time"), 0, "rel_time");
    }
    if (!Rf_isNull(ref_schedulable_value)) {
        native.ref_schedulable = read_text_or_null(ref_schedulable_value, "ref_schedulable");
    }
    if (!Rf_isNull(ref_pt_value)) {
        native.ref_pt = (uint32_t)read_whole(get_only(ref_pt_value, "ref_pt"), 0, "ref_pt", 0, UINT32_MAX);
    }
    if (!Rf_isNull(ref_pt_new_value)) {
        native.ref_pt_new = (uint32_t)read_whole(get_only(ref_pt_new_value, "ref_pt_new"), 0, "ref_pt_new", 0, UINT32_MAX);
    }
    return native;
}

static inline QraceControlWaveform read_QraceControlWaveform(SEXP list, const char *name) {
    read_list(list, name);
    QraceControlWaveform native;
    memset(&native, 0, sizeof(native));
    SEXP name_value = get_member(list, "name");
    SEXP data_value = get_member(list, "data");
    SEXP index_value = get_member(list, "index");
    if (!Rf_isNull(name_value)) {
        native.name = read_text_or_null(name_value, "name");
    }
    native.data = read_double_array(data_value, "data");
    native.length = (size_t)Rf_xlength(data_value);
    native.index = read_uint32_array(get_only_or_null(index_value, "index"), "index");
    return native;
}

static SEXP make_failure(QraceControlStatus status) {
    char *message = copy_text(qrace_control_last_error_message());
    char *detail = copy_text(qrace_control_last_error_detail());
    double line = qrace_control_last_error_line();
    double column = qrace_control_last_error_column();
    const char *names[] = {"status", "message", "line", "column", "detail", ""};
    SEXP failure = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(failure, 0, make_text(get_QraceControlStatus_name(status)));
    SET_VECTOR_ELT(failure, 1, make_text(message));
    SET_VECTOR_ELT(failure, 2, Rf_ScalarReal(line));
    SET_VECTOR_ELT(failure, 3, Rf_ScalarReal(column));
    SET_VECTOR_ELT(failure, 4, make_text(detail));
    free(message);
    free(detail);
    Rf_setAttrib(failure, R_ClassSymbol, PROTECT(Rf_mkString("qrace_control_failure")));
    UNPROTECT(2);
    return failure;
}

static void free_text(SEXP owner) {
    char *content = (char *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_free_string(content);
}

static void free_QraceControlAcquisitions(SEXP owner) {
    QraceControlAcquisitions *content = (QraceControlAcquisitions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_acquisitions_free(content);
}

static SEXP C_qrace_control_acquisitions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlAcquisitions")) {
        Rf_error("it must be a handle of the type QraceControlAcquisitions");
    }
    free_QraceControlAcquisitions(handle);
    return R_NilValue;
}

static void free_QraceControlChannels(SEXP owner) {
    QraceControlChannels *content = (QraceControlChannels *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_channels_free(content);
}

static SEXP C_qrace_control_channels_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlChannels")) {
        Rf_error("it must be a handle of the type QraceControlChannels");
    }
    free_QraceControlChannels(handle);
    return R_NilValue;
}

static void free_QraceControlClusterInstructions(SEXP owner) {
    QraceControlClusterInstructions *content = (QraceControlClusterInstructions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_cluster_instructions_free(content);
}

static SEXP C_qrace_control_cluster_instructions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlClusterInstructions")) {
        Rf_error("it must be a handle of the type QraceControlClusterInstructions");
    }
    free_QraceControlClusterInstructions(handle);
    return R_NilValue;
}

static void free_QraceControlCompiledInstructions(SEXP owner) {
    QraceControlCompiledInstructions *content = (QraceControlCompiledInstructions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_compiled_instructions_free(content);
}

static SEXP C_qrace_control_compiled_instructions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlCompiledInstructions")) {
        Rf_error("it must be a handle of the type QraceControlCompiledInstructions");
    }
    free_QraceControlCompiledInstructions(handle);
    return R_NilValue;
}

static void free_QraceControlConversionOptions(SEXP owner) {
    QraceControlConversionOptions *content = (QraceControlConversionOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_conversion_options_free(content);
}

static SEXP C_qrace_control_conversion_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlConversionOptions")) {
        Rf_error("it must be a handle of the type QraceControlConversionOptions");
    }
    free_QraceControlConversionOptions(handle);
    return R_NilValue;
}

static void free_QraceControlDeviceConfig(SEXP owner) {
    QraceControlDeviceConfig *content = (QraceControlDeviceConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_device_config_free(content);
}

static SEXP C_qrace_control_device_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlDeviceConfig")) {
        Rf_error("it must be a handle of the type QraceControlDeviceConfig");
    }
    free_QraceControlDeviceConfig(handle);
    return R_NilValue;
}

static void free_QraceControlHardwareConfig(SEXP owner) {
    QraceControlHardwareConfig *content = (QraceControlHardwareConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_hardware_config_free(content);
}

static SEXP C_qrace_control_hardware_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlHardwareConfig")) {
        Rf_error("it must be a handle of the type QraceControlHardwareConfig");
    }
    free_QraceControlHardwareConfig(handle);
    return R_NilValue;
}

static void free_QraceControlNumbers(SEXP owner) {
    QraceControlNumbers *content = (QraceControlNumbers *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_numbers_free(content);
}

static SEXP C_qrace_control_numbers_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlNumbers")) {
        Rf_error("it must be a handle of the type QraceControlNumbers");
    }
    free_QraceControlNumbers(handle);
    return R_NilValue;
}

static void free_QraceControlOperation(SEXP owner) {
    QraceControlOperation *content = (QraceControlOperation *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_operation_free(content);
}

static SEXP C_qrace_control_operation_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlOperation")) {
        Rf_error("it must be a handle of the type QraceControlOperation");
    }
    free_QraceControlOperation(handle);
    return R_NilValue;
}

static void free_QraceControlOutputs(SEXP owner) {
    QraceControlOutputs *content = (QraceControlOutputs *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_outputs_free(content);
}

static SEXP C_qrace_control_outputs_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlOutputs")) {
        Rf_error("it must be a handle of the type QraceControlOutputs");
    }
    free_QraceControlOutputs(handle);
    return R_NilValue;
}

static void free_QraceControlQbloxCluster(SEXP owner) {
    QraceControlQbloxCluster *content = (QraceControlQbloxCluster *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_qblox_close(content);
}

static SEXP C_qrace_control_qblox_close(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlQbloxCluster")) {
        Rf_error("it must be a handle of the type QraceControlQbloxCluster");
    }
    free_QraceControlQbloxCluster(handle);
    return R_NilValue;
}

static void free_QraceControlRampControl(SEXP owner) {
    QraceControlRampControl *content = (QraceControlRampControl *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_ramp_control_free(content);
}

static SEXP C_qrace_control_ramp_control_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlRampControl")) {
        Rf_error("it must be a handle of the type QraceControlRampControl");
    }
    free_QraceControlRampControl(handle);
    return R_NilValue;
}

static void free_QraceControlResults(SEXP owner) {
    QraceControlResults *content = (QraceControlResults *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_results_free(content);
}

static SEXP C_qrace_control_results_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlResults")) {
        Rf_error("it must be a handle of the type QraceControlResults");
    }
    free_QraceControlResults(handle);
    return R_NilValue;
}

static void free_QraceControlRunControl(SEXP owner) {
    QraceControlRunControl *content = (QraceControlRunControl *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_run_control_free(content);
}

static SEXP C_qrace_control_run_control_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlRunControl")) {
        Rf_error("it must be a handle of the type QraceControlRunControl");
    }
    free_QraceControlRunControl(handle);
    return R_NilValue;
}

static void free_QraceControlSchedule(SEXP owner) {
    QraceControlSchedule *content = (QraceControlSchedule *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_schedule_free(content);
}

static SEXP C_qrace_control_schedule_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlSchedule")) {
        Rf_error("it must be a handle of the type QraceControlSchedule");
    }
    free_QraceControlSchedule(handle);
    return R_NilValue;
}

static void free_QraceControlScheduleBuilder(SEXP owner) {
    QraceControlScheduleBuilder *content = (QraceControlScheduleBuilder *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_schedule_builder_free(content);
}

static SEXP C_qrace_control_schedule_builder_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlScheduleBuilder")) {
        Rf_error("it must be a handle of the type QraceControlScheduleBuilder");
    }
    free_QraceControlScheduleBuilder(handle);
    return R_NilValue;
}

static void free_QraceControlSequence(SEXP owner) {
    QraceControlSequence *content = (QraceControlSequence *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_sequence_free(content);
}

static SEXP C_qrace_control_sequence_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlSequence")) {
        Rf_error("it must be a handle of the type QraceControlSequence");
    }
    free_QraceControlSequence(handle);
    return R_NilValue;
}

static void free_QraceControlSequencerReport(SEXP owner) {
    QraceControlSequencerReport *content = (QraceControlSequencerReport *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_sequencer_report_free(content);
}

static SEXP C_qrace_control_sequencer_report_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlSequencerReport")) {
        Rf_error("it must be a handle of the type QraceControlSequencerReport");
    }
    free_QraceControlSequencerReport(handle);
    return R_NilValue;
}

static void free_QraceControlSpiRack(SEXP owner) {
    QraceControlSpiRack *content = (QraceControlSpiRack *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_spi_rack_close(content);
}

static SEXP C_qrace_control_spi_rack_close(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlSpiRack")) {
        Rf_error("it must be a handle of the type QraceControlSpiRack");
    }
    free_QraceControlSpiRack(handle);
    return R_NilValue;
}

static void free_QraceControlTimedSchedule(SEXP owner) {
    QraceControlTimedSchedule *content = (QraceControlTimedSchedule *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    qrace_control_timed_schedule_free(content);
}

static SEXP C_qrace_control_timed_schedule_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("QraceControlTimedSchedule")) {
        Rf_error("it must be a handle of the type QraceControlTimedSchedule");
    }
    free_QraceControlTimedSchedule(handle);
    return R_NilValue;
}

static SEXP C_qrace_control_acquisitions_get(SEXP acquisitions_value, SEXP index_value) {
    QraceControlAcquisitions *acquisitions_native = read_handle(acquisitions_value, "acquisitions", "QraceControlAcquisitions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceControlAcquisition acquisition_native;
    memset(&acquisition_native, 0, sizeof(acquisition_native));
    QraceControlStatus status = qrace_control_acquisitions_get(acquisitions_native, index_native, &acquisition_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlAcquisition(&acquisition_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_acquisitions_get_count(SEXP acquisitions_value) {
    QraceControlAcquisitions *acquisitions_native = read_handle(acquisitions_value, "acquisitions", "QraceControlAcquisitions");
    size_t count_native = 0;
    QraceControlStatus status = qrace_control_acquisitions_get_count(acquisitions_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_channels_get(SEXP channels_value) {
    QraceControlChannels *channels_native = read_handle(channels_value, "channels", "QraceControlChannels");
    QraceControlChannelMap map_native;
    memset(&map_native, 0, sizeof(map_native));
    QraceControlStatus status = qrace_control_channels_get(channels_native, &map_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlChannelMap(&map_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_cluster_instructions_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    QraceControlFormat format_native = read_QraceControlFormat(get_only(format_value, "format"), 0, "format");
    QraceControlClusterInstructions *instructions_native = NULL;
    SEXP instructions_owner = PROTECT(make_owner("QraceControlClusterInstructions", free_QraceControlClusterInstructions));
    QraceControlStatus status = qrace_control_cluster_instructions_read(text_native, format_native, &instructions_native);
    R_SetExternalPtrAddr(instructions_owner, instructions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(instructions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_cluster_instructions_to_json(SEXP instructions_value) {
    QraceControlClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceControlClusterInstructions");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_cluster_instructions_to_json(instructions_native, &json_native);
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

static SEXP C_qrace_control_compile(SEXP qasm_value, SEXP device_value, SEXP hardware_value, SEXP repetitions_value, SEXP options_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    QraceControlDeviceConfig *device_native = read_handle(device_value, "device", "QraceControlDeviceConfig");
    QraceControlHardwareConfig *hardware_native = read_handle(hardware_value, "hardware", "QraceControlHardwareConfig");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    QraceControlCompiledInstructions *compiled_native = NULL;
    SEXP compiled_owner = PROTECT(make_owner("QraceControlCompiledInstructions", free_QraceControlCompiledInstructions));
    QraceControlStatus status = qrace_control_compile(qasm_native, device_native, hardware_native, repetitions_native, options_native, &compiled_native);
    R_SetExternalPtrAddr(compiled_owner, compiled_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(compiled_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_compile_to_device(SEXP schedule_value, SEXP device_value) {
    QraceControlSchedule *schedule_native = read_handle(schedule_value, "schedule", "QraceControlSchedule");
    QraceControlDeviceConfig *device_native = read_handle(device_value, "device", "QraceControlDeviceConfig");
    QraceControlTimedSchedule *timed_native = NULL;
    SEXP timed_owner = PROTECT(make_owner("QraceControlTimedSchedule", free_QraceControlTimedSchedule));
    QraceControlStatus status = qrace_control_compile_to_device(schedule_native, device_native, &timed_native);
    R_SetExternalPtrAddr(timed_owner, timed_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(timed_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_compiled_instructions_get_cluster(SEXP compiled_value, SEXP name_value) {
    QraceControlCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "QraceControlCompiledInstructions");
    const char *name_native = read_text_or_null(name_value, "name");
    QraceControlClusterInstructions *instructions_native = NULL;
    SEXP instructions_owner = PROTECT(make_owner("QraceControlClusterInstructions", free_QraceControlClusterInstructions));
    QraceControlStatus status = qrace_control_compiled_instructions_get_cluster(compiled_native, name_native, &instructions_native);
    R_SetExternalPtrAddr(instructions_owner, instructions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(instructions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_compiled_instructions_get_generic(SEXP compiled_value, SEXP index_value) {
    QraceControlCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "QraceControlCompiledInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    double value_native = 0;
    QraceControlStatus status = qrace_control_compiled_instructions_get_generic(compiled_native, index_native, &name_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    const char *names[] = {"name", "value", ""};
    SEXP result = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(result, 0, make_text(name_native));
    SET_VECTOR_ELT(result, 1, Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_compiled_instructions_get_generic_count(SEXP compiled_value) {
    QraceControlCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "QraceControlCompiledInstructions");
    size_t count_native = 0;
    QraceControlStatus status = qrace_control_compiled_instructions_get_generic_count(compiled_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_compiled_instructions_get_name(SEXP compiled_value, SEXP index_value) {
    QraceControlCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "QraceControlCompiledInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    QraceControlStatus status = qrace_control_compiled_instructions_get_name(compiled_native, index_native, &name_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(name_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_compiled_instructions_get_name_count(SEXP compiled_value) {
    QraceControlCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "QraceControlCompiledInstructions");
    size_t count_native = 0;
    QraceControlStatus status = qrace_control_compiled_instructions_get_name_count(compiled_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_compiled_instructions_to_json(SEXP compiled_value) {
    QraceControlCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "QraceControlCompiledInstructions");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_compiled_instructions_to_json(compiled_native, &json_native);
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

static SEXP C_qrace_control_compute_outputs(SEXP qasm_value, SEXP options_value, SEXP results_value, SEXP repetitions_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    const QraceControlAcquisitionResult *results_native = read_QraceControlAcquisitionResult_array(results_value, "results");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(results_value);
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    QraceControlOutputs *outputs_native = NULL;
    SEXP outputs_owner = PROTECT(make_owner("QraceControlOutputs", free_QraceControlOutputs));
    QraceControlStatus status = qrace_control_compute_outputs(qasm_native, options_native, results_native, count_native, repetitions_native, &outputs_native);
    R_SetExternalPtrAddr(outputs_owner, outputs_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(outputs_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_conversion_options_add_bools(SEXP options_value, SEXP name_value, SEXP values_value, SEXP dimensions_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const bool *values_native = read_bool_array(values_value, "values");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(values_value);
    const size_t *dimensions_native = read_size_array(dimensions_value, "dimensions");
    size_t dimension_count_native = 0;
    dimension_count_native = (size_t)Rf_xlength(dimensions_value);
    QraceControlStatus status = qrace_control_conversion_options_add_bools(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_conversion_options_add_floats(SEXP options_value, SEXP name_value, SEXP values_value, SEXP dimensions_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const double *values_native = read_double_array(values_value, "values");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(values_value);
    const size_t *dimensions_native = read_size_array(dimensions_value, "dimensions");
    size_t dimension_count_native = 0;
    dimension_count_native = (size_t)Rf_xlength(dimensions_value);
    QraceControlStatus status = qrace_control_conversion_options_add_floats(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_conversion_options_add_include(SEXP options_value, SEXP name_value, SEXP text_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const char *text_native = read_text_or_null(text_value, "text");
    QraceControlStatus status = qrace_control_conversion_options_add_include(options_native, name_native, text_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_conversion_options_add_integers(SEXP options_value, SEXP name_value, SEXP values_value, SEXP dimensions_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const int64_t *values_native = read_int64_array(values_value, "values");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(values_value);
    const size_t *dimensions_native = read_size_array(dimensions_value, "dimensions");
    size_t dimension_count_native = 0;
    dimension_count_native = (size_t)Rf_xlength(dimensions_value);
    QraceControlStatus status = qrace_control_conversion_options_add_integers(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_conversion_options_new(void) {
    QraceControlConversionOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("QraceControlConversionOptions", free_QraceControlConversionOptions));
    QraceControlStatus status = qrace_control_conversion_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_conversion_options_set_device(SEXP options_value, SEXP device_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    QraceControlDeviceConfig *device_native = read_handle(device_value, "device", "QraceControlDeviceConfig");
    QraceControlStatus status = qrace_control_conversion_options_set_device(options_native, device_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_conversion_options_set_loop_strategy(SEXP options_value, SEXP strategy_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    uint32_t strategy_native = (uint32_t)read_whole(get_only(strategy_value, "strategy"), 0, "strategy", 0, UINT32_MAX);
    QraceControlStatus status = qrace_control_conversion_options_set_loop_strategy(options_native, strategy_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_conversion_options_set_max_operations(SEXP options_value, SEXP max_operations_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    uint64_t max_operations_native = (uint64_t)read_whole(get_only(max_operations_value, "max_operations"), 0, "max_operations", 0, MAX_WHOLE);
    QraceControlStatus status = qrace_control_conversion_options_set_max_operations(options_native, max_operations_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_conversion_options_set_time_step(SEXP options_value, SEXP time_step_value) {
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    double time_step_native = read_number(get_only(time_step_value, "time_step"), 0, "time_step");
    QraceControlStatus status = qrace_control_conversion_options_set_time_step(options_native, time_step_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_convert_to_schedule(SEXP qasm_value, SEXP options_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    QraceControlSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("QraceControlSchedule", free_QraceControlSchedule));
    QraceControlStatus status = qrace_control_convert_to_schedule(qasm_native, options_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_device_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    QraceControlFormat format_native = read_QraceControlFormat(get_only(format_value, "format"), 0, "format");
    QraceControlDeviceConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("QraceControlDeviceConfig", free_QraceControlDeviceConfig));
    QraceControlStatus status = qrace_control_device_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_device_config_to_json(SEXP config_value) {
    QraceControlDeviceConfig *config_native = read_handle(config_value, "config", "QraceControlDeviceConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_device_config_to_json(config_native, &json_native);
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

static SEXP C_qrace_control_get_version(void) {
    char *version_native = NULL;
    SEXP version_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_get_version(&version_native);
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

static SEXP C_qrace_control_hardware_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    QraceControlFormat format_native = read_QraceControlFormat(get_only(format_value, "format"), 0, "format");
    QraceControlHardwareConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("QraceControlHardwareConfig", free_QraceControlHardwareConfig));
    QraceControlStatus status = qrace_control_hardware_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_hardware_config_to_json(SEXP config_value) {
    QraceControlHardwareConfig *config_native = read_handle(config_value, "config", "QraceControlHardwareConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_hardware_config_to_json(config_native, &json_native);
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

static SEXP C_qrace_control_numbers_get(SEXP numbers_value) {
    QraceControlNumbers *numbers_native = read_handle(numbers_value, "numbers", "QraceControlNumbers");
    const uint64_t *values_native = NULL;
    size_t length_native = 0;
    QraceControlStatus status = qrace_control_numbers_get(numbers_native, &values_native, &length_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_uint64_array(values_native, length_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_operation_conditional(SEXP body_value, SEXP labels_value, SEXP operator_value) {
    QraceControlOperation *body_native = read_handle(body_value, "body", "QraceControlOperation");
    const char *const *labels_native = read_text_array(labels_value, "labels");
    size_t label_count_native = 0;
    label_count_native = (size_t)Rf_xlength(labels_value);
    uint32_t operator_native = (uint32_t)read_whole(get_only(operator_value, "operator"), 0, "operator", 0, UINT32_MAX);
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_conditional(body_native, labels_native, label_count_native, operator_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_conditional_reset(SEXP qubit_value, SEXP acq_label_value, SEXP average_segment_repetitions_value) {
    const char *qubit_native = read_text_or_null(qubit_value, "qubit");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_conditional_reset(qubit_native, acq_label_native, average_segment_repetitions_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_drag_pulse(SEXP amplitude_value, SEXP beta_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP sigma_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double beta_native = read_number(get_only(beta_value, "beta"), 0, "beta");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const double *sigma_native = read_double_array(get_only_or_null(sigma_value, "sigma"), "sigma");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_drag_pulse(amplitude_native, beta_native, duration_native, port_native, clock_native, sigma_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_gate(SEXP gate_value, SEXP qubits_value, SEXP overrides_value) {
    QraceControlGate gate_native = read_QraceControlGate(get_only(gate_value, "gate"), 0, "gate");
    const char *const *qubits_native = read_text_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const QraceControlDeviceOverride *overrides_native = read_QraceControlDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_gate(gate_native, qubits_native, qubit_count_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_gauss_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP sigma_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const double *sigma_native = read_double_array(get_only_or_null(sigma_value, "sigma"), "sigma");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_gauss_pulse(amplitude_native, duration_native, port_native, clock_native, sigma_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_idle_pulse(SEXP duration_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_idle_pulse(duration_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_iq_integration(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP weights_a_value, SEXP weights_b_value, SEXP average_segment_repetitions_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const double *duration_native = read_double_array(get_only_or_null(duration_value, "duration"), "duration");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const double *weights_a_native = read_double_array(weights_a_value, "weights_a");
    const double *weights_b_native = read_double_array(weights_b_value, "weights_b");
    size_t weights_count_native = 0;
    weights_count_native = (size_t)Rf_xlength(weights_a_value);
    weights_count_native = share_length(weights_count_native, weights_b_value, "weights_count");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_iq_integration(port_native, clock_native, duration_native, acq_label_native, weights_a_native, weights_b_native, weights_count_native, average_segment_repetitions_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_loop(SEXP body_value, SEXP repetitions_value, SEXP strategy_value) {
    QraceControlOperation *body_native = read_handle(body_value, "body", "QraceControlOperation");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    uint32_t strategy_native = (uint32_t)read_whole(get_only(strategy_value, "strategy"), 0, "strategy", 0, UINT32_MAX);
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_loop(body_native, repetitions_native, strategy_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_marker_pulse(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_marker_pulse(duration_native, port_native, clock_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_measure(SEXP qubits_value, SEXP acq_label_value, SEXP acq_protocol_value, SEXP average_segment_repetitions_value, SEXP feedback_trigger_label_value, SEXP overrides_value) {
    const char *const *qubits_native = read_text_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const char *acq_protocol_native = read_text_or_null(acq_protocol_value, "acq_protocol");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    const char *feedback_trigger_label_native = read_text_or_null(feedback_trigger_label_value, "feedback_trigger_label");
    const QraceControlDeviceOverride *overrides_native = read_QraceControlDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_measure(qubits_native, qubit_count_native, acq_label_native, acq_protocol_native, average_segment_repetitions_native, feedback_trigger_label_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_numerical_pulse(SEXP samples_value, SEXP t_samples_value, SEXP port_value, SEXP clock_value, SEXP amplitude_value, SEXP interpolation_value, SEXP phase_value) {
    const QraceControlComplex *samples_native = read_QraceControlComplex_array(samples_value, "samples");
    const double *t_samples_native = read_double_array(t_samples_value, "t_samples");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(samples_value);
    count_native = share_length(count_native, t_samples_value, "count");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const QraceControlComplex *amplitude_native = read_QraceControlComplex_or_null(amplitude_value, "amplitude");
    uint32_t interpolation_native = (uint32_t)read_whole(get_only(interpolation_value, "interpolation"), 0, "interpolation", 0, UINT32_MAX);
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_numerical_pulse(samples_native, t_samples_native, count_native, port_native, clock_native, amplitude_native, interpolation_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_ramp_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_ramp_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_read_clock_phase(SEXP clock_value, SEXP reading_value) {
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *reading_native = read_text_or_null(reading_value, "reading");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_read_clock_phase(clock_native, reading_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_reset_clock_phase(SEXP clock_value) {
    const char *clock_native = read_text_or_null(clock_value, "clock");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_reset_clock_phase(clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_rxy(SEXP theta_value, SEXP phi_value, SEXP qubit_value, SEXP overrides_value) {
    double theta_native = read_number(get_only(theta_value, "theta"), 0, "theta");
    double phi_native = read_number(get_only(phi_value, "phi"), 0, "phi");
    const char *qubit_native = read_text_or_null(qubit_value, "qubit");
    const QraceControlDeviceOverride *overrides_native = read_QraceControlDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_rxy(theta_native, phi_native, qubit_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_rz(SEXP theta_value, SEXP qubit_value, SEXP overrides_value) {
    double theta_native = read_number(get_only(theta_value, "theta"), 0, "theta");
    const char *qubit_native = read_text_or_null(qubit_value, "qubit");
    const QraceControlDeviceOverride *overrides_native = read_QraceControlDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_rz(theta_native, qubit_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_schedule(SEXP schedule_value) {
    QraceControlSchedule *schedule_native = read_handle(schedule_value, "schedule", "QraceControlSchedule");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_schedule(schedule_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_set_clock_frequency(SEXP clock_value, SEXP frequency_value) {
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const double *frequency_native = read_double_array(get_only_or_null(frequency_value, "frequency"), "frequency");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_set_clock_frequency(clock_native, frequency_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_set_clock_phase(SEXP phase_value, SEXP clock_value) {
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_set_clock_phase(phase_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_set_clock_phase_by_readings(SEXP phase_value, SEXP clock_value, SEXP names_value, SEXP factors_value) {
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *const *names_native = read_text_array(names_value, "names");
    const double *factors_native = read_double_array(factors_value, "factors");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(names_value);
    count_native = share_length(count_native, factors_value, "count");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_set_clock_phase_by_readings(phase_native, clock_native, names_native, factors_native, count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_shift_clock_phase(SEXP phase_shift_value, SEXP clock_value) {
    double phase_shift_native = read_number(get_only(phase_shift_value, "phase_shift"), 0, "phase_shift");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_shift_clock_phase(phase_shift_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_shift_clock_phase_by_readings(SEXP phase_shift_value, SEXP clock_value, SEXP names_value, SEXP factors_value) {
    double phase_shift_native = read_number(get_only(phase_shift_value, "phase_shift"), 0, "phase_shift");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *const *names_native = read_text_array(names_value, "names");
    const double *factors_native = read_double_array(factors_value, "factors");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(names_value);
    count_native = share_length(count_native, factors_value, "count");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_shift_clock_phase_by_readings(phase_shift_native, clock_native, names_native, factors_native, count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_soft_square_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_soft_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_square_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP phase_value) {
    QraceControlComplex amplitude_native = read_QraceControlComplex(amplitude_value, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_stepped(SEXP operation_value, SEXP step_value) {
    QraceControlOperation *operation_native = read_handle(operation_value, "operation", "QraceControlOperation");
    double step_native = read_number(get_only(step_value, "step"), 0, "step");
    QraceControlOperation *stepped_native = NULL;
    SEXP stepped_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_stepped(operation_native, step_native, &stepped_native);
    R_SetExternalPtrAddr(stepped_owner, stepped_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(stepped_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_stretch_delay(SEXP duration_value, SEXP names_value, SEXP factors_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *const *names_native = read_text_array(names_value, "names");
    const double *factors_native = read_double_array(factors_value, "factors");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(names_value);
    count_native = share_length(count_native, factors_value, "count");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_stretch_delay(duration_native, names_native, factors_native, count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_synchronize(void) {
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_synchronize(&operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_thresholded_iq_integration(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP acq_rotation_value, SEXP acq_threshold_value, SEXP average_segment_repetitions_value, SEXP feedback_trigger_label_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    double acq_rotation_native = read_number(get_only(acq_rotation_value, "acq_rotation"), 0, "acq_rotation");
    double acq_threshold_native = read_number(get_only(acq_threshold_value, "acq_threshold"), 0, "acq_threshold");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    const char *feedback_trigger_label_native = read_text_or_null(feedback_trigger_label_value, "feedback_trigger_label");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_thresholded_iq_integration(port_native, clock_native, duration_native, acq_label_native, acq_rotation_native, acq_threshold_native, average_segment_repetitions_native, feedback_trigger_label_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_thresholded_trigger_count(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP threshold_value, SEXP feedback_trigger_condition_value, SEXP acq_label_value, SEXP average_segment_repetitions_value, SEXP feedback_trigger_label_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    uint32_t threshold_native = (uint32_t)read_whole(get_only(threshold_value, "threshold"), 0, "threshold", 0, UINT32_MAX);
    uint32_t feedback_trigger_condition_native = (uint32_t)read_whole(get_only(feedback_trigger_condition_value, "feedback_trigger_condition"), 0, "feedback_trigger_condition", 0, UINT32_MAX);
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    const char *feedback_trigger_label_native = read_text_or_null(feedback_trigger_label_value, "feedback_trigger_label");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_thresholded_trigger_count(port_native, clock_native, duration_native, threshold_native, feedback_trigger_condition_native, acq_label_native, average_segment_repetitions_native, feedback_trigger_label_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_timestamp(SEXP port_value, SEXP clock_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_timestamp(port_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_timetag(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP acq_label_value, SEXP average_segment_repetitions_value, SEXP time_source_value, SEXP time_ref_value, SEXP time_ref_port_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    uint32_t time_source_native = (uint32_t)read_whole(get_only(time_source_value, "time_source"), 0, "time_source", 0, UINT32_MAX);
    uint32_t time_ref_native = (uint32_t)read_whole(get_only(time_ref_value, "time_ref"), 0, "time_ref", 0, UINT32_MAX);
    const char *time_ref_port_native = read_text_or_null(time_ref_port_value, "time_ref_port");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_timetag(duration_native, port_native, clock_native, acq_label_native, average_segment_repetitions_native, time_source_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_timetag_trace(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP acq_label_value, SEXP time_ref_value, SEXP time_ref_port_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    uint32_t time_ref_native = (uint32_t)read_whole(get_only(time_ref_value, "time_ref"), 0, "time_ref", 0, UINT32_MAX);
    const char *time_ref_port_native = read_text_or_null(time_ref_port_value, "time_ref_port");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_timetag_trace(duration_native, port_native, clock_native, acq_label_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_trace(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP acq_label_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_trace(duration_native, port_native, clock_native, acq_label_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_trigger_count(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP average_segment_repetitions_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_trigger_count(port_native, clock_native, duration_native, acq_label_native, average_segment_repetitions_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_trigger_count_distribution(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_trigger_count_distribution(port_native, clock_native, duration_native, acq_label_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_operation_voltage_offset(SEXP offset_path_i_value, SEXP offset_path_q_value, SEXP port_value, SEXP clock_value) {
    double offset_path_i_native = read_number(get_only(offset_path_i_value, "offset_path_i"), 0, "offset_path_i");
    double offset_path_q_native = read_number(get_only(offset_path_q_value, "offset_path_q"), 0, "offset_path_q");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    QraceControlOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("QraceControlOperation", free_QraceControlOperation));
    QraceControlStatus status = qrace_control_operation_voltage_offset(offset_path_i_native, offset_path_q_native, port_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_outputs_get(SEXP outputs_value, SEXP index_value) {
    QraceControlOutputs *outputs_native = read_handle(outputs_value, "outputs", "QraceControlOutputs");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceControlOutput output_native;
    memset(&output_native, 0, sizeof(output_native));
    QraceControlStatus status = qrace_control_outputs_get(outputs_native, index_native, &output_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlOutput(&output_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_outputs_get_count(SEXP outputs_value) {
    QraceControlOutputs *outputs_native = read_handle(outputs_value, "outputs", "QraceControlOutputs");
    size_t count_native = 0;
    QraceControlStatus status = qrace_control_outputs_get_count(outputs_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_qasm_inspect(SEXP qasm_value, SEXP options_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    QraceControlConversionOptions *options_native = read_handle(options_value, "options", "QraceControlConversionOptions");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_qasm_inspect(qasm_native, options_native, &json_native);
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

static SEXP C_qrace_control_qasm_parse(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_qasm_parse(qasm_native, &json_native);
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

static SEXP C_qrace_control_qblox_arm(SEXP cluster_value, SEXP instructions_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceControlClusterInstructions");
    QraceControlStatus status = qrace_control_qblox_arm(cluster_native, instructions_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_arm_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlStatus status = qrace_control_qblox_arm_sequencer(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_check_error_queue(SEXP cluster_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlStatus status = qrace_control_qblox_check_error_queue(cluster_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_compile(SEXP schedule_value, SEXP hardware_value) {
    QraceControlTimedSchedule *schedule_native = read_handle(schedule_value, "schedule", "QraceControlTimedSchedule");
    QraceControlHardwareConfig *hardware_native = read_handle(hardware_value, "hardware", "QraceControlHardwareConfig");
    QraceControlCompiledInstructions *compiled_native = NULL;
    SEXP compiled_owner = PROTECT(make_owner("QraceControlCompiledInstructions", free_QraceControlCompiledInstructions));
    QraceControlStatus status = qrace_control_qblox_compile(schedule_native, hardware_native, &compiled_native);
    R_SetExternalPtrAddr(compiled_owner, compiled_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(compiled_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_connect(SEXP address_value, SEXP timeout_ms_value) {
    const char *address_native = read_text_or_null(address_value, "address");
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    QraceControlQbloxCluster *cluster_native = NULL;
    SEXP cluster_owner = PROTECT(make_owner("QraceControlQbloxCluster", free_QraceControlQbloxCluster));
    QraceControlStatus status = qrace_control_qblox_connect(address_native, timeout_ms_native, &cluster_native);
    R_SetExternalPtrAddr(cluster_owner, cluster_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(cluster_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_delete_acquisition_data(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlStatus status = qrace_control_qblox_delete_acquisition_data(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_get_acquisition_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlChannels *channels_native = NULL;
    SEXP channels_owner = PROTECT(make_owner("QraceControlChannels", free_QraceControlChannels));
    QraceControlStatus status = qrace_control_qblox_get_acquisition_channel_map(cluster_native, slot_native, sequencer_native, &channels_native);
    R_SetExternalPtrAddr(channels_owner, channels_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(channels_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_get_acquisitions(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlAcquisitions *acquisitions_native = NULL;
    SEXP acquisitions_owner = PROTECT(make_owner("QraceControlAcquisitions", free_QraceControlAcquisitions));
    QraceControlStatus status = qrace_control_qblox_get_acquisitions(cluster_native, slot_native, sequencer_native, &acquisitions_native);
    R_SetExternalPtrAddr(acquisitions_owner, acquisitions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(acquisitions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_get_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlChannels *channels_native = NULL;
    SEXP channels_owner = PROTECT(make_owner("QraceControlChannels", free_QraceControlChannels));
    QraceControlStatus status = qrace_control_qblox_get_channel_map(cluster_native, slot_native, sequencer_native, &channels_native);
    R_SetExternalPtrAddr(channels_owner, channels_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(channels_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_get_identity(SEXP cluster_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlIdentity identity_native;
    memset(&identity_native, 0, sizeof(identity_native));
    QraceControlStatus status = qrace_control_qblox_get_identity(cluster_native, &identity_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlIdentity(&identity_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_qblox_get_io_channel_config(SEXP cluster_value, SEXP slot_value, SEXP channel_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t channel_native = (uint32_t)read_whole(get_only(channel_value, "channel"), 0, "channel", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_qblox_get_io_channel_config(cluster_native, slot_native, channel_native, &json_native);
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

static SEXP C_qrace_control_qblox_get_io_channel_scope_data(SEXP cluster_value, SEXP slot_value, SEXP channel_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t channel_native = (uint32_t)read_whole(get_only(channel_value, "channel"), 0, "channel", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_qblox_get_io_channel_scope_data(cluster_native, slot_native, channel_native, &json_native);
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

static SEXP C_qrace_control_qblox_get_module(SEXP cluster_value, SEXP index_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceControlModule module_native;
    memset(&module_native, 0, sizeof(module_native));
    QraceControlStatus status = qrace_control_qblox_get_module(cluster_native, index_native, &module_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlModule(&module_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_qblox_get_module_count(SEXP cluster_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    size_t count_native = 0;
    QraceControlStatus status = qrace_control_qblox_get_module_count(cluster_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_qblox_get_module_parameter(SEXP cluster_value, SEXP slot_value, SEXP parameter_value, SEXP index_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    QraceControlModuleParameter parameter_native = read_QraceControlModuleParameter(get_only(parameter_value, "parameter"), 0, "parameter");
    uint32_t index_native = (uint32_t)read_whole(get_only(index_value, "index"), 0, "index", 0, UINT32_MAX);
    double value_native = 0;
    QraceControlStatus status = qrace_control_qblox_get_module_parameter(cluster_native, slot_native, parameter_native, index_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_qblox_get_results(SEXP cluster_value, SEXP instructions_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceControlClusterInstructions");
    QraceControlResults *results_native = NULL;
    SEXP results_owner = PROTECT(make_owner("QraceControlResults", free_QraceControlResults));
    QraceControlStatus status = qrace_control_qblox_get_results(cluster_native, instructions_native, &results_native);
    R_SetExternalPtrAddr(results_owner, results_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(results_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_get_run_control(SEXP cluster_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlRunControl *control_native = NULL;
    SEXP control_owner = PROTECT(make_owner("QraceControlRunControl", free_QraceControlRunControl));
    QraceControlStatus status = qrace_control_qblox_get_run_control(cluster_native, &control_native);
    R_SetExternalPtrAddr(control_owner, control_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(control_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_get_scope_config(SEXP cluster_value, SEXP slot_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_qblox_get_scope_config(cluster_native, slot_native, &json_native);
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

static SEXP C_qrace_control_qblox_get_sequencer_config(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_qblox_get_sequencer_config(cluster_native, slot_native, sequencer_native, &json_native);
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

static SEXP C_qrace_control_qblox_get_sequencer_status(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlSequencerReport *report_native = NULL;
    SEXP report_owner = PROTECT(make_owner("QraceControlSequencerReport", free_QraceControlSequencerReport));
    QraceControlStatus status = qrace_control_qblox_get_sequencer_status(cluster_native, slot_native, sequencer_native, &report_native);
    R_SetExternalPtrAddr(report_owner, report_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(report_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_join_bits(SEXP results_value, SEXP register_value) {
    const QraceControlAcquisitionResult *results_native = read_QraceControlAcquisitionResult_array(results_value, "results");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(results_value);
    const char *register_native = read_text_or_null(register_value, "register");
    QraceControlNumbers *numbers_native = NULL;
    SEXP numbers_owner = PROTECT(make_owner("QraceControlNumbers", free_QraceControlNumbers));
    QraceControlStatus status = qrace_control_qblox_join_bits(results_native, count_native, register_native, &numbers_native);
    R_SetExternalPtrAddr(numbers_owner, numbers_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(numbers_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_qblox_prepare(SEXP cluster_value, SEXP instructions_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceControlClusterInstructions");
    QraceControlStatus status = qrace_control_qblox_prepare(cluster_native, instructions_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_set_acquisition_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP map_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const QraceControlChannelMap *map_native = read_QraceControlChannelMap_or_null(map_value, "map");
    QraceControlStatus status = qrace_control_qblox_set_acquisition_channel_map(cluster_native, slot_native, sequencer_native, map_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_set_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP map_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const QraceControlChannelMap *map_native = read_QraceControlChannelMap_or_null(map_value, "map");
    QraceControlStatus status = qrace_control_qblox_set_channel_map(cluster_native, slot_native, sequencer_native, map_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_set_module_parameter(SEXP cluster_value, SEXP slot_value, SEXP parameter_value, SEXP index_value, SEXP value_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    QraceControlModuleParameter parameter_native = read_QraceControlModuleParameter(get_only(parameter_value, "parameter"), 0, "parameter");
    uint32_t index_native = (uint32_t)read_whole(get_only(index_value, "index"), 0, "index", 0, UINT32_MAX);
    double value_native = read_number(get_only(value_value, "value"), 0, "value");
    QraceControlStatus status = qrace_control_qblox_set_module_parameter(cluster_native, slot_native, parameter_native, index_native, value_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_set_reference_source(SEXP cluster_value, SEXP is_internal_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    bool is_internal_native = read_flag(get_only(is_internal_value, "is_internal"), 0, "is_internal");
    QraceControlStatus status = qrace_control_qblox_set_reference_source(cluster_native, is_internal_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_start(SEXP cluster_value, SEXP instructions_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceControlClusterInstructions");
    QraceControlStatus status = qrace_control_qblox_start(cluster_native, instructions_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_start_all_sequencers(SEXP cluster_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlStatus status = qrace_control_qblox_start_all_sequencers(cluster_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_start_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlStatus status = qrace_control_qblox_start_sequencer(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_stop_all_sequencers(SEXP cluster_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlStatus status = qrace_control_qblox_stop_all_sequencers(cluster_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_stop_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlStatus status = qrace_control_qblox_stop_sequencer(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_store_scope_acquisition(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP name_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const char *name_native = read_text_or_null(name_value, "name");
    QraceControlStatus status = qrace_control_qblox_store_scope_acquisition(cluster_native, slot_native, sequencer_native, name_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_update_io_channel_config(SEXP cluster_value, SEXP slot_value, SEXP channel_value, SEXP changes_json_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t channel_native = (uint32_t)read_whole(get_only(channel_value, "channel"), 0, "channel", 0, UINT32_MAX);
    const char *changes_json_native = read_text_or_null(changes_json_value, "changes_json");
    QraceControlStatus status = qrace_control_qblox_update_io_channel_config(cluster_native, slot_native, channel_native, changes_json_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_update_scope_config(SEXP cluster_value, SEXP slot_value, SEXP changes_json_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    const char *changes_json_native = read_text_or_null(changes_json_value, "changes_json");
    QraceControlStatus status = qrace_control_qblox_update_scope_config(cluster_native, slot_native, changes_json_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_update_sequencer_config(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP changes_json_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const char *changes_json_native = read_text_or_null(changes_json_value, "changes_json");
    QraceControlStatus status = qrace_control_qblox_update_sequencer_config(cluster_native, slot_native, sequencer_native, changes_json_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_upload_sequence(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP sequence_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    QraceControlSequence *sequence_native = read_handle(sequence_value, "sequence", "QraceControlSequence");
    QraceControlStatus status = qrace_control_qblox_upload_sequence(cluster_native, slot_native, sequencer_native, sequence_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_wait_done(SEXP cluster_value, SEXP instructions_value, SEXP timeout_ms_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    QraceControlClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "QraceControlClusterInstructions");
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    QraceControlStatus status = qrace_control_qblox_wait_done(cluster_native, instructions_native, timeout_ms_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_qblox_wait_for_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP timeout_ms_value) {
    QraceControlQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "QraceControlQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    QraceControlSequencerReport *report_native = NULL;
    SEXP report_owner = PROTECT(make_owner("QraceControlSequencerReport", free_QraceControlSequencerReport));
    QraceControlStatus status = qrace_control_qblox_wait_for_sequencer(cluster_native, slot_native, sequencer_native, timeout_ms_native, &report_native);
    R_SetExternalPtrAddr(report_owner, report_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(report_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_ramp_control_is_ramping(SEXP control_value) {
    QraceControlRampControl *control_native = read_handle(control_value, "control", "QraceControlRampControl");
    bool is_ramping_native = 0;
    QraceControlStatus status = qrace_control_ramp_control_is_ramping(control_native, &is_ramping_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarLogical(is_ramping_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_ramp_control_stop(SEXP control_value) {
    QraceControlRampControl *control_native = read_handle(control_value, "control", "QraceControlRampControl");
    QraceControlStatus status = qrace_control_ramp_control_stop(control_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_results_get(SEXP results_value, SEXP index_value) {
    QraceControlResults *results_native = read_handle(results_value, "results", "QraceControlResults");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    QraceControlAcquisitionResult result_native;
    memset(&result_native, 0, sizeof(result_native));
    QraceControlStatus status = qrace_control_results_get(results_native, index_native, &result_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlAcquisitionResult(&result_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_results_get_count(SEXP results_value) {
    QraceControlResults *results_native = read_handle(results_value, "results", "QraceControlResults");
    size_t count_native = 0;
    QraceControlStatus status = qrace_control_results_get_count(results_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_run_control_stop(SEXP control_value) {
    QraceControlRunControl *control_native = read_handle(control_value, "control", "QraceControlRunControl");
    QraceControlStatus status = qrace_control_run_control_stop(control_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_schedule_builder_add(SEXP builder_value, SEXP operation_value, SEXP placement_value, SEXP constraints_value) {
    QraceControlScheduleBuilder *builder_native = read_handle(builder_value, "builder", "QraceControlScheduleBuilder");
    QraceControlOperation *operation_native = read_handle(operation_value, "operation", "QraceControlOperation");
    const QraceControlPlacement *placement_native = read_QraceControlPlacement_or_null(placement_value, "placement");
    const QraceControlTimingConstraint *constraints_native = read_QraceControlTimingConstraint_array(constraints_value, "constraints");
    size_t constraint_count_native = 0;
    constraint_count_native = (size_t)Rf_xlength(constraints_value);
    QraceControlStatus status = qrace_control_schedule_builder_add(builder_native, operation_native, placement_native, constraints_native, constraint_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_schedule_builder_build(SEXP builder_value) {
    QraceControlScheduleBuilder *builder_native = read_handle(builder_value, "builder", "QraceControlScheduleBuilder");
    QraceControlSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("QraceControlSchedule", free_QraceControlSchedule));
    QraceControlStatus status = qrace_control_schedule_builder_build(builder_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_schedule_builder_new(SEXP name_value, SEXP repetitions_value) {
    const char *name_native = read_text_or_null(name_value, "name");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    QraceControlScheduleBuilder *builder_native = NULL;
    SEXP builder_owner = PROTECT(make_owner("QraceControlScheduleBuilder", free_QraceControlScheduleBuilder));
    QraceControlStatus status = qrace_control_schedule_builder_new(name_native, repetitions_native, &builder_native);
    R_SetExternalPtrAddr(builder_owner, builder_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(builder_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_schedule_builder_set_clock(SEXP builder_value, SEXP clock_value, SEXP frequency_value) {
    QraceControlScheduleBuilder *builder_native = read_handle(builder_value, "builder", "QraceControlScheduleBuilder");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double frequency_native = read_number(get_only(frequency_value, "frequency"), 0, "frequency");
    QraceControlStatus status = qrace_control_schedule_builder_set_clock(builder_native, clock_native, frequency_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_schedule_builder_set_duration(SEXP builder_value, SEXP duration_value) {
    QraceControlScheduleBuilder *builder_native = read_handle(builder_value, "builder", "QraceControlScheduleBuilder");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    QraceControlStatus status = qrace_control_schedule_builder_set_duration(builder_native, duration_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_schedule_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    QraceControlFormat format_native = read_QraceControlFormat(get_only(format_value, "format"), 0, "format");
    QraceControlSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("QraceControlSchedule", free_QraceControlSchedule));
    QraceControlStatus status = qrace_control_schedule_read(text_native, format_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_schedule_to_json(SEXP schedule_value) {
    QraceControlSchedule *schedule_native = read_handle(schedule_value, "schedule", "QraceControlSchedule");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_schedule_to_json(schedule_native, &json_native);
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

static SEXP C_qrace_control_schedule_with_repetitions(SEXP schedule_value, SEXP repetitions_value) {
    QraceControlSchedule *schedule_native = read_handle(schedule_value, "schedule", "QraceControlSchedule");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    QraceControlSchedule *repeated_native = NULL;
    SEXP repeated_owner = PROTECT(make_owner("QraceControlSchedule", free_QraceControlSchedule));
    QraceControlStatus status = qrace_control_schedule_with_repetitions(schedule_native, repetitions_native, &repeated_native);
    R_SetExternalPtrAddr(repeated_owner, repeated_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(repeated_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_sequence_new(SEXP program_value, SEXP waveforms_value, SEXP weights_value, SEXP acquisitions_value) {
    const char *program_native = read_text_or_null(program_value, "program");
    const QraceControlWaveform *waveforms_native = read_QraceControlWaveform_array(waveforms_value, "waveforms");
    size_t waveform_count_native = 0;
    waveform_count_native = (size_t)Rf_xlength(waveforms_value);
    const QraceControlWaveform *weights_native = read_QraceControlWaveform_array(weights_value, "weights");
    size_t weight_count_native = 0;
    weight_count_native = (size_t)Rf_xlength(weights_value);
    const QraceControlAcquisitionSpec *acquisitions_native = read_QraceControlAcquisitionSpec_array(acquisitions_value, "acquisitions");
    size_t acquisition_count_native = 0;
    acquisition_count_native = (size_t)Rf_xlength(acquisitions_value);
    QraceControlSequence *sequence_native = NULL;
    SEXP sequence_owner = PROTECT(make_owner("QraceControlSequence", free_QraceControlSequence));
    QraceControlStatus status = qrace_control_sequence_new(program_native, waveforms_native, waveform_count_native, weights_native, weight_count_native, acquisitions_native, acquisition_count_native, &sequence_native);
    R_SetExternalPtrAddr(sequence_owner, sequence_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(sequence_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_sequence_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    QraceControlFormat format_native = read_QraceControlFormat(get_only(format_value, "format"), 0, "format");
    QraceControlSequence *sequence_native = NULL;
    SEXP sequence_owner = PROTECT(make_owner("QraceControlSequence", free_QraceControlSequence));
    QraceControlStatus status = qrace_control_sequence_read(text_native, format_native, &sequence_native);
    R_SetExternalPtrAddr(sequence_owner, sequence_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(sequence_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_sequencer_report_get(SEXP report_value) {
    QraceControlSequencerReport *report_native = read_handle(report_value, "report", "QraceControlSequencerReport");
    QraceControlSequencerStatus status_native;
    memset(&status_native, 0, sizeof(status_native));
    QraceControlStatus status = qrace_control_sequencer_report_get(report_native, &status_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlSequencerStatus(&status_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_add_couplers(SEXP rack_value, SEXP spi_config_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    const char *spi_config_native = read_text_or_null(spi_config_value, "spi_config");
    QraceControlStatus status = qrace_control_spi_rack_add_couplers(rack_native, spi_config_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_add_spi_module(SEXP rack_value, SEXP address_value, SEXP module_type_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t address_native = (uint8_t)read_whole(get_only(address_value, "address"), 0, "address", 0, UINT8_MAX);
    QraceControlSpiModuleType module_type_native = read_QraceControlSpiModuleType(get_only(module_type_value, "module_type"), 0, "module_type");
    QraceControlStatus status = qrace_control_spi_rack_add_spi_module(rack_native, address_native, module_type_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_clear_ramp(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    QraceControlStatus status = qrace_control_spi_rack_clear_ramp(rack_native, module_native, dac_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_connect(SEXP port_value, SEXP timeout_ms_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    QraceControlSpiRack *rack_native = NULL;
    SEXP rack_owner = PROTECT(make_owner("QraceControlSpiRack", free_QraceControlSpiRack));
    QraceControlStatus status = qrace_control_spi_rack_connect(port_native, timeout_ms_native, &rack_native);
    R_SetExternalPtrAddr(rack_owner, rack_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(rack_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_battery_voltages(SEXP rack_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    double positive_native = 0;
    double negative_native = 0;
    QraceControlStatus status = qrace_control_spi_rack_get_battery_voltages(rack_native, &positive_native, &negative_native);
    if (status != 0) {
        return make_failure(status);
    }
    const char *names[] = {"positive", "negative", ""};
    SEXP result = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(result, 0, Rf_ScalarReal(positive_native));
    SET_VECTOR_ELT(result, 1, Rf_ScalarReal(negative_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_coupler_current(SEXP rack_value, SEXP coupler_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    const char *coupler_native = read_text_or_null(coupler_value, "coupler");
    double current_native = 0;
    QraceControlStatus status = qrace_control_spi_rack_get_coupler_current(rack_native, coupler_native, &current_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(current_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_current(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double current_native = 0;
    QraceControlStatus status = qrace_control_spi_rack_get_current(rack_native, module_native, dac_native, &current_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(current_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_firmware_version(SEXP rack_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    char *text_native = NULL;
    SEXP text_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_spi_rack_get_firmware_version(rack_native, &text_native);
    R_SetExternalPtrAddr(text_owner, text_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(text_native));
    free_text(text_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_modules(SEXP rack_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    QraceControlSpiModules modules_native;
    memset(&modules_native, 0, sizeof(modules_native));
    QraceControlStatus status = qrace_control_spi_rack_get_modules(rack_native, &modules_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_QraceControlSpiModules(&modules_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_ramp(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double rate_native = 0;
    double max_step_native = 0;
    QraceControlStatus status = qrace_control_spi_rack_get_ramp(rack_native, module_native, dac_native, &rate_native, &max_step_native);
    if (status != 0) {
        return make_failure(status);
    }
    const char *names[] = {"rate", "max_step", ""};
    SEXP result = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(result, 0, Rf_ScalarReal(rate_native));
    SET_VECTOR_ELT(result, 1, Rf_ScalarReal(max_step_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_ramp_control(SEXP rack_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    QraceControlRampControl *control_native = NULL;
    SEXP control_owner = PROTECT(make_owner("QraceControlRampControl", free_QraceControlRampControl));
    QraceControlStatus status = qrace_control_spi_rack_get_ramp_control(rack_native, &control_native);
    R_SetExternalPtrAddr(control_owner, control_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(control_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_span(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    QraceControlSpan span_native = (QraceControlSpan)0;
    QraceControlStatus status = qrace_control_spi_rack_get_span(rack_native, module_native, dac_native, &span_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(get_QraceControlSpan_name(span_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_stepsize(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double stepsize_native = 0;
    QraceControlStatus status = qrace_control_spi_rack_get_stepsize(rack_native, module_native, dac_native, &stepsize_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(stepsize_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_temperature(SEXP rack_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    double temperature_native = 0;
    QraceControlStatus status = qrace_control_spi_rack_get_temperature(rack_native, &temperature_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(temperature_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_get_voltage(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double voltage_native = 0;
    QraceControlStatus status = qrace_control_spi_rack_get_voltage(rack_native, module_native, dac_native, &voltage_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(voltage_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_qrace_control_spi_rack_set_coupler_current(SEXP rack_value, SEXP coupler_value, SEXP current_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    const char *coupler_native = read_text_or_null(coupler_value, "coupler");
    double current_native = read_number(get_only(current_value, "current"), 0, "current");
    QraceControlStatus status = qrace_control_spi_rack_set_coupler_current(rack_native, coupler_native, current_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_set_current(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP current_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double current_native = read_number(get_only(current_value, "current"), 0, "current");
    QraceControlStatus status = qrace_control_spi_rack_set_current(rack_native, module_native, dac_native, current_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_set_dacs_zero(SEXP rack_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    QraceControlStatus status = qrace_control_spi_rack_set_dacs_zero(rack_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_set_ramp(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP rate_value, SEXP max_step_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double rate_native = read_number(get_only(rate_value, "rate"), 0, "rate");
    double max_step_native = read_number(get_only(max_step_value, "max_step"), 0, "max_step");
    QraceControlStatus status = qrace_control_spi_rack_set_ramp(rack_native, module_native, dac_native, rate_native, max_step_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_set_span(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP span_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    QraceControlSpan span_native = read_QraceControlSpan(get_only(span_value, "span"), 0, "span");
    QraceControlStatus status = qrace_control_spi_rack_set_span(rack_native, module_native, dac_native, span_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_spi_rack_set_voltage(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP voltage_value) {
    QraceControlSpiRack *rack_native = read_handle(rack_value, "rack", "QraceControlSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double voltage_native = read_number(get_only(voltage_value, "voltage"), 0, "voltage");
    QraceControlStatus status = qrace_control_spi_rack_set_voltage(rack_native, module_native, dac_native, voltage_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_qrace_control_timed_schedule_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    QraceControlFormat format_native = read_QraceControlFormat(get_only(format_value, "format"), 0, "format");
    QraceControlTimedSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("QraceControlTimedSchedule", free_QraceControlTimedSchedule));
    QraceControlStatus status = qrace_control_timed_schedule_read(text_native, format_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_qrace_control_timed_schedule_to_json(SEXP schedule_value) {
    QraceControlTimedSchedule *schedule_native = read_handle(schedule_value, "schedule", "QraceControlTimedSchedule");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    QraceControlStatus status = qrace_control_timed_schedule_to_json(schedule_native, &json_native);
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

const R_CallMethodDef qrace_control_functions[] = {
    {"C_qrace_control_acquisitions_free", (DL_FUNC)&C_qrace_control_acquisitions_free, 1},
    {"C_qrace_control_channels_free", (DL_FUNC)&C_qrace_control_channels_free, 1},
    {"C_qrace_control_cluster_instructions_free", (DL_FUNC)&C_qrace_control_cluster_instructions_free, 1},
    {"C_qrace_control_compiled_instructions_free", (DL_FUNC)&C_qrace_control_compiled_instructions_free, 1},
    {"C_qrace_control_conversion_options_free", (DL_FUNC)&C_qrace_control_conversion_options_free, 1},
    {"C_qrace_control_device_config_free", (DL_FUNC)&C_qrace_control_device_config_free, 1},
    {"C_qrace_control_hardware_config_free", (DL_FUNC)&C_qrace_control_hardware_config_free, 1},
    {"C_qrace_control_numbers_free", (DL_FUNC)&C_qrace_control_numbers_free, 1},
    {"C_qrace_control_operation_free", (DL_FUNC)&C_qrace_control_operation_free, 1},
    {"C_qrace_control_outputs_free", (DL_FUNC)&C_qrace_control_outputs_free, 1},
    {"C_qrace_control_qblox_close", (DL_FUNC)&C_qrace_control_qblox_close, 1},
    {"C_qrace_control_ramp_control_free", (DL_FUNC)&C_qrace_control_ramp_control_free, 1},
    {"C_qrace_control_results_free", (DL_FUNC)&C_qrace_control_results_free, 1},
    {"C_qrace_control_run_control_free", (DL_FUNC)&C_qrace_control_run_control_free, 1},
    {"C_qrace_control_schedule_free", (DL_FUNC)&C_qrace_control_schedule_free, 1},
    {"C_qrace_control_schedule_builder_free", (DL_FUNC)&C_qrace_control_schedule_builder_free, 1},
    {"C_qrace_control_sequence_free", (DL_FUNC)&C_qrace_control_sequence_free, 1},
    {"C_qrace_control_sequencer_report_free", (DL_FUNC)&C_qrace_control_sequencer_report_free, 1},
    {"C_qrace_control_spi_rack_close", (DL_FUNC)&C_qrace_control_spi_rack_close, 1},
    {"C_qrace_control_timed_schedule_free", (DL_FUNC)&C_qrace_control_timed_schedule_free, 1},
    {"C_qrace_control_acquisitions_get", (DL_FUNC)&C_qrace_control_acquisitions_get, 2},
    {"C_qrace_control_acquisitions_get_count", (DL_FUNC)&C_qrace_control_acquisitions_get_count, 1},
    {"C_qrace_control_channels_get", (DL_FUNC)&C_qrace_control_channels_get, 1},
    {"C_qrace_control_cluster_instructions_read", (DL_FUNC)&C_qrace_control_cluster_instructions_read, 2},
    {"C_qrace_control_cluster_instructions_to_json", (DL_FUNC)&C_qrace_control_cluster_instructions_to_json, 1},
    {"C_qrace_control_compile", (DL_FUNC)&C_qrace_control_compile, 5},
    {"C_qrace_control_compile_to_device", (DL_FUNC)&C_qrace_control_compile_to_device, 2},
    {"C_qrace_control_compiled_instructions_get_cluster", (DL_FUNC)&C_qrace_control_compiled_instructions_get_cluster, 2},
    {"C_qrace_control_compiled_instructions_get_generic", (DL_FUNC)&C_qrace_control_compiled_instructions_get_generic, 2},
    {"C_qrace_control_compiled_instructions_get_generic_count", (DL_FUNC)&C_qrace_control_compiled_instructions_get_generic_count, 1},
    {"C_qrace_control_compiled_instructions_get_name", (DL_FUNC)&C_qrace_control_compiled_instructions_get_name, 2},
    {"C_qrace_control_compiled_instructions_get_name_count", (DL_FUNC)&C_qrace_control_compiled_instructions_get_name_count, 1},
    {"C_qrace_control_compiled_instructions_to_json", (DL_FUNC)&C_qrace_control_compiled_instructions_to_json, 1},
    {"C_qrace_control_compute_outputs", (DL_FUNC)&C_qrace_control_compute_outputs, 4},
    {"C_qrace_control_conversion_options_add_bools", (DL_FUNC)&C_qrace_control_conversion_options_add_bools, 4},
    {"C_qrace_control_conversion_options_add_floats", (DL_FUNC)&C_qrace_control_conversion_options_add_floats, 4},
    {"C_qrace_control_conversion_options_add_include", (DL_FUNC)&C_qrace_control_conversion_options_add_include, 3},
    {"C_qrace_control_conversion_options_add_integers", (DL_FUNC)&C_qrace_control_conversion_options_add_integers, 4},
    {"C_qrace_control_conversion_options_new", (DL_FUNC)&C_qrace_control_conversion_options_new, 0},
    {"C_qrace_control_conversion_options_set_device", (DL_FUNC)&C_qrace_control_conversion_options_set_device, 2},
    {"C_qrace_control_conversion_options_set_loop_strategy", (DL_FUNC)&C_qrace_control_conversion_options_set_loop_strategy, 2},
    {"C_qrace_control_conversion_options_set_max_operations", (DL_FUNC)&C_qrace_control_conversion_options_set_max_operations, 2},
    {"C_qrace_control_conversion_options_set_time_step", (DL_FUNC)&C_qrace_control_conversion_options_set_time_step, 2},
    {"C_qrace_control_convert_to_schedule", (DL_FUNC)&C_qrace_control_convert_to_schedule, 2},
    {"C_qrace_control_device_config_read", (DL_FUNC)&C_qrace_control_device_config_read, 2},
    {"C_qrace_control_device_config_to_json", (DL_FUNC)&C_qrace_control_device_config_to_json, 1},
    {"C_qrace_control_get_version", (DL_FUNC)&C_qrace_control_get_version, 0},
    {"C_qrace_control_hardware_config_read", (DL_FUNC)&C_qrace_control_hardware_config_read, 2},
    {"C_qrace_control_hardware_config_to_json", (DL_FUNC)&C_qrace_control_hardware_config_to_json, 1},
    {"C_qrace_control_numbers_get", (DL_FUNC)&C_qrace_control_numbers_get, 1},
    {"C_qrace_control_operation_conditional", (DL_FUNC)&C_qrace_control_operation_conditional, 3},
    {"C_qrace_control_operation_conditional_reset", (DL_FUNC)&C_qrace_control_operation_conditional_reset, 3},
    {"C_qrace_control_operation_drag_pulse", (DL_FUNC)&C_qrace_control_operation_drag_pulse, 7},
    {"C_qrace_control_operation_gate", (DL_FUNC)&C_qrace_control_operation_gate, 3},
    {"C_qrace_control_operation_gauss_pulse", (DL_FUNC)&C_qrace_control_operation_gauss_pulse, 6},
    {"C_qrace_control_operation_idle_pulse", (DL_FUNC)&C_qrace_control_operation_idle_pulse, 1},
    {"C_qrace_control_operation_iq_integration", (DL_FUNC)&C_qrace_control_operation_iq_integration, 7},
    {"C_qrace_control_operation_loop", (DL_FUNC)&C_qrace_control_operation_loop, 3},
    {"C_qrace_control_operation_marker_pulse", (DL_FUNC)&C_qrace_control_operation_marker_pulse, 5},
    {"C_qrace_control_operation_measure", (DL_FUNC)&C_qrace_control_operation_measure, 6},
    {"C_qrace_control_operation_numerical_pulse", (DL_FUNC)&C_qrace_control_operation_numerical_pulse, 7},
    {"C_qrace_control_operation_ramp_pulse", (DL_FUNC)&C_qrace_control_operation_ramp_pulse, 5},
    {"C_qrace_control_operation_read_clock_phase", (DL_FUNC)&C_qrace_control_operation_read_clock_phase, 2},
    {"C_qrace_control_operation_reset_clock_phase", (DL_FUNC)&C_qrace_control_operation_reset_clock_phase, 1},
    {"C_qrace_control_operation_rxy", (DL_FUNC)&C_qrace_control_operation_rxy, 4},
    {"C_qrace_control_operation_rz", (DL_FUNC)&C_qrace_control_operation_rz, 3},
    {"C_qrace_control_operation_schedule", (DL_FUNC)&C_qrace_control_operation_schedule, 1},
    {"C_qrace_control_operation_set_clock_frequency", (DL_FUNC)&C_qrace_control_operation_set_clock_frequency, 2},
    {"C_qrace_control_operation_set_clock_phase", (DL_FUNC)&C_qrace_control_operation_set_clock_phase, 2},
    {"C_qrace_control_operation_set_clock_phase_by_readings", (DL_FUNC)&C_qrace_control_operation_set_clock_phase_by_readings, 4},
    {"C_qrace_control_operation_shift_clock_phase", (DL_FUNC)&C_qrace_control_operation_shift_clock_phase, 2},
    {"C_qrace_control_operation_shift_clock_phase_by_readings", (DL_FUNC)&C_qrace_control_operation_shift_clock_phase_by_readings, 4},
    {"C_qrace_control_operation_soft_square_pulse", (DL_FUNC)&C_qrace_control_operation_soft_square_pulse, 5},
    {"C_qrace_control_operation_square_pulse", (DL_FUNC)&C_qrace_control_operation_square_pulse, 5},
    {"C_qrace_control_operation_stepped", (DL_FUNC)&C_qrace_control_operation_stepped, 2},
    {"C_qrace_control_operation_stretch_delay", (DL_FUNC)&C_qrace_control_operation_stretch_delay, 3},
    {"C_qrace_control_operation_synchronize", (DL_FUNC)&C_qrace_control_operation_synchronize, 0},
    {"C_qrace_control_operation_thresholded_iq_integration", (DL_FUNC)&C_qrace_control_operation_thresholded_iq_integration, 8},
    {"C_qrace_control_operation_thresholded_trigger_count", (DL_FUNC)&C_qrace_control_operation_thresholded_trigger_count, 8},
    {"C_qrace_control_operation_timestamp", (DL_FUNC)&C_qrace_control_operation_timestamp, 2},
    {"C_qrace_control_operation_timetag", (DL_FUNC)&C_qrace_control_operation_timetag, 10},
    {"C_qrace_control_operation_timetag_trace", (DL_FUNC)&C_qrace_control_operation_timetag_trace, 8},
    {"C_qrace_control_operation_trace", (DL_FUNC)&C_qrace_control_operation_trace, 4},
    {"C_qrace_control_operation_trigger_count", (DL_FUNC)&C_qrace_control_operation_trigger_count, 7},
    {"C_qrace_control_operation_trigger_count_distribution", (DL_FUNC)&C_qrace_control_operation_trigger_count_distribution, 6},
    {"C_qrace_control_operation_voltage_offset", (DL_FUNC)&C_qrace_control_operation_voltage_offset, 4},
    {"C_qrace_control_outputs_get", (DL_FUNC)&C_qrace_control_outputs_get, 2},
    {"C_qrace_control_outputs_get_count", (DL_FUNC)&C_qrace_control_outputs_get_count, 1},
    {"C_qrace_control_qasm_inspect", (DL_FUNC)&C_qrace_control_qasm_inspect, 2},
    {"C_qrace_control_qasm_parse", (DL_FUNC)&C_qrace_control_qasm_parse, 1},
    {"C_qrace_control_qblox_arm", (DL_FUNC)&C_qrace_control_qblox_arm, 2},
    {"C_qrace_control_qblox_arm_sequencer", (DL_FUNC)&C_qrace_control_qblox_arm_sequencer, 3},
    {"C_qrace_control_qblox_check_error_queue", (DL_FUNC)&C_qrace_control_qblox_check_error_queue, 1},
    {"C_qrace_control_qblox_compile", (DL_FUNC)&C_qrace_control_qblox_compile, 2},
    {"C_qrace_control_qblox_connect", (DL_FUNC)&C_qrace_control_qblox_connect, 2},
    {"C_qrace_control_qblox_delete_acquisition_data", (DL_FUNC)&C_qrace_control_qblox_delete_acquisition_data, 3},
    {"C_qrace_control_qblox_get_acquisition_channel_map", (DL_FUNC)&C_qrace_control_qblox_get_acquisition_channel_map, 3},
    {"C_qrace_control_qblox_get_acquisitions", (DL_FUNC)&C_qrace_control_qblox_get_acquisitions, 3},
    {"C_qrace_control_qblox_get_channel_map", (DL_FUNC)&C_qrace_control_qblox_get_channel_map, 3},
    {"C_qrace_control_qblox_get_identity", (DL_FUNC)&C_qrace_control_qblox_get_identity, 1},
    {"C_qrace_control_qblox_get_io_channel_config", (DL_FUNC)&C_qrace_control_qblox_get_io_channel_config, 3},
    {"C_qrace_control_qblox_get_io_channel_scope_data", (DL_FUNC)&C_qrace_control_qblox_get_io_channel_scope_data, 3},
    {"C_qrace_control_qblox_get_module", (DL_FUNC)&C_qrace_control_qblox_get_module, 2},
    {"C_qrace_control_qblox_get_module_count", (DL_FUNC)&C_qrace_control_qblox_get_module_count, 1},
    {"C_qrace_control_qblox_get_module_parameter", (DL_FUNC)&C_qrace_control_qblox_get_module_parameter, 4},
    {"C_qrace_control_qblox_get_results", (DL_FUNC)&C_qrace_control_qblox_get_results, 2},
    {"C_qrace_control_qblox_get_run_control", (DL_FUNC)&C_qrace_control_qblox_get_run_control, 1},
    {"C_qrace_control_qblox_get_scope_config", (DL_FUNC)&C_qrace_control_qblox_get_scope_config, 2},
    {"C_qrace_control_qblox_get_sequencer_config", (DL_FUNC)&C_qrace_control_qblox_get_sequencer_config, 3},
    {"C_qrace_control_qblox_get_sequencer_status", (DL_FUNC)&C_qrace_control_qblox_get_sequencer_status, 3},
    {"C_qrace_control_qblox_join_bits", (DL_FUNC)&C_qrace_control_qblox_join_bits, 2},
    {"C_qrace_control_qblox_prepare", (DL_FUNC)&C_qrace_control_qblox_prepare, 2},
    {"C_qrace_control_qblox_set_acquisition_channel_map", (DL_FUNC)&C_qrace_control_qblox_set_acquisition_channel_map, 4},
    {"C_qrace_control_qblox_set_channel_map", (DL_FUNC)&C_qrace_control_qblox_set_channel_map, 4},
    {"C_qrace_control_qblox_set_module_parameter", (DL_FUNC)&C_qrace_control_qblox_set_module_parameter, 5},
    {"C_qrace_control_qblox_set_reference_source", (DL_FUNC)&C_qrace_control_qblox_set_reference_source, 2},
    {"C_qrace_control_qblox_start", (DL_FUNC)&C_qrace_control_qblox_start, 2},
    {"C_qrace_control_qblox_start_all_sequencers", (DL_FUNC)&C_qrace_control_qblox_start_all_sequencers, 1},
    {"C_qrace_control_qblox_start_sequencer", (DL_FUNC)&C_qrace_control_qblox_start_sequencer, 3},
    {"C_qrace_control_qblox_stop_all_sequencers", (DL_FUNC)&C_qrace_control_qblox_stop_all_sequencers, 1},
    {"C_qrace_control_qblox_stop_sequencer", (DL_FUNC)&C_qrace_control_qblox_stop_sequencer, 3},
    {"C_qrace_control_qblox_store_scope_acquisition", (DL_FUNC)&C_qrace_control_qblox_store_scope_acquisition, 4},
    {"C_qrace_control_qblox_update_io_channel_config", (DL_FUNC)&C_qrace_control_qblox_update_io_channel_config, 4},
    {"C_qrace_control_qblox_update_scope_config", (DL_FUNC)&C_qrace_control_qblox_update_scope_config, 3},
    {"C_qrace_control_qblox_update_sequencer_config", (DL_FUNC)&C_qrace_control_qblox_update_sequencer_config, 4},
    {"C_qrace_control_qblox_upload_sequence", (DL_FUNC)&C_qrace_control_qblox_upload_sequence, 4},
    {"C_qrace_control_qblox_wait_done", (DL_FUNC)&C_qrace_control_qblox_wait_done, 3},
    {"C_qrace_control_qblox_wait_for_sequencer", (DL_FUNC)&C_qrace_control_qblox_wait_for_sequencer, 4},
    {"C_qrace_control_ramp_control_is_ramping", (DL_FUNC)&C_qrace_control_ramp_control_is_ramping, 1},
    {"C_qrace_control_ramp_control_stop", (DL_FUNC)&C_qrace_control_ramp_control_stop, 1},
    {"C_qrace_control_results_get", (DL_FUNC)&C_qrace_control_results_get, 2},
    {"C_qrace_control_results_get_count", (DL_FUNC)&C_qrace_control_results_get_count, 1},
    {"C_qrace_control_run_control_stop", (DL_FUNC)&C_qrace_control_run_control_stop, 1},
    {"C_qrace_control_schedule_builder_add", (DL_FUNC)&C_qrace_control_schedule_builder_add, 4},
    {"C_qrace_control_schedule_builder_build", (DL_FUNC)&C_qrace_control_schedule_builder_build, 1},
    {"C_qrace_control_schedule_builder_new", (DL_FUNC)&C_qrace_control_schedule_builder_new, 2},
    {"C_qrace_control_schedule_builder_set_clock", (DL_FUNC)&C_qrace_control_schedule_builder_set_clock, 3},
    {"C_qrace_control_schedule_builder_set_duration", (DL_FUNC)&C_qrace_control_schedule_builder_set_duration, 2},
    {"C_qrace_control_schedule_read", (DL_FUNC)&C_qrace_control_schedule_read, 2},
    {"C_qrace_control_schedule_to_json", (DL_FUNC)&C_qrace_control_schedule_to_json, 1},
    {"C_qrace_control_schedule_with_repetitions", (DL_FUNC)&C_qrace_control_schedule_with_repetitions, 2},
    {"C_qrace_control_sequence_new", (DL_FUNC)&C_qrace_control_sequence_new, 4},
    {"C_qrace_control_sequence_read", (DL_FUNC)&C_qrace_control_sequence_read, 2},
    {"C_qrace_control_sequencer_report_get", (DL_FUNC)&C_qrace_control_sequencer_report_get, 1},
    {"C_qrace_control_spi_rack_add_couplers", (DL_FUNC)&C_qrace_control_spi_rack_add_couplers, 2},
    {"C_qrace_control_spi_rack_add_spi_module", (DL_FUNC)&C_qrace_control_spi_rack_add_spi_module, 3},
    {"C_qrace_control_spi_rack_clear_ramp", (DL_FUNC)&C_qrace_control_spi_rack_clear_ramp, 3},
    {"C_qrace_control_spi_rack_connect", (DL_FUNC)&C_qrace_control_spi_rack_connect, 2},
    {"C_qrace_control_spi_rack_get_battery_voltages", (DL_FUNC)&C_qrace_control_spi_rack_get_battery_voltages, 1},
    {"C_qrace_control_spi_rack_get_coupler_current", (DL_FUNC)&C_qrace_control_spi_rack_get_coupler_current, 2},
    {"C_qrace_control_spi_rack_get_current", (DL_FUNC)&C_qrace_control_spi_rack_get_current, 3},
    {"C_qrace_control_spi_rack_get_firmware_version", (DL_FUNC)&C_qrace_control_spi_rack_get_firmware_version, 1},
    {"C_qrace_control_spi_rack_get_modules", (DL_FUNC)&C_qrace_control_spi_rack_get_modules, 1},
    {"C_qrace_control_spi_rack_get_ramp", (DL_FUNC)&C_qrace_control_spi_rack_get_ramp, 3},
    {"C_qrace_control_spi_rack_get_ramp_control", (DL_FUNC)&C_qrace_control_spi_rack_get_ramp_control, 1},
    {"C_qrace_control_spi_rack_get_span", (DL_FUNC)&C_qrace_control_spi_rack_get_span, 3},
    {"C_qrace_control_spi_rack_get_stepsize", (DL_FUNC)&C_qrace_control_spi_rack_get_stepsize, 3},
    {"C_qrace_control_spi_rack_get_temperature", (DL_FUNC)&C_qrace_control_spi_rack_get_temperature, 1},
    {"C_qrace_control_spi_rack_get_voltage", (DL_FUNC)&C_qrace_control_spi_rack_get_voltage, 3},
    {"C_qrace_control_spi_rack_set_coupler_current", (DL_FUNC)&C_qrace_control_spi_rack_set_coupler_current, 3},
    {"C_qrace_control_spi_rack_set_current", (DL_FUNC)&C_qrace_control_spi_rack_set_current, 4},
    {"C_qrace_control_spi_rack_set_dacs_zero", (DL_FUNC)&C_qrace_control_spi_rack_set_dacs_zero, 1},
    {"C_qrace_control_spi_rack_set_ramp", (DL_FUNC)&C_qrace_control_spi_rack_set_ramp, 5},
    {"C_qrace_control_spi_rack_set_span", (DL_FUNC)&C_qrace_control_spi_rack_set_span, 4},
    {"C_qrace_control_spi_rack_set_voltage", (DL_FUNC)&C_qrace_control_spi_rack_set_voltage, 4},
    {"C_qrace_control_timed_schedule_read", (DL_FUNC)&C_qrace_control_timed_schedule_read, 2},
    {"C_qrace_control_timed_schedule_to_json", (DL_FUNC)&C_qrace_control_timed_schedule_to_json, 1},
    {NULL, NULL, 0},
};
