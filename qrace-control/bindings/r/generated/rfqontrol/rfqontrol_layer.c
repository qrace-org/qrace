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
// Generated from the abi.json of rfqontrol by rfqontrol-bindgen. Do not edit.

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

#include "rfqontrol.h"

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

static inline RfqAcquisitionProtocol read_RfqAcquisitionProtocol(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"ssb_integration_complex", "numerical_separated_weighted_integration", "thresholded_iq_integration", "trace", "trigger_count", "thresholded_trigger_count", "timetag", "timetag_trace"};
    static const RfqAcquisitionProtocol variants[] = {RFQ_SSB_INTEGRATION_COMPLEX, RFQ_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION, RFQ_THRESHOLDED_IQ_INTEGRATION, RFQ_TRACE, RFQ_TRIGGER_COUNT, RFQ_THRESHOLDED_TRIGGER_COUNT, RFQ_TIMETAG, RFQ_TIMETAG_TRACE};
    return variants[read_choice(value, index, name, choices, 8)];
}

static inline const char *get_RfqAcquisitionProtocol_name(RfqAcquisitionProtocol variant) {
    switch (variant) {
    case RFQ_SSB_INTEGRATION_COMPLEX: return "ssb_integration_complex";
    case RFQ_NUMERICAL_SEPARATED_WEIGHTED_INTEGRATION: return "numerical_separated_weighted_integration";
    case RFQ_THRESHOLDED_IQ_INTEGRATION: return "thresholded_iq_integration";
    case RFQ_TRACE: return "trace";
    case RFQ_TRIGGER_COUNT: return "trigger_count";
    case RFQ_THRESHOLDED_TRIGGER_COUNT: return "thresholded_trigger_count";
    case RFQ_TIMETAG: return "timetag";
    case RFQ_TIMETAG_TRACE: return "timetag_trace";
    }
    Rf_error("the library gave %d, which is no RfqAcquisitionProtocol: it is of another version", (int)variant);
}

static inline RfqBinMode read_RfqBinMode(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"average", "append", "distribution"};
    static const RfqBinMode variants[] = {RFQ_BIN_MODE_AVERAGE, RFQ_BIN_MODE_APPEND, RFQ_BIN_MODE_DISTRIBUTION};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_RfqBinMode_name(RfqBinMode variant) {
    switch (variant) {
    case RFQ_BIN_MODE_AVERAGE: return "average";
    case RFQ_BIN_MODE_APPEND: return "append";
    case RFQ_BIN_MODE_DISTRIBUTION: return "distribution";
    }
    Rf_error("the library gave %d, which is no RfqBinMode: it is of another version", (int)variant);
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

static inline RfqGate read_RfqGate(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"x", "y", "x90", "y90", "z", "z90", "s", "s_dagger", "t", "t_dagger", "h", "reset", "cz", "cnot"};
    static const RfqGate variants[] = {RFQ_GATE_X, RFQ_GATE_Y, RFQ_GATE_X90, RFQ_GATE_Y90, RFQ_GATE_Z, RFQ_GATE_Z90, RFQ_GATE_S, RFQ_GATE_S_DAGGER, RFQ_GATE_T, RFQ_GATE_T_DAGGER, RFQ_GATE_H, RFQ_GATE_RESET, RFQ_GATE_CZ, RFQ_GATE_CNOT};
    return variants[read_choice(value, index, name, choices, 14)];
}

static inline const char *get_RfqGate_name(RfqGate variant) {
    switch (variant) {
    case RFQ_GATE_X: return "x";
    case RFQ_GATE_Y: return "y";
    case RFQ_GATE_X90: return "x90";
    case RFQ_GATE_Y90: return "y90";
    case RFQ_GATE_Z: return "z";
    case RFQ_GATE_Z90: return "z90";
    case RFQ_GATE_S: return "s";
    case RFQ_GATE_S_DAGGER: return "s_dagger";
    case RFQ_GATE_T: return "t";
    case RFQ_GATE_T_DAGGER: return "t_dagger";
    case RFQ_GATE_H: return "h";
    case RFQ_GATE_RESET: return "reset";
    case RFQ_GATE_CZ: return "cz";
    case RFQ_GATE_CNOT: return "cnot";
    }
    Rf_error("the library gave %d, which is no RfqGate: it is of another version", (int)variant);
}

static inline RfqInterpolation read_RfqInterpolation(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"linear", "nearest", "zero", "slinear", "quadratic", "cubic"};
    static const RfqInterpolation variants[] = {RFQ_INTERPOLATION_LINEAR, RFQ_INTERPOLATION_NEAREST, RFQ_INTERPOLATION_ZERO, RFQ_INTERPOLATION_SLINEAR, RFQ_INTERPOLATION_QUADRATIC, RFQ_INTERPOLATION_CUBIC};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_RfqInterpolation_name(RfqInterpolation variant) {
    switch (variant) {
    case RFQ_INTERPOLATION_LINEAR: return "linear";
    case RFQ_INTERPOLATION_NEAREST: return "nearest";
    case RFQ_INTERPOLATION_ZERO: return "zero";
    case RFQ_INTERPOLATION_SLINEAR: return "slinear";
    case RFQ_INTERPOLATION_QUADRATIC: return "quadratic";
    case RFQ_INTERPOLATION_CUBIC: return "cubic";
    }
    Rf_error("the library gave %d, which is no RfqInterpolation: it is of another version", (int)variant);
}

static inline RfqLoopStrategy read_RfqLoopStrategy(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"realtime", "unrolled"};
    static const RfqLoopStrategy variants[] = {RFQ_LOOP_STRATEGY_REALTIME, RFQ_LOOP_STRATEGY_UNROLLED};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_RfqLoopStrategy_name(RfqLoopStrategy variant) {
    switch (variant) {
    case RFQ_LOOP_STRATEGY_REALTIME: return "realtime";
    case RFQ_LOOP_STRATEGY_UNROLLED: return "unrolled";
    }
    Rf_error("the library gave %d, which is no RfqLoopStrategy: it is of another version", (int)variant);
}

static inline RfqModuleParameter read_RfqModuleParameter(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"output_attenuation", "input_attenuation", "input_gain", "dac_offset", "output_amplifier_offset", "input_offset", "lo_frequency", "lo_enabled"};
    static const RfqModuleParameter variants[] = {RFQ_OUTPUT_ATTENUATION, RFQ_INPUT_ATTENUATION, RFQ_INPUT_GAIN, RFQ_DAC_OFFSET, RFQ_OUTPUT_AMPLIFIER_OFFSET, RFQ_INPUT_OFFSET, RFQ_LO_FREQUENCY, RFQ_LO_ENABLED};
    return variants[read_choice(value, index, name, choices, 8)];
}

static inline const char *get_RfqModuleParameter_name(RfqModuleParameter variant) {
    switch (variant) {
    case RFQ_OUTPUT_ATTENUATION: return "output_attenuation";
    case RFQ_INPUT_ATTENUATION: return "input_attenuation";
    case RFQ_INPUT_GAIN: return "input_gain";
    case RFQ_DAC_OFFSET: return "dac_offset";
    case RFQ_OUTPUT_AMPLIFIER_OFFSET: return "output_amplifier_offset";
    case RFQ_INPUT_OFFSET: return "input_offset";
    case RFQ_LO_FREQUENCY: return "lo_frequency";
    case RFQ_LO_ENABLED: return "lo_enabled";
    }
    Rf_error("the library gave %d, which is no RfqModuleParameter: it is of another version", (int)variant);
}

static inline RfqOutputType read_RfqOutputType(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"bool", "int", "uint", "float", "angle", "bit"};
    static const RfqOutputType variants[] = {RFQ_OUTPUT_BOOL, RFQ_OUTPUT_INT, RFQ_OUTPUT_UINT, RFQ_OUTPUT_FLOAT, RFQ_OUTPUT_ANGLE, RFQ_OUTPUT_BIT};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_RfqOutputType_name(RfqOutputType variant) {
    switch (variant) {
    case RFQ_OUTPUT_BOOL: return "bool";
    case RFQ_OUTPUT_INT: return "int";
    case RFQ_OUTPUT_UINT: return "uint";
    case RFQ_OUTPUT_FLOAT: return "float";
    case RFQ_OUTPUT_ANGLE: return "angle";
    case RFQ_OUTPUT_BIT: return "bit";
    }
    Rf_error("the library gave %d, which is no RfqOutputType: it is of another version", (int)variant);
}

static inline RfqOverrideKind read_RfqOverrideKind(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"number", "text", "flag"};
    static const RfqOverrideKind variants[] = {RFQ_OVERRIDE_NUMBER, RFQ_OVERRIDE_TEXT, RFQ_OVERRIDE_FLAG};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_RfqOverrideKind_name(RfqOverrideKind variant) {
    switch (variant) {
    case RFQ_OVERRIDE_NUMBER: return "number";
    case RFQ_OVERRIDE_TEXT: return "text";
    case RFQ_OVERRIDE_FLAG: return "flag";
    }
    Rf_error("the library gave %d, which is no RfqOverrideKind: it is of another version", (int)variant);
}

static inline RfqReferencePoint read_RfqReferencePoint(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"start", "center", "end"};
    static const RfqReferencePoint variants[] = {RFQ_REFERENCE_POINT_START, RFQ_REFERENCE_POINT_CENTER, RFQ_REFERENCE_POINT_END};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_RfqReferencePoint_name(RfqReferencePoint variant) {
    switch (variant) {
    case RFQ_REFERENCE_POINT_START: return "start";
    case RFQ_REFERENCE_POINT_CENTER: return "center";
    case RFQ_REFERENCE_POINT_END: return "end";
    }
    Rf_error("the library gave %d, which is no RfqReferencePoint: it is of another version", (int)variant);
}

static inline RfqSequencerStates read_RfqSequencerStates(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"idle", "armed", "running", "q1_stopped", "stopped"};
    static const RfqSequencerStates variants[] = {RFQ_SEQUENCER_STATE_IDLE, RFQ_SEQUENCER_STATE_ARMED, RFQ_SEQUENCER_STATE_RUNNING, RFQ_SEQUENCER_STATE_Q1_STOPPED, RFQ_SEQUENCER_STATE_STOPPED};
    return variants[read_choice(value, index, name, choices, 5)];
}

static inline const char *get_RfqSequencerStates_name(RfqSequencerStates variant) {
    switch (variant) {
    case RFQ_SEQUENCER_STATE_IDLE: return "idle";
    case RFQ_SEQUENCER_STATE_ARMED: return "armed";
    case RFQ_SEQUENCER_STATE_RUNNING: return "running";
    case RFQ_SEQUENCER_STATE_Q1_STOPPED: return "q1_stopped";
    case RFQ_SEQUENCER_STATE_STOPPED: return "stopped";
    }
    Rf_error("the library gave %d, which is no RfqSequencerStates: it is of another version", (int)variant);
}

static inline RfqSequencerStatuses read_RfqSequencerStatuses(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"okay", "warning", "error"};
    static const RfqSequencerStatuses variants[] = {RFQ_SEQUENCER_STATUS_OKAY, RFQ_SEQUENCER_STATUS_WARNING, RFQ_SEQUENCER_STATUS_ERROR};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_RfqSequencerStatuses_name(RfqSequencerStatuses variant) {
    switch (variant) {
    case RFQ_SEQUENCER_STATUS_OKAY: return "okay";
    case RFQ_SEQUENCER_STATUS_WARNING: return "warning";
    case RFQ_SEQUENCER_STATUS_ERROR: return "error";
    }
    Rf_error("the library gave %d, which is no RfqSequencerStatuses: it is of another version", (int)variant);
}

static inline RfqSpan read_RfqSpan(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"span_max_uni", "span_max_bi", "span_min_bi", "span_4v_uni", "span_4v_bi", "span_8v_uni", "span_8v_bi", "span_2v_bi"};
    static const RfqSpan variants[] = {RFQ_SPAN_MAX_UNI, RFQ_SPAN_MAX_BI, RFQ_SPAN_MIN_BI, RFQ_SPAN_4V_UNI, RFQ_SPAN_4V_BI, RFQ_SPAN_8V_UNI, RFQ_SPAN_8V_BI, RFQ_SPAN_2V_BI};
    return variants[read_choice(value, index, name, choices, 8)];
}

static inline const char *get_RfqSpan_name(RfqSpan variant) {
    switch (variant) {
    case RFQ_SPAN_MAX_UNI: return "span_max_uni";
    case RFQ_SPAN_MAX_BI: return "span_max_bi";
    case RFQ_SPAN_MIN_BI: return "span_min_bi";
    case RFQ_SPAN_4V_UNI: return "span_4v_uni";
    case RFQ_SPAN_4V_BI: return "span_4v_bi";
    case RFQ_SPAN_8V_UNI: return "span_8v_uni";
    case RFQ_SPAN_8V_BI: return "span_8v_bi";
    case RFQ_SPAN_2V_BI: return "span_2v_bi";
    }
    Rf_error("the library gave %d, which is no RfqSpan: it is of another version", (int)variant);
}

static inline RfqSpiModuleType read_RfqSpiModuleType(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"s4g", "d5a"};
    static const RfqSpiModuleType variants[] = {RFQ_SPI_S4G, RFQ_SPI_D5A};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_RfqSpiModuleType_name(RfqSpiModuleType variant) {
    switch (variant) {
    case RFQ_SPI_S4G: return "s4g";
    case RFQ_SPI_D5A: return "d5a";
    }
    Rf_error("the library gave %d, which is no RfqSpiModuleType: it is of another version", (int)variant);
}

static inline const char *get_RfqStatus_name(RfqStatus variant) {
    switch (variant) {
    case RFQ_OK: return "ok";
    case RFQ_CONNECTION_ERROR: return "connection_error";
    case RFQ_TIMEOUT: return "timeout";
    case RFQ_PROTOCOL_ERROR: return "protocol_error";
    case RFQ_INSTRUMENT_ERROR: return "instrument_error";
    case RFQ_UNSUPPORTED: return "unsupported";
    case RFQ_INVALID_INPUT: return "invalid_input";
    case RFQ_INTERNAL_ERROR: return "internal_error";
    case RFQ_STOPPED: return "stopped";
    }
    Rf_error("the library gave %d, which is no RfqStatus: it is of another version", (int)variant);
}

static inline RfqTimeRef read_RfqTimeRef(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"start", "end", "first", "timestamp", "port"};
    static const RfqTimeRef variants[] = {RFQ_TIME_REF_START, RFQ_TIME_REF_END, RFQ_TIME_REF_FIRST, RFQ_TIME_REF_TIMESTAMP, RFQ_TIME_REF_PORT};
    return variants[read_choice(value, index, name, choices, 5)];
}

static inline const char *get_RfqTimeRef_name(RfqTimeRef variant) {
    switch (variant) {
    case RFQ_TIME_REF_START: return "start";
    case RFQ_TIME_REF_END: return "end";
    case RFQ_TIME_REF_FIRST: return "first";
    case RFQ_TIME_REF_TIMESTAMP: return "timestamp";
    case RFQ_TIME_REF_PORT: return "port";
    }
    Rf_error("the library gave %d, which is no RfqTimeRef: it is of another version", (int)variant);
}

static inline RfqTimeSource read_RfqTimeSource(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"first", "second", "last"};
    static const RfqTimeSource variants[] = {RFQ_TIME_SOURCE_FIRST, RFQ_TIME_SOURCE_SECOND, RFQ_TIME_SOURCE_LAST};
    return variants[read_choice(value, index, name, choices, 3)];
}

static inline const char *get_RfqTimeSource_name(RfqTimeSource variant) {
    switch (variant) {
    case RFQ_TIME_SOURCE_FIRST: return "first";
    case RFQ_TIME_SOURCE_SECOND: return "second";
    case RFQ_TIME_SOURCE_LAST: return "last";
    }
    Rf_error("the library gave %d, which is no RfqTimeSource: it is of another version", (int)variant);
}

static inline RfqTriggerCondition read_RfqTriggerCondition(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"less_than", "greater_than_equal_to"};
    static const RfqTriggerCondition variants[] = {RFQ_TRIGGER_CONDITION_LESS_THAN, RFQ_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO};
    return variants[read_choice(value, index, name, choices, 2)];
}

static inline const char *get_RfqTriggerCondition_name(RfqTriggerCondition variant) {
    switch (variant) {
    case RFQ_TRIGGER_CONDITION_LESS_THAN: return "less_than";
    case RFQ_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO: return "greater_than_equal_to";
    }
    Rf_error("the library gave %d, which is no RfqTriggerCondition: it is of another version", (int)variant);
}

static inline RfqTriggerOperator read_RfqTriggerOperator(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"or", "nor", "and", "nand", "xor", "xnor"};
    static const RfqTriggerOperator variants[] = {RFQ_TRIGGER_OPERATOR_OR, RFQ_TRIGGER_OPERATOR_NOR, RFQ_TRIGGER_OPERATOR_AND, RFQ_TRIGGER_OPERATOR_NAND, RFQ_TRIGGER_OPERATOR_XOR, RFQ_TRIGGER_OPERATOR_XNOR};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_RfqTriggerOperator_name(RfqTriggerOperator variant) {
    switch (variant) {
    case RFQ_TRIGGER_OPERATOR_OR: return "or";
    case RFQ_TRIGGER_OPERATOR_NOR: return "nor";
    case RFQ_TRIGGER_OPERATOR_AND: return "and";
    case RFQ_TRIGGER_OPERATOR_NAND: return "nand";
    case RFQ_TRIGGER_OPERATOR_XOR: return "xor";
    case RFQ_TRIGGER_OPERATOR_XNOR: return "xnor";
    }
    Rf_error("the library gave %d, which is no RfqTriggerOperator: it is of another version", (int)variant);
}

static inline RfqValuesKind read_RfqValuesKind(SEXP value, R_xlen_t index, const char *name) {
    static const char *const choices[] = {"iq", "thresholded", "counts", "distribution", "times", "time_traces"};
    static const RfqValuesKind variants[] = {RFQ_VALUES_IQ, RFQ_VALUES_THRESHOLDED, RFQ_VALUES_COUNTS, RFQ_VALUES_DISTRIBUTION, RFQ_VALUES_TIMES, RFQ_VALUES_TIME_TRACES};
    return variants[read_choice(value, index, name, choices, 6)];
}

static inline const char *get_RfqValuesKind_name(RfqValuesKind variant) {
    switch (variant) {
    case RFQ_VALUES_IQ: return "iq";
    case RFQ_VALUES_THRESHOLDED: return "thresholded";
    case RFQ_VALUES_COUNTS: return "counts";
    case RFQ_VALUES_DISTRIBUTION: return "distribution";
    case RFQ_VALUES_TIMES: return "times";
    case RFQ_VALUES_TIME_TRACES: return "time_traces";
    }
    Rf_error("the library gave %d, which is no RfqValuesKind: it is of another version", (int)variant);
}

static inline const RfqAcquisitionResult *read_RfqAcquisitionResult_array(SEXP array, const char *name);
static inline const bool *read_bool_array(SEXP array, const char *name);
static inline const size_t *read_size_array(SEXP array, const char *name);
static inline const double *read_double_array(SEXP array, const char *name);
static inline const int64_t *read_int64_array(SEXP array, const char *name);
static inline const char *const *read_text_array(SEXP array, const char *name);
static inline const RfqDeviceOverride *read_RfqDeviceOverride_array(SEXP array, const char *name);
static inline const RfqComplex *read_RfqComplex_array(SEXP array, const char *name);
static inline const RfqTimingConstraint *read_RfqTimingConstraint_array(SEXP array, const char *name);
static inline const RfqWaveform *read_RfqWaveform_array(SEXP array, const char *name);
static inline const RfqAcquisitionSpec *read_RfqAcquisitionSpec_array(SEXP array, const char *name);
static inline const uint32_t *read_uint32_array(SEXP array, const char *name);
static inline SEXP make_uint64_array(const uint64_t *values, size_t count);
static inline SEXP make_double_array(const double *values, size_t count);
static inline SEXP make_uint32_array(const uint32_t *values, size_t count);
static inline SEXP make_size_array(const size_t *values, size_t count);
static inline SEXP make_bool_array(const bool *values, size_t count);
static inline SEXP make_int64_array(const int64_t *values, size_t count);
static inline SEXP make_text_array(const char *const *values, size_t count);
static inline SEXP make_RfqSpiModule_array(const RfqSpiModule *values, size_t count);
static inline SEXP make_RfqAcquisition(const RfqAcquisition *native);
static inline RfqAcquisitionResult read_RfqAcquisitionResult(SEXP list, const char *name);
static inline SEXP make_RfqAcquisitionResult(const RfqAcquisitionResult *native);
static inline RfqAcquisitionSpec read_RfqAcquisitionSpec(SEXP list, const char *name);
static inline RfqChannelMap read_RfqChannelMap(SEXP list, const char *name);
static inline SEXP make_RfqChannelMap(const RfqChannelMap *native);
static inline RfqComplex read_RfqComplex(SEXP list, const char *name);
static inline RfqDeviceOverride read_RfqDeviceOverride(SEXP list, const char *name);
static inline SEXP make_RfqIdentity(const RfqIdentity *native);
static inline SEXP make_RfqModule(const RfqModule *native);
static inline SEXP make_RfqOutput(const RfqOutput *native);
static inline RfqPlacement read_RfqPlacement(SEXP list, const char *name);
static inline SEXP make_RfqScopePath(const RfqScopePath *native);
static inline SEXP make_RfqSequencerStatus(const RfqSequencerStatus *native);
static inline SEXP make_RfqSpiModule(const RfqSpiModule *native);
static inline SEXP make_RfqSpiModules(const RfqSpiModules *native);
static inline RfqTimingConstraint read_RfqTimingConstraint(SEXP list, const char *name);
static inline RfqWaveform read_RfqWaveform(SEXP list, const char *name);

static inline const RfqAcquisitionResult *read_RfqAcquisitionResult_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqAcquisitionResult *values = (RfqAcquisitionResult *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqAcquisitionResult));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqAcquisitionResult(VECTOR_ELT(array, index), name);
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

static inline const RfqDeviceOverride *read_RfqDeviceOverride_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqDeviceOverride *values = (RfqDeviceOverride *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqDeviceOverride));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqDeviceOverride(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqComplex *read_RfqComplex_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqComplex *values = (RfqComplex *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqComplex));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqComplex(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqTimingConstraint *read_RfqTimingConstraint_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqTimingConstraint *values = (RfqTimingConstraint *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqTimingConstraint));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqTimingConstraint(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqWaveform *read_RfqWaveform_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqWaveform *values = (RfqWaveform *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqWaveform));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqWaveform(VECTOR_ELT(array, index), name);
    }
    return values;
}

static inline const RfqAcquisitionSpec *read_RfqAcquisitionSpec_array(SEXP array, const char *name) {
    if (Rf_xlength(array) == 0) {
        return NULL;
    }
    read_list(array, name);
    RfqAcquisitionSpec *values = (RfqAcquisitionSpec *)R_alloc((size_t)Rf_xlength(array), sizeof(RfqAcquisitionSpec));
    for (R_xlen_t index = 0; index < Rf_xlength(array); index++) {
        values[index] = read_RfqAcquisitionSpec(VECTOR_ELT(array, index), name);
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

static inline SEXP make_RfqSpiModule_array(const RfqSpiModule *values, size_t count) {
    if (values == NULL) {
        count = 0;
    }
    SEXP array = PROTECT(Rf_allocVector(VECSXP, (R_xlen_t)count));
    for (R_xlen_t index = 0; index < (R_xlen_t)count; index++) {
        SET_VECTOR_ELT(array, index, make_RfqSpiModule(&values[index]));
    }
    UNPROTECT(1);
    return array;
}

static inline const RfqComplex *read_RfqComplex_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    RfqComplex *copy = (RfqComplex *)R_alloc(1, sizeof(RfqComplex));
    *copy = read_RfqComplex(value, name);
    return copy;
}

static inline const RfqChannelMap *read_RfqChannelMap_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    RfqChannelMap *copy = (RfqChannelMap *)R_alloc(1, sizeof(RfqChannelMap));
    *copy = read_RfqChannelMap(value, name);
    return copy;
}

static inline const RfqPlacement *read_RfqPlacement_or_null(SEXP value, const char *name) {
    if (Rf_isNull(value)) {
        return NULL;
    }
    RfqPlacement *copy = (RfqPlacement *)R_alloc(1, sizeof(RfqPlacement));
    *copy = read_RfqPlacement(value, name);
    return copy;
}

static inline SEXP make_RfqAcquisition(const RfqAcquisition *native) {
    const char *names[] = {"name", "index", "scope_path0", "scope_path1", "integration_path0", "integration_path1", "threshold", "avg_cnt", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, Rf_ScalarReal(native->index));
    SET_VECTOR_ELT(list, 2, make_RfqScopePath(&native->scope_path0));
    SET_VECTOR_ELT(list, 3, make_RfqScopePath(&native->scope_path1));
    SET_VECTOR_ELT(list, 4, make_double_array(native->integration_path0, native->integration_path0_length));
    SET_VECTOR_ELT(list, 5, make_double_array(native->integration_path1, native->integration_path1_length));
    SET_VECTOR_ELT(list, 6, make_double_array(native->threshold, native->threshold_length));
    SET_VECTOR_ELT(list, 7, make_uint32_array(native->avg_cnt, native->avg_cnt_length));
    UNPROTECT(1);
    return list;
}

static inline RfqAcquisitionResult read_RfqAcquisitionResult(SEXP list, const char *name) {
    read_list(list, name);
    RfqAcquisitionResult native;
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
        native.protocol = read_RfqAcquisitionProtocol(get_only(protocol_value, "protocol"), 0, "protocol");
    }
    if (!Rf_isNull(bin_mode_value)) {
        native.bin_mode = read_RfqBinMode(get_only(bin_mode_value, "bin_mode"), 0, "bin_mode");
    }
    if (!Rf_isNull(repetitions_value)) {
        native.repetitions = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    }
    if (!Rf_isNull(kind_value)) {
        native.kind = read_RfqValuesKind(get_only(kind_value, "kind"), 0, "kind");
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

static inline SEXP make_RfqAcquisitionResult(const RfqAcquisitionResult *native) {
    const char *names[] = {"label", "protocol", "bin_mode", "repetitions", "kind", "values", "imaginary", "counts", "occurrences", "trace_ends", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->label));
    SET_VECTOR_ELT(list, 1, make_text(get_RfqAcquisitionProtocol_name(native->protocol)));
    SET_VECTOR_ELT(list, 2, make_text(get_RfqBinMode_name(native->bin_mode)));
    SET_VECTOR_ELT(list, 3, Rf_ScalarReal(native->repetitions));
    SET_VECTOR_ELT(list, 4, make_text(get_RfqValuesKind_name(native->kind)));
    SET_VECTOR_ELT(list, 5, make_double_array(native->values, native->length));
    SET_VECTOR_ELT(list, 6, make_double_array(native->imaginary, native->length));
    SET_VECTOR_ELT(list, 7, make_uint32_array(native->counts, native->distribution_length));
    SET_VECTOR_ELT(list, 8, make_uint32_array(native->occurrences, native->distribution_length));
    SET_VECTOR_ELT(list, 9, make_size_array(native->trace_ends, native->trace_count));
    UNPROTECT(1);
    return list;
}

static inline RfqAcquisitionSpec read_RfqAcquisitionSpec(SEXP list, const char *name) {
    read_list(list, name);
    RfqAcquisitionSpec native;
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

static inline RfqChannelMap read_RfqChannelMap(SEXP list, const char *name) {
    read_list(list, name);
    RfqChannelMap native;
    memset(&native, 0, sizeof(native));
    SEXP path0_value = get_member(list, "path0");
    SEXP path1_value = get_member(list, "path1");
    native.path0 = read_uint32_array(path0_value, "path0");
    native.path0_length = (size_t)Rf_xlength(path0_value);
    native.path1 = read_uint32_array(path1_value, "path1");
    native.path1_length = (size_t)Rf_xlength(path1_value);
    return native;
}

static inline SEXP make_RfqChannelMap(const RfqChannelMap *native) {
    const char *names[] = {"path0", "path1", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_uint32_array(native->path0, native->path0_length));
    SET_VECTOR_ELT(list, 1, make_uint32_array(native->path1, native->path1_length));
    UNPROTECT(1);
    return list;
}

static inline RfqComplex read_RfqComplex(SEXP list, const char *name) {
    read_list(list, name);
    RfqComplex native;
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

static inline RfqDeviceOverride read_RfqDeviceOverride(SEXP list, const char *name) {
    read_list(list, name);
    RfqDeviceOverride native;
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

static inline SEXP make_RfqIdentity(const RfqIdentity *native) {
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

static inline SEXP make_RfqModule(const RfqModule *native) {
    const char *names[] = {"slot", "model", "is_rf", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(native->slot));
    SET_VECTOR_ELT(list, 1, make_text(native->model));
    SET_VECTOR_ELT(list, 2, Rf_ScalarLogical(native->is_rf));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqOutput(const RfqOutput *native) {
    const char *names[] = {"name", "output_type", "width", "shape", "bools", "integers", "floats", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(native->name));
    SET_VECTOR_ELT(list, 1, make_text(get_RfqOutputType_name(native->output_type)));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->width));
    SET_VECTOR_ELT(list, 3, make_size_array(native->shape, native->dimension_count));
    SET_VECTOR_ELT(list, 4, make_bool_array(native->bools, native->length));
    SET_VECTOR_ELT(list, 5, make_int64_array(native->integers, native->length));
    SET_VECTOR_ELT(list, 6, make_double_array(native->floats, native->length));
    UNPROTECT(1);
    return list;
}

static inline RfqPlacement read_RfqPlacement(SEXP list, const char *name) {
    read_list(list, name);
    RfqPlacement native;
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

static inline SEXP make_RfqScopePath(const RfqScopePath *native) {
    const char *names[] = {"data", "is_out_of_range", "avg_cnt", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_double_array(native->data, native->length));
    SET_VECTOR_ELT(list, 1, Rf_ScalarLogical(native->is_out_of_range));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->avg_cnt));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqSequencerStatus(const RfqSequencerStatus *native) {
    const char *names[] = {"status", "state", "exit_code", "info_flags", "warn_flags", "err_flags", "log", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_text(get_RfqSequencerStatuses_name(native->status)));
    SET_VECTOR_ELT(list, 1, make_text(get_RfqSequencerStates_name(native->state)));
    SET_VECTOR_ELT(list, 2, Rf_ScalarReal(native->exit_code));
    SET_VECTOR_ELT(list, 3, make_text_array(native->info_flags, native->info_flag_count));
    SET_VECTOR_ELT(list, 4, make_text_array(native->warn_flags, native->warn_flag_count));
    SET_VECTOR_ELT(list, 5, make_text_array(native->err_flags, native->err_flag_count));
    SET_VECTOR_ELT(list, 6, make_text(native->log));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqSpiModule(const RfqSpiModule *native) {
    const char *names[] = {"address", "module_type", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, Rf_ScalarReal(native->address));
    SET_VECTOR_ELT(list, 1, make_text(get_RfqSpiModuleType_name(native->module_type)));
    UNPROTECT(1);
    return list;
}

static inline SEXP make_RfqSpiModules(const RfqSpiModules *native) {
    const char *names[] = {"modules", ""};
    SEXP list = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(list, 0, make_RfqSpiModule_array(native->modules, native->count));
    UNPROTECT(1);
    return list;
}

static inline RfqTimingConstraint read_RfqTimingConstraint(SEXP list, const char *name) {
    read_list(list, name);
    RfqTimingConstraint native;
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

static inline RfqWaveform read_RfqWaveform(SEXP list, const char *name) {
    read_list(list, name);
    RfqWaveform native;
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

static SEXP make_failure(RfqStatus status) {
    char *message = copy_text(rfq_last_error_message());
    char *detail = copy_text(rfq_last_error_detail());
    double line = rfq_last_error_line();
    double column = rfq_last_error_column();
    const char *names[] = {"status", "message", "line", "column", "detail", ""};
    SEXP failure = PROTECT(Rf_mkNamed(VECSXP, names));
    SET_VECTOR_ELT(failure, 0, make_text(get_RfqStatus_name(status)));
    SET_VECTOR_ELT(failure, 1, make_text(message));
    SET_VECTOR_ELT(failure, 2, Rf_ScalarReal(line));
    SET_VECTOR_ELT(failure, 3, Rf_ScalarReal(column));
    SET_VECTOR_ELT(failure, 4, make_text(detail));
    free(message);
    free(detail);
    Rf_setAttrib(failure, R_ClassSymbol, PROTECT(Rf_mkString("rfqontrol_failure")));
    UNPROTECT(2);
    return failure;
}

static void free_text(SEXP owner) {
    char *content = (char *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_free_string(content);
}

static void free_RfqAcquisitions(SEXP owner) {
    RfqAcquisitions *content = (RfqAcquisitions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_acquisitions_free(content);
}

static SEXP C_rfq_acquisitions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqAcquisitions")) {
        Rf_error("it must be a handle of the type RfqAcquisitions");
    }
    free_RfqAcquisitions(handle);
    return R_NilValue;
}

static void free_RfqChannels(SEXP owner) {
    RfqChannels *content = (RfqChannels *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_channels_free(content);
}

static SEXP C_rfq_channels_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqChannels")) {
        Rf_error("it must be a handle of the type RfqChannels");
    }
    free_RfqChannels(handle);
    return R_NilValue;
}

static void free_RfqClusterInstructions(SEXP owner) {
    RfqClusterInstructions *content = (RfqClusterInstructions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_cluster_instructions_free(content);
}

static SEXP C_rfq_cluster_instructions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqClusterInstructions")) {
        Rf_error("it must be a handle of the type RfqClusterInstructions");
    }
    free_RfqClusterInstructions(handle);
    return R_NilValue;
}

static void free_RfqCompiledInstructions(SEXP owner) {
    RfqCompiledInstructions *content = (RfqCompiledInstructions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_compiled_instructions_free(content);
}

static SEXP C_rfq_compiled_instructions_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqCompiledInstructions")) {
        Rf_error("it must be a handle of the type RfqCompiledInstructions");
    }
    free_RfqCompiledInstructions(handle);
    return R_NilValue;
}

static void free_RfqConversionOptions(SEXP owner) {
    RfqConversionOptions *content = (RfqConversionOptions *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_conversion_options_free(content);
}

static SEXP C_rfq_conversion_options_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqConversionOptions")) {
        Rf_error("it must be a handle of the type RfqConversionOptions");
    }
    free_RfqConversionOptions(handle);
    return R_NilValue;
}

static void free_RfqDeviceConfig(SEXP owner) {
    RfqDeviceConfig *content = (RfqDeviceConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_device_config_free(content);
}

static SEXP C_rfq_device_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqDeviceConfig")) {
        Rf_error("it must be a handle of the type RfqDeviceConfig");
    }
    free_RfqDeviceConfig(handle);
    return R_NilValue;
}

static void free_RfqHardwareConfig(SEXP owner) {
    RfqHardwareConfig *content = (RfqHardwareConfig *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_hardware_config_free(content);
}

static SEXP C_rfq_hardware_config_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqHardwareConfig")) {
        Rf_error("it must be a handle of the type RfqHardwareConfig");
    }
    free_RfqHardwareConfig(handle);
    return R_NilValue;
}

static void free_RfqNumbers(SEXP owner) {
    RfqNumbers *content = (RfqNumbers *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_numbers_free(content);
}

static SEXP C_rfq_numbers_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqNumbers")) {
        Rf_error("it must be a handle of the type RfqNumbers");
    }
    free_RfqNumbers(handle);
    return R_NilValue;
}

static void free_RfqOperation(SEXP owner) {
    RfqOperation *content = (RfqOperation *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_operation_free(content);
}

static SEXP C_rfq_operation_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqOperation")) {
        Rf_error("it must be a handle of the type RfqOperation");
    }
    free_RfqOperation(handle);
    return R_NilValue;
}

static void free_RfqOutputs(SEXP owner) {
    RfqOutputs *content = (RfqOutputs *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_outputs_free(content);
}

static SEXP C_rfq_outputs_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqOutputs")) {
        Rf_error("it must be a handle of the type RfqOutputs");
    }
    free_RfqOutputs(handle);
    return R_NilValue;
}

static void free_RfqQbloxCluster(SEXP owner) {
    RfqQbloxCluster *content = (RfqQbloxCluster *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_qblox_close(content);
}

static SEXP C_rfq_qblox_close(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqQbloxCluster")) {
        Rf_error("it must be a handle of the type RfqQbloxCluster");
    }
    free_RfqQbloxCluster(handle);
    return R_NilValue;
}

static void free_RfqRampControl(SEXP owner) {
    RfqRampControl *content = (RfqRampControl *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_ramp_control_free(content);
}

static SEXP C_rfq_ramp_control_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqRampControl")) {
        Rf_error("it must be a handle of the type RfqRampControl");
    }
    free_RfqRampControl(handle);
    return R_NilValue;
}

static void free_RfqResults(SEXP owner) {
    RfqResults *content = (RfqResults *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_results_free(content);
}

static SEXP C_rfq_results_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqResults")) {
        Rf_error("it must be a handle of the type RfqResults");
    }
    free_RfqResults(handle);
    return R_NilValue;
}

static void free_RfqSchedule(SEXP owner) {
    RfqSchedule *content = (RfqSchedule *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_schedule_free(content);
}

static SEXP C_rfq_schedule_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqSchedule")) {
        Rf_error("it must be a handle of the type RfqSchedule");
    }
    free_RfqSchedule(handle);
    return R_NilValue;
}

static void free_RfqScheduleBuilder(SEXP owner) {
    RfqScheduleBuilder *content = (RfqScheduleBuilder *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_schedule_builder_free(content);
}

static SEXP C_rfq_schedule_builder_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqScheduleBuilder")) {
        Rf_error("it must be a handle of the type RfqScheduleBuilder");
    }
    free_RfqScheduleBuilder(handle);
    return R_NilValue;
}

static void free_RfqSequence(SEXP owner) {
    RfqSequence *content = (RfqSequence *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_sequence_free(content);
}

static SEXP C_rfq_sequence_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqSequence")) {
        Rf_error("it must be a handle of the type RfqSequence");
    }
    free_RfqSequence(handle);
    return R_NilValue;
}

static void free_RfqSequencerReport(SEXP owner) {
    RfqSequencerReport *content = (RfqSequencerReport *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_sequencer_report_free(content);
}

static SEXP C_rfq_sequencer_report_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqSequencerReport")) {
        Rf_error("it must be a handle of the type RfqSequencerReport");
    }
    free_RfqSequencerReport(handle);
    return R_NilValue;
}

static void free_RfqSpiRack(SEXP owner) {
    RfqSpiRack *content = (RfqSpiRack *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_spi_rack_close(content);
}

static SEXP C_rfq_spi_rack_close(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqSpiRack")) {
        Rf_error("it must be a handle of the type RfqSpiRack");
    }
    free_RfqSpiRack(handle);
    return R_NilValue;
}

static void free_RfqTimedSchedule(SEXP owner) {
    RfqTimedSchedule *content = (RfqTimedSchedule *)R_ExternalPtrAddr(owner);
    R_ClearExternalPtr(owner);
    rfq_timed_schedule_free(content);
}

static SEXP C_rfq_timed_schedule_free(SEXP handle) {
    if (TYPEOF(handle) != EXTPTRSXP || R_ExternalPtrTag(handle) != Rf_install("RfqTimedSchedule")) {
        Rf_error("it must be a handle of the type RfqTimedSchedule");
    }
    free_RfqTimedSchedule(handle);
    return R_NilValue;
}

static SEXP C_rfq_acquisitions_get(SEXP acquisitions_value, SEXP index_value) {
    RfqAcquisitions *acquisitions_native = read_handle(acquisitions_value, "acquisitions", "RfqAcquisitions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqAcquisition acquisition_native;
    memset(&acquisition_native, 0, sizeof(acquisition_native));
    RfqStatus status = rfq_acquisitions_get(acquisitions_native, index_native, &acquisition_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqAcquisition(&acquisition_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_acquisitions_get_count(SEXP acquisitions_value) {
    RfqAcquisitions *acquisitions_native = read_handle(acquisitions_value, "acquisitions", "RfqAcquisitions");
    size_t count_native = 0;
    RfqStatus status = rfq_acquisitions_get_count(acquisitions_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_channels_get(SEXP channels_value) {
    RfqChannels *channels_native = read_handle(channels_value, "channels", "RfqChannels");
    RfqChannelMap map_native;
    memset(&map_native, 0, sizeof(map_native));
    RfqStatus status = rfq_channels_get(channels_native, &map_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqChannelMap(&map_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_cluster_instructions_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqClusterInstructions *instructions_native = NULL;
    SEXP instructions_owner = PROTECT(make_owner("RfqClusterInstructions", free_RfqClusterInstructions));
    RfqStatus status = rfq_cluster_instructions_read(text_native, format_native, &instructions_native);
    R_SetExternalPtrAddr(instructions_owner, instructions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(instructions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_cluster_instructions_to_json(SEXP instructions_value) {
    RfqClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "RfqClusterInstructions");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_cluster_instructions_to_json(instructions_native, &json_native);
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

static SEXP C_rfq_compile(SEXP qasm_value, SEXP device_value, SEXP hardware_value, SEXP repetitions_value, SEXP options_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    RfqDeviceConfig *device_native = read_handle(device_value, "device", "RfqDeviceConfig");
    RfqHardwareConfig *hardware_native = read_handle(hardware_value, "hardware", "RfqHardwareConfig");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    RfqCompiledInstructions *compiled_native = NULL;
    SEXP compiled_owner = PROTECT(make_owner("RfqCompiledInstructions", free_RfqCompiledInstructions));
    RfqStatus status = rfq_compile(qasm_native, device_native, hardware_native, repetitions_native, options_native, &compiled_native);
    R_SetExternalPtrAddr(compiled_owner, compiled_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(compiled_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_compile_to_device(SEXP schedule_value, SEXP device_value) {
    RfqSchedule *schedule_native = read_handle(schedule_value, "schedule", "RfqSchedule");
    RfqDeviceConfig *device_native = read_handle(device_value, "device", "RfqDeviceConfig");
    RfqTimedSchedule *timed_native = NULL;
    SEXP timed_owner = PROTECT(make_owner("RfqTimedSchedule", free_RfqTimedSchedule));
    RfqStatus status = rfq_compile_to_device(schedule_native, device_native, &timed_native);
    R_SetExternalPtrAddr(timed_owner, timed_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(timed_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_compiled_instructions_get_cluster(SEXP compiled_value, SEXP name_value) {
    RfqCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "RfqCompiledInstructions");
    const char *name_native = read_text_or_null(name_value, "name");
    RfqClusterInstructions *instructions_native = NULL;
    SEXP instructions_owner = PROTECT(make_owner("RfqClusterInstructions", free_RfqClusterInstructions));
    RfqStatus status = rfq_compiled_instructions_get_cluster(compiled_native, name_native, &instructions_native);
    R_SetExternalPtrAddr(instructions_owner, instructions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(instructions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_compiled_instructions_get_generic(SEXP compiled_value, SEXP index_value) {
    RfqCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "RfqCompiledInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    double value_native = 0;
    RfqStatus status = rfq_compiled_instructions_get_generic(compiled_native, index_native, &name_native, &value_native);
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

static SEXP C_rfq_compiled_instructions_get_generic_count(SEXP compiled_value) {
    RfqCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "RfqCompiledInstructions");
    size_t count_native = 0;
    RfqStatus status = rfq_compiled_instructions_get_generic_count(compiled_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_compiled_instructions_get_name(SEXP compiled_value, SEXP index_value) {
    RfqCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "RfqCompiledInstructions");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    const char *name_native = NULL;
    RfqStatus status = rfq_compiled_instructions_get_name(compiled_native, index_native, &name_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(name_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_compiled_instructions_get_name_count(SEXP compiled_value) {
    RfqCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "RfqCompiledInstructions");
    size_t count_native = 0;
    RfqStatus status = rfq_compiled_instructions_get_name_count(compiled_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_compiled_instructions_to_json(SEXP compiled_value) {
    RfqCompiledInstructions *compiled_native = read_handle(compiled_value, "compiled", "RfqCompiledInstructions");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_compiled_instructions_to_json(compiled_native, &json_native);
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

static SEXP C_rfq_compute_outputs(SEXP qasm_value, SEXP options_value, SEXP results_value, SEXP repetitions_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    const RfqAcquisitionResult *results_native = read_RfqAcquisitionResult_array(results_value, "results");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(results_value);
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    RfqOutputs *outputs_native = NULL;
    SEXP outputs_owner = PROTECT(make_owner("RfqOutputs", free_RfqOutputs));
    RfqStatus status = rfq_compute_outputs(qasm_native, options_native, results_native, count_native, repetitions_native, &outputs_native);
    R_SetExternalPtrAddr(outputs_owner, outputs_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(outputs_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_conversion_options_add_bools(SEXP options_value, SEXP name_value, SEXP values_value, SEXP dimensions_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const bool *values_native = read_bool_array(values_value, "values");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(values_value);
    const size_t *dimensions_native = read_size_array(dimensions_value, "dimensions");
    size_t dimension_count_native = 0;
    dimension_count_native = (size_t)Rf_xlength(dimensions_value);
    RfqStatus status = rfq_conversion_options_add_bools(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_conversion_options_add_floats(SEXP options_value, SEXP name_value, SEXP values_value, SEXP dimensions_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const double *values_native = read_double_array(values_value, "values");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(values_value);
    const size_t *dimensions_native = read_size_array(dimensions_value, "dimensions");
    size_t dimension_count_native = 0;
    dimension_count_native = (size_t)Rf_xlength(dimensions_value);
    RfqStatus status = rfq_conversion_options_add_floats(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_conversion_options_add_include(SEXP options_value, SEXP name_value, SEXP text_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const char *text_native = read_text_or_null(text_value, "text");
    RfqStatus status = rfq_conversion_options_add_include(options_native, name_native, text_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_conversion_options_add_integers(SEXP options_value, SEXP name_value, SEXP values_value, SEXP dimensions_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    const char *name_native = read_text_or_null(name_value, "name");
    const int64_t *values_native = read_int64_array(values_value, "values");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(values_value);
    const size_t *dimensions_native = read_size_array(dimensions_value, "dimensions");
    size_t dimension_count_native = 0;
    dimension_count_native = (size_t)Rf_xlength(dimensions_value);
    RfqStatus status = rfq_conversion_options_add_integers(options_native, name_native, values_native, count_native, dimensions_native, dimension_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_conversion_options_new(void) {
    RfqConversionOptions *options_native = NULL;
    SEXP options_owner = PROTECT(make_owner("RfqConversionOptions", free_RfqConversionOptions));
    RfqStatus status = rfq_conversion_options_new(&options_native);
    R_SetExternalPtrAddr(options_owner, options_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(options_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_conversion_options_set_device(SEXP options_value, SEXP device_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    RfqDeviceConfig *device_native = read_handle(device_value, "device", "RfqDeviceConfig");
    RfqStatus status = rfq_conversion_options_set_device(options_native, device_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_conversion_options_set_loop_strategy(SEXP options_value, SEXP strategy_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    uint32_t strategy_native = (uint32_t)read_whole(get_only(strategy_value, "strategy"), 0, "strategy", 0, UINT32_MAX);
    RfqStatus status = rfq_conversion_options_set_loop_strategy(options_native, strategy_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_conversion_options_set_max_operations(SEXP options_value, SEXP max_operations_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    uint64_t max_operations_native = (uint64_t)read_whole(get_only(max_operations_value, "max_operations"), 0, "max_operations", 0, MAX_WHOLE);
    RfqStatus status = rfq_conversion_options_set_max_operations(options_native, max_operations_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_conversion_options_set_time_step(SEXP options_value, SEXP time_step_value) {
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    double time_step_native = read_number(get_only(time_step_value, "time_step"), 0, "time_step");
    RfqStatus status = rfq_conversion_options_set_time_step(options_native, time_step_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_convert_to_schedule(SEXP qasm_value, SEXP options_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    RfqSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("RfqSchedule", free_RfqSchedule));
    RfqStatus status = rfq_convert_to_schedule(qasm_native, options_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_device_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqDeviceConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("RfqDeviceConfig", free_RfqDeviceConfig));
    RfqStatus status = rfq_device_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_device_config_to_json(SEXP config_value) {
    RfqDeviceConfig *config_native = read_handle(config_value, "config", "RfqDeviceConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_device_config_to_json(config_native, &json_native);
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

static SEXP C_rfq_get_version(void) {
    char *version_native = NULL;
    SEXP version_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_get_version(&version_native);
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

static SEXP C_rfq_hardware_config_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqHardwareConfig *config_native = NULL;
    SEXP config_owner = PROTECT(make_owner("RfqHardwareConfig", free_RfqHardwareConfig));
    RfqStatus status = rfq_hardware_config_read(text_native, format_native, &config_native);
    R_SetExternalPtrAddr(config_owner, config_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(config_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_hardware_config_to_json(SEXP config_value) {
    RfqHardwareConfig *config_native = read_handle(config_value, "config", "RfqHardwareConfig");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_hardware_config_to_json(config_native, &json_native);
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

static SEXP C_rfq_numbers_get(SEXP numbers_value) {
    RfqNumbers *numbers_native = read_handle(numbers_value, "numbers", "RfqNumbers");
    const uint64_t *values_native = NULL;
    size_t length_native = 0;
    RfqStatus status = rfq_numbers_get(numbers_native, &values_native, &length_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_uint64_array(values_native, length_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_operation_conditional(SEXP body_value, SEXP labels_value, SEXP operator_value) {
    RfqOperation *body_native = read_handle(body_value, "body", "RfqOperation");
    const char *const *labels_native = read_text_array(labels_value, "labels");
    size_t label_count_native = 0;
    label_count_native = (size_t)Rf_xlength(labels_value);
    uint32_t operator_native = (uint32_t)read_whole(get_only(operator_value, "operator"), 0, "operator", 0, UINT32_MAX);
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_conditional(body_native, labels_native, label_count_native, operator_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_conditional_reset(SEXP qubit_value, SEXP acq_label_value, SEXP average_segment_repetitions_value) {
    const char *qubit_native = read_text_or_null(qubit_value, "qubit");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_conditional_reset(qubit_native, acq_label_native, average_segment_repetitions_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_drag_pulse(SEXP amplitude_value, SEXP beta_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP sigma_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double beta_native = read_number(get_only(beta_value, "beta"), 0, "beta");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const double *sigma_native = read_double_array(get_only_or_null(sigma_value, "sigma"), "sigma");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_drag_pulse(amplitude_native, beta_native, duration_native, port_native, clock_native, sigma_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_gate(SEXP gate_value, SEXP qubits_value, SEXP overrides_value) {
    RfqGate gate_native = read_RfqGate(get_only(gate_value, "gate"), 0, "gate");
    const char *const *qubits_native = read_text_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const RfqDeviceOverride *overrides_native = read_RfqDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_gate(gate_native, qubits_native, qubit_count_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_gauss_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP sigma_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const double *sigma_native = read_double_array(get_only_or_null(sigma_value, "sigma"), "sigma");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_gauss_pulse(amplitude_native, duration_native, port_native, clock_native, sigma_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_idle_pulse(SEXP duration_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_idle_pulse(duration_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_iq_integration(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP weights_a_value, SEXP weights_b_value, SEXP average_segment_repetitions_value) {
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
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_iq_integration(port_native, clock_native, duration_native, acq_label_native, weights_a_native, weights_b_native, weights_count_native, average_segment_repetitions_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_loop(SEXP body_value, SEXP repetitions_value, SEXP strategy_value) {
    RfqOperation *body_native = read_handle(body_value, "body", "RfqOperation");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    uint32_t strategy_native = (uint32_t)read_whole(get_only(strategy_value, "strategy"), 0, "strategy", 0, UINT32_MAX);
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_loop(body_native, repetitions_native, strategy_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_marker_pulse(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_marker_pulse(duration_native, port_native, clock_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_measure(SEXP qubits_value, SEXP acq_label_value, SEXP acq_protocol_value, SEXP average_segment_repetitions_value, SEXP feedback_trigger_label_value, SEXP overrides_value) {
    const char *const *qubits_native = read_text_array(qubits_value, "qubits");
    size_t qubit_count_native = 0;
    qubit_count_native = (size_t)Rf_xlength(qubits_value);
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const char *acq_protocol_native = read_text_or_null(acq_protocol_value, "acq_protocol");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    const char *feedback_trigger_label_native = read_text_or_null(feedback_trigger_label_value, "feedback_trigger_label");
    const RfqDeviceOverride *overrides_native = read_RfqDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_measure(qubits_native, qubit_count_native, acq_label_native, acq_protocol_native, average_segment_repetitions_native, feedback_trigger_label_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_numerical_pulse(SEXP samples_value, SEXP t_samples_value, SEXP port_value, SEXP clock_value, SEXP amplitude_value, SEXP interpolation_value, SEXP phase_value) {
    const RfqComplex *samples_native = read_RfqComplex_array(samples_value, "samples");
    const double *t_samples_native = read_double_array(t_samples_value, "t_samples");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(samples_value);
    count_native = share_length(count_native, t_samples_value, "count");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const RfqComplex *amplitude_native = read_RfqComplex_or_null(amplitude_value, "amplitude");
    uint32_t interpolation_native = (uint32_t)read_whole(get_only(interpolation_value, "interpolation"), 0, "interpolation", 0, UINT32_MAX);
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_numerical_pulse(samples_native, t_samples_native, count_native, port_native, clock_native, amplitude_native, interpolation_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_ramp_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_ramp_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_read_clock_phase(SEXP clock_value, SEXP reading_value) {
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *reading_native = read_text_or_null(reading_value, "reading");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_read_clock_phase(clock_native, reading_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_reset_clock_phase(SEXP clock_value) {
    const char *clock_native = read_text_or_null(clock_value, "clock");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_reset_clock_phase(clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_rxy(SEXP theta_value, SEXP phi_value, SEXP qubit_value, SEXP overrides_value) {
    double theta_native = read_number(get_only(theta_value, "theta"), 0, "theta");
    double phi_native = read_number(get_only(phi_value, "phi"), 0, "phi");
    const char *qubit_native = read_text_or_null(qubit_value, "qubit");
    const RfqDeviceOverride *overrides_native = read_RfqDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_rxy(theta_native, phi_native, qubit_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_rz(SEXP theta_value, SEXP qubit_value, SEXP overrides_value) {
    double theta_native = read_number(get_only(theta_value, "theta"), 0, "theta");
    const char *qubit_native = read_text_or_null(qubit_value, "qubit");
    const RfqDeviceOverride *overrides_native = read_RfqDeviceOverride_array(overrides_value, "overrides");
    size_t override_count_native = 0;
    override_count_native = (size_t)Rf_xlength(overrides_value);
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_rz(theta_native, qubit_native, overrides_native, override_count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_schedule(SEXP schedule_value) {
    RfqSchedule *schedule_native = read_handle(schedule_value, "schedule", "RfqSchedule");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_schedule(schedule_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_set_clock_frequency(SEXP clock_value, SEXP frequency_value) {
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const double *frequency_native = read_double_array(get_only_or_null(frequency_value, "frequency"), "frequency");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_set_clock_frequency(clock_native, frequency_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_set_clock_phase(SEXP phase_value, SEXP clock_value) {
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_set_clock_phase(phase_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_set_clock_phase_by_readings(SEXP phase_value, SEXP clock_value, SEXP names_value, SEXP factors_value) {
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *const *names_native = read_text_array(names_value, "names");
    const double *factors_native = read_double_array(factors_value, "factors");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(names_value);
    count_native = share_length(count_native, factors_value, "count");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_set_clock_phase_by_readings(phase_native, clock_native, names_native, factors_native, count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_shift_clock_phase(SEXP phase_shift_value, SEXP clock_value) {
    double phase_shift_native = read_number(get_only(phase_shift_value, "phase_shift"), 0, "phase_shift");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_shift_clock_phase(phase_shift_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_shift_clock_phase_by_readings(SEXP phase_shift_value, SEXP clock_value, SEXP names_value, SEXP factors_value) {
    double phase_shift_native = read_number(get_only(phase_shift_value, "phase_shift"), 0, "phase_shift");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *const *names_native = read_text_array(names_value, "names");
    const double *factors_native = read_double_array(factors_value, "factors");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(names_value);
    count_native = share_length(count_native, factors_value, "count");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_shift_clock_phase_by_readings(phase_shift_native, clock_native, names_native, factors_native, count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_soft_square_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP phase_value) {
    double amplitude_native = read_number(get_only(amplitude_value, "amplitude"), 0, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_soft_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_square_pulse(SEXP amplitude_value, SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP phase_value) {
    RfqComplex amplitude_native = read_RfqComplex(amplitude_value, "amplitude");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double phase_native = read_number(get_only(phase_value, "phase"), 0, "phase");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_square_pulse(amplitude_native, duration_native, port_native, clock_native, phase_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_stepped(SEXP operation_value, SEXP step_value) {
    RfqOperation *operation_native = read_handle(operation_value, "operation", "RfqOperation");
    double step_native = read_number(get_only(step_value, "step"), 0, "step");
    RfqOperation *stepped_native = NULL;
    SEXP stepped_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_stepped(operation_native, step_native, &stepped_native);
    R_SetExternalPtrAddr(stepped_owner, stepped_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(stepped_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_stretch_delay(SEXP duration_value, SEXP names_value, SEXP factors_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *const *names_native = read_text_array(names_value, "names");
    const double *factors_native = read_double_array(factors_value, "factors");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(names_value);
    count_native = share_length(count_native, factors_value, "count");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_stretch_delay(duration_native, names_native, factors_native, count_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_synchronize(void) {
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_synchronize(&operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_thresholded_iq_integration(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP acq_rotation_value, SEXP acq_threshold_value, SEXP average_segment_repetitions_value, SEXP feedback_trigger_label_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    double acq_rotation_native = read_number(get_only(acq_rotation_value, "acq_rotation"), 0, "acq_rotation");
    double acq_threshold_native = read_number(get_only(acq_threshold_value, "acq_threshold"), 0, "acq_threshold");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    const char *feedback_trigger_label_native = read_text_or_null(feedback_trigger_label_value, "feedback_trigger_label");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_thresholded_iq_integration(port_native, clock_native, duration_native, acq_label_native, acq_rotation_native, acq_threshold_native, average_segment_repetitions_native, feedback_trigger_label_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_thresholded_trigger_count(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP threshold_value, SEXP feedback_trigger_condition_value, SEXP acq_label_value, SEXP average_segment_repetitions_value, SEXP feedback_trigger_label_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    uint32_t threshold_native = (uint32_t)read_whole(get_only(threshold_value, "threshold"), 0, "threshold", 0, UINT32_MAX);
    uint32_t feedback_trigger_condition_native = (uint32_t)read_whole(get_only(feedback_trigger_condition_value, "feedback_trigger_condition"), 0, "feedback_trigger_condition", 0, UINT32_MAX);
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    const char *feedback_trigger_label_native = read_text_or_null(feedback_trigger_label_value, "feedback_trigger_label");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_thresholded_trigger_count(port_native, clock_native, duration_native, threshold_native, feedback_trigger_condition_native, acq_label_native, average_segment_repetitions_native, feedback_trigger_label_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_timestamp(SEXP port_value, SEXP clock_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_timestamp(port_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_timetag(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP acq_label_value, SEXP average_segment_repetitions_value, SEXP time_source_value, SEXP time_ref_value, SEXP time_ref_port_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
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
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_timetag(duration_native, port_native, clock_native, acq_label_native, average_segment_repetitions_native, time_source_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_timetag_trace(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP acq_label_value, SEXP time_ref_value, SEXP time_ref_port_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    uint32_t time_ref_native = (uint32_t)read_whole(get_only(time_ref_value, "time_ref"), 0, "time_ref", 0, UINT32_MAX);
    const char *time_ref_port_native = read_text_or_null(time_ref_port_value, "time_ref_port");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_timetag_trace(duration_native, port_native, clock_native, acq_label_native, time_ref_native, time_ref_port_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_trace(SEXP duration_value, SEXP port_value, SEXP clock_value, SEXP acq_label_value) {
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_trace(duration_native, port_native, clock_native, acq_label_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_trigger_count(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP average_segment_repetitions_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    const bool *average_segment_repetitions_native = read_bool_array(get_only_or_null(average_segment_repetitions_value, "average_segment_repetitions"), "average_segment_repetitions");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_trigger_count(port_native, clock_native, duration_native, acq_label_native, average_segment_repetitions_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_trigger_count_distribution(SEXP port_value, SEXP clock_value, SEXP duration_value, SEXP acq_label_value, SEXP fine_start_delay_value, SEXP fine_end_delay_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    const char *acq_label_native = read_text_or_null(acq_label_value, "acq_label");
    double fine_start_delay_native = read_number(get_only(fine_start_delay_value, "fine_start_delay"), 0, "fine_start_delay");
    double fine_end_delay_native = read_number(get_only(fine_end_delay_value, "fine_end_delay"), 0, "fine_end_delay");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_trigger_count_distribution(port_native, clock_native, duration_native, acq_label_native, fine_start_delay_native, fine_end_delay_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_operation_voltage_offset(SEXP offset_path_i_value, SEXP offset_path_q_value, SEXP port_value, SEXP clock_value) {
    double offset_path_i_native = read_number(get_only(offset_path_i_value, "offset_path_i"), 0, "offset_path_i");
    double offset_path_q_native = read_number(get_only(offset_path_q_value, "offset_path_q"), 0, "offset_path_q");
    const char *port_native = read_text_or_null(port_value, "port");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    RfqOperation *operation_native = NULL;
    SEXP operation_owner = PROTECT(make_owner("RfqOperation", free_RfqOperation));
    RfqStatus status = rfq_operation_voltage_offset(offset_path_i_native, offset_path_q_native, port_native, clock_native, &operation_native);
    R_SetExternalPtrAddr(operation_owner, operation_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(operation_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_outputs_get(SEXP outputs_value, SEXP index_value) {
    RfqOutputs *outputs_native = read_handle(outputs_value, "outputs", "RfqOutputs");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqOutput output_native;
    memset(&output_native, 0, sizeof(output_native));
    RfqStatus status = rfq_outputs_get(outputs_native, index_native, &output_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqOutput(&output_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_outputs_get_count(SEXP outputs_value) {
    RfqOutputs *outputs_native = read_handle(outputs_value, "outputs", "RfqOutputs");
    size_t count_native = 0;
    RfqStatus status = rfq_outputs_get_count(outputs_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_qasm_inspect(SEXP qasm_value, SEXP options_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    RfqConversionOptions *options_native = read_handle(options_value, "options", "RfqConversionOptions");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_qasm_inspect(qasm_native, options_native, &json_native);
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

static SEXP C_rfq_qasm_parse(SEXP qasm_value) {
    const char *qasm_native = read_text_or_null(qasm_value, "qasm");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_qasm_parse(qasm_native, &json_native);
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

static SEXP C_rfq_qblox_arm(SEXP cluster_value, SEXP instructions_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "RfqClusterInstructions");
    RfqStatus status = rfq_qblox_arm(cluster_native, instructions_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_arm_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqStatus status = rfq_qblox_arm_sequencer(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_check_error_queue(SEXP cluster_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqStatus status = rfq_qblox_check_error_queue(cluster_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_compile(SEXP schedule_value, SEXP hardware_value) {
    RfqTimedSchedule *schedule_native = read_handle(schedule_value, "schedule", "RfqTimedSchedule");
    RfqHardwareConfig *hardware_native = read_handle(hardware_value, "hardware", "RfqHardwareConfig");
    RfqCompiledInstructions *compiled_native = NULL;
    SEXP compiled_owner = PROTECT(make_owner("RfqCompiledInstructions", free_RfqCompiledInstructions));
    RfqStatus status = rfq_qblox_compile(schedule_native, hardware_native, &compiled_native);
    R_SetExternalPtrAddr(compiled_owner, compiled_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(compiled_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_connect(SEXP address_value, SEXP timeout_ms_value) {
    const char *address_native = read_text_or_null(address_value, "address");
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    RfqQbloxCluster *cluster_native = NULL;
    SEXP cluster_owner = PROTECT(make_owner("RfqQbloxCluster", free_RfqQbloxCluster));
    RfqStatus status = rfq_qblox_connect(address_native, timeout_ms_native, &cluster_native);
    R_SetExternalPtrAddr(cluster_owner, cluster_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(cluster_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_delete_acquisition_data(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqStatus status = rfq_qblox_delete_acquisition_data(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_get_acquisition_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqChannels *channels_native = NULL;
    SEXP channels_owner = PROTECT(make_owner("RfqChannels", free_RfqChannels));
    RfqStatus status = rfq_qblox_get_acquisition_channel_map(cluster_native, slot_native, sequencer_native, &channels_native);
    R_SetExternalPtrAddr(channels_owner, channels_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(channels_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_get_acquisitions(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqAcquisitions *acquisitions_native = NULL;
    SEXP acquisitions_owner = PROTECT(make_owner("RfqAcquisitions", free_RfqAcquisitions));
    RfqStatus status = rfq_qblox_get_acquisitions(cluster_native, slot_native, sequencer_native, &acquisitions_native);
    R_SetExternalPtrAddr(acquisitions_owner, acquisitions_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(acquisitions_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_get_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqChannels *channels_native = NULL;
    SEXP channels_owner = PROTECT(make_owner("RfqChannels", free_RfqChannels));
    RfqStatus status = rfq_qblox_get_channel_map(cluster_native, slot_native, sequencer_native, &channels_native);
    R_SetExternalPtrAddr(channels_owner, channels_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(channels_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_get_identity(SEXP cluster_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqIdentity identity_native;
    memset(&identity_native, 0, sizeof(identity_native));
    RfqStatus status = rfq_qblox_get_identity(cluster_native, &identity_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqIdentity(&identity_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_qblox_get_io_channel_config(SEXP cluster_value, SEXP slot_value, SEXP channel_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t channel_native = (uint32_t)read_whole(get_only(channel_value, "channel"), 0, "channel", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_qblox_get_io_channel_config(cluster_native, slot_native, channel_native, &json_native);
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

static SEXP C_rfq_qblox_get_io_channel_scope_data(SEXP cluster_value, SEXP slot_value, SEXP channel_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t channel_native = (uint32_t)read_whole(get_only(channel_value, "channel"), 0, "channel", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_qblox_get_io_channel_scope_data(cluster_native, slot_native, channel_native, &json_native);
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

static SEXP C_rfq_qblox_get_module(SEXP cluster_value, SEXP index_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqModule module_native;
    memset(&module_native, 0, sizeof(module_native));
    RfqStatus status = rfq_qblox_get_module(cluster_native, index_native, &module_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqModule(&module_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_qblox_get_module_count(SEXP cluster_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    size_t count_native = 0;
    RfqStatus status = rfq_qblox_get_module_count(cluster_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_qblox_get_module_parameter(SEXP cluster_value, SEXP slot_value, SEXP parameter_value, SEXP index_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    RfqModuleParameter parameter_native = read_RfqModuleParameter(get_only(parameter_value, "parameter"), 0, "parameter");
    uint32_t index_native = (uint32_t)read_whole(get_only(index_value, "index"), 0, "index", 0, UINT32_MAX);
    double value_native = 0;
    RfqStatus status = rfq_qblox_get_module_parameter(cluster_native, slot_native, parameter_native, index_native, &value_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(value_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_qblox_get_results(SEXP cluster_value, SEXP instructions_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "RfqClusterInstructions");
    RfqResults *results_native = NULL;
    SEXP results_owner = PROTECT(make_owner("RfqResults", free_RfqResults));
    RfqStatus status = rfq_qblox_get_results(cluster_native, instructions_native, &results_native);
    R_SetExternalPtrAddr(results_owner, results_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(results_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_get_scope_config(SEXP cluster_value, SEXP slot_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_qblox_get_scope_config(cluster_native, slot_native, &json_native);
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

static SEXP C_rfq_qblox_get_sequencer_config(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_qblox_get_sequencer_config(cluster_native, slot_native, sequencer_native, &json_native);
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

static SEXP C_rfq_qblox_get_sequencer_status(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqSequencerReport *report_native = NULL;
    SEXP report_owner = PROTECT(make_owner("RfqSequencerReport", free_RfqSequencerReport));
    RfqStatus status = rfq_qblox_get_sequencer_status(cluster_native, slot_native, sequencer_native, &report_native);
    R_SetExternalPtrAddr(report_owner, report_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(report_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_join_bits(SEXP results_value, SEXP register_value) {
    const RfqAcquisitionResult *results_native = read_RfqAcquisitionResult_array(results_value, "results");
    size_t count_native = 0;
    count_native = (size_t)Rf_xlength(results_value);
    const char *register_native = read_text_or_null(register_value, "register");
    RfqNumbers *numbers_native = NULL;
    SEXP numbers_owner = PROTECT(make_owner("RfqNumbers", free_RfqNumbers));
    RfqStatus status = rfq_qblox_join_bits(results_native, count_native, register_native, &numbers_native);
    R_SetExternalPtrAddr(numbers_owner, numbers_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(numbers_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_qblox_prepare(SEXP cluster_value, SEXP instructions_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "RfqClusterInstructions");
    RfqStatus status = rfq_qblox_prepare(cluster_native, instructions_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_set_acquisition_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP map_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const RfqChannelMap *map_native = read_RfqChannelMap_or_null(map_value, "map");
    RfqStatus status = rfq_qblox_set_acquisition_channel_map(cluster_native, slot_native, sequencer_native, map_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_set_channel_map(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP map_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const RfqChannelMap *map_native = read_RfqChannelMap_or_null(map_value, "map");
    RfqStatus status = rfq_qblox_set_channel_map(cluster_native, slot_native, sequencer_native, map_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_set_module_parameter(SEXP cluster_value, SEXP slot_value, SEXP parameter_value, SEXP index_value, SEXP value_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    RfqModuleParameter parameter_native = read_RfqModuleParameter(get_only(parameter_value, "parameter"), 0, "parameter");
    uint32_t index_native = (uint32_t)read_whole(get_only(index_value, "index"), 0, "index", 0, UINT32_MAX);
    double value_native = read_number(get_only(value_value, "value"), 0, "value");
    RfqStatus status = rfq_qblox_set_module_parameter(cluster_native, slot_native, parameter_native, index_native, value_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_set_reference_source(SEXP cluster_value, SEXP is_internal_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    bool is_internal_native = read_flag(get_only(is_internal_value, "is_internal"), 0, "is_internal");
    RfqStatus status = rfq_qblox_set_reference_source(cluster_native, is_internal_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_start(SEXP cluster_value, SEXP instructions_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "RfqClusterInstructions");
    RfqStatus status = rfq_qblox_start(cluster_native, instructions_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_start_all_sequencers(SEXP cluster_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqStatus status = rfq_qblox_start_all_sequencers(cluster_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_start_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqStatus status = rfq_qblox_start_sequencer(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_stop_all_sequencers(SEXP cluster_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqStatus status = rfq_qblox_stop_all_sequencers(cluster_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_stop_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqStatus status = rfq_qblox_stop_sequencer(cluster_native, slot_native, sequencer_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_store_scope_acquisition(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP name_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const char *name_native = read_text_or_null(name_value, "name");
    RfqStatus status = rfq_qblox_store_scope_acquisition(cluster_native, slot_native, sequencer_native, name_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_update_io_channel_config(SEXP cluster_value, SEXP slot_value, SEXP channel_value, SEXP changes_json_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t channel_native = (uint32_t)read_whole(get_only(channel_value, "channel"), 0, "channel", 0, UINT32_MAX);
    const char *changes_json_native = read_text_or_null(changes_json_value, "changes_json");
    RfqStatus status = rfq_qblox_update_io_channel_config(cluster_native, slot_native, channel_native, changes_json_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_update_scope_config(SEXP cluster_value, SEXP slot_value, SEXP changes_json_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    const char *changes_json_native = read_text_or_null(changes_json_value, "changes_json");
    RfqStatus status = rfq_qblox_update_scope_config(cluster_native, slot_native, changes_json_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_update_sequencer_config(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP changes_json_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    const char *changes_json_native = read_text_or_null(changes_json_value, "changes_json");
    RfqStatus status = rfq_qblox_update_sequencer_config(cluster_native, slot_native, sequencer_native, changes_json_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_upload_sequence(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP sequence_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    RfqSequence *sequence_native = read_handle(sequence_value, "sequence", "RfqSequence");
    RfqStatus status = rfq_qblox_upload_sequence(cluster_native, slot_native, sequencer_native, sequence_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_wait_done(SEXP cluster_value, SEXP instructions_value, SEXP timeout_ms_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    RfqClusterInstructions *instructions_native = read_handle(instructions_value, "instructions", "RfqClusterInstructions");
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    RfqStatus status = rfq_qblox_wait_done(cluster_native, instructions_native, timeout_ms_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_qblox_wait_for_sequencer(SEXP cluster_value, SEXP slot_value, SEXP sequencer_value, SEXP timeout_ms_value) {
    RfqQbloxCluster *cluster_native = read_handle(cluster_value, "cluster", "RfqQbloxCluster");
    uint32_t slot_native = (uint32_t)read_whole(get_only(slot_value, "slot"), 0, "slot", 0, UINT32_MAX);
    uint32_t sequencer_native = (uint32_t)read_whole(get_only(sequencer_value, "sequencer"), 0, "sequencer", 0, UINT32_MAX);
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    RfqSequencerReport *report_native = NULL;
    SEXP report_owner = PROTECT(make_owner("RfqSequencerReport", free_RfqSequencerReport));
    RfqStatus status = rfq_qblox_wait_for_sequencer(cluster_native, slot_native, sequencer_native, timeout_ms_native, &report_native);
    R_SetExternalPtrAddr(report_owner, report_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(report_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_ramp_control_is_ramping(SEXP control_value) {
    RfqRampControl *control_native = read_handle(control_value, "control", "RfqRampControl");
    bool is_ramping_native = 0;
    RfqStatus status = rfq_ramp_control_is_ramping(control_native, &is_ramping_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarLogical(is_ramping_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_ramp_control_stop(SEXP control_value) {
    RfqRampControl *control_native = read_handle(control_value, "control", "RfqRampControl");
    RfqStatus status = rfq_ramp_control_stop(control_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_results_get(SEXP results_value, SEXP index_value) {
    RfqResults *results_native = read_handle(results_value, "results", "RfqResults");
    size_t index_native = (size_t)read_whole(get_only(index_value, "index"), 0, "index", 0, MAX_WHOLE);
    RfqAcquisitionResult result_native;
    memset(&result_native, 0, sizeof(result_native));
    RfqStatus status = rfq_results_get(results_native, index_native, &result_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqAcquisitionResult(&result_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_results_get_count(SEXP results_value) {
    RfqResults *results_native = read_handle(results_value, "results", "RfqResults");
    size_t count_native = 0;
    RfqStatus status = rfq_results_get_count(results_native, &count_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(get_exact((double)count_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_schedule_builder_add(SEXP builder_value, SEXP operation_value, SEXP placement_value, SEXP constraints_value) {
    RfqScheduleBuilder *builder_native = read_handle(builder_value, "builder", "RfqScheduleBuilder");
    RfqOperation *operation_native = read_handle(operation_value, "operation", "RfqOperation");
    const RfqPlacement *placement_native = read_RfqPlacement_or_null(placement_value, "placement");
    const RfqTimingConstraint *constraints_native = read_RfqTimingConstraint_array(constraints_value, "constraints");
    size_t constraint_count_native = 0;
    constraint_count_native = (size_t)Rf_xlength(constraints_value);
    RfqStatus status = rfq_schedule_builder_add(builder_native, operation_native, placement_native, constraints_native, constraint_count_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_schedule_builder_build(SEXP builder_value) {
    RfqScheduleBuilder *builder_native = read_handle(builder_value, "builder", "RfqScheduleBuilder");
    RfqSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("RfqSchedule", free_RfqSchedule));
    RfqStatus status = rfq_schedule_builder_build(builder_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_schedule_builder_new(SEXP name_value, SEXP repetitions_value) {
    const char *name_native = read_text_or_null(name_value, "name");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    RfqScheduleBuilder *builder_native = NULL;
    SEXP builder_owner = PROTECT(make_owner("RfqScheduleBuilder", free_RfqScheduleBuilder));
    RfqStatus status = rfq_schedule_builder_new(name_native, repetitions_native, &builder_native);
    R_SetExternalPtrAddr(builder_owner, builder_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(builder_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_schedule_builder_set_clock(SEXP builder_value, SEXP clock_value, SEXP frequency_value) {
    RfqScheduleBuilder *builder_native = read_handle(builder_value, "builder", "RfqScheduleBuilder");
    const char *clock_native = read_text_or_null(clock_value, "clock");
    double frequency_native = read_number(get_only(frequency_value, "frequency"), 0, "frequency");
    RfqStatus status = rfq_schedule_builder_set_clock(builder_native, clock_native, frequency_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_schedule_builder_set_duration(SEXP builder_value, SEXP duration_value) {
    RfqScheduleBuilder *builder_native = read_handle(builder_value, "builder", "RfqScheduleBuilder");
    double duration_native = read_number(get_only(duration_value, "duration"), 0, "duration");
    RfqStatus status = rfq_schedule_builder_set_duration(builder_native, duration_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_schedule_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("RfqSchedule", free_RfqSchedule));
    RfqStatus status = rfq_schedule_read(text_native, format_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_schedule_to_json(SEXP schedule_value) {
    RfqSchedule *schedule_native = read_handle(schedule_value, "schedule", "RfqSchedule");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_schedule_to_json(schedule_native, &json_native);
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

static SEXP C_rfq_schedule_with_repetitions(SEXP schedule_value, SEXP repetitions_value) {
    RfqSchedule *schedule_native = read_handle(schedule_value, "schedule", "RfqSchedule");
    uint32_t repetitions_native = (uint32_t)read_whole(get_only(repetitions_value, "repetitions"), 0, "repetitions", 0, UINT32_MAX);
    RfqSchedule *repeated_native = NULL;
    SEXP repeated_owner = PROTECT(make_owner("RfqSchedule", free_RfqSchedule));
    RfqStatus status = rfq_schedule_with_repetitions(schedule_native, repetitions_native, &repeated_native);
    R_SetExternalPtrAddr(repeated_owner, repeated_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(repeated_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_sequence_new(SEXP program_value, SEXP waveforms_value, SEXP weights_value, SEXP acquisitions_value) {
    const char *program_native = read_text_or_null(program_value, "program");
    const RfqWaveform *waveforms_native = read_RfqWaveform_array(waveforms_value, "waveforms");
    size_t waveform_count_native = 0;
    waveform_count_native = (size_t)Rf_xlength(waveforms_value);
    const RfqWaveform *weights_native = read_RfqWaveform_array(weights_value, "weights");
    size_t weight_count_native = 0;
    weight_count_native = (size_t)Rf_xlength(weights_value);
    const RfqAcquisitionSpec *acquisitions_native = read_RfqAcquisitionSpec_array(acquisitions_value, "acquisitions");
    size_t acquisition_count_native = 0;
    acquisition_count_native = (size_t)Rf_xlength(acquisitions_value);
    RfqSequence *sequence_native = NULL;
    SEXP sequence_owner = PROTECT(make_owner("RfqSequence", free_RfqSequence));
    RfqStatus status = rfq_sequence_new(program_native, waveforms_native, waveform_count_native, weights_native, weight_count_native, acquisitions_native, acquisition_count_native, &sequence_native);
    R_SetExternalPtrAddr(sequence_owner, sequence_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(sequence_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_sequence_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqSequence *sequence_native = NULL;
    SEXP sequence_owner = PROTECT(make_owner("RfqSequence", free_RfqSequence));
    RfqStatus status = rfq_sequence_read(text_native, format_native, &sequence_native);
    R_SetExternalPtrAddr(sequence_owner, sequence_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(sequence_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_sequencer_report_get(SEXP report_value) {
    RfqSequencerReport *report_native = read_handle(report_value, "report", "RfqSequencerReport");
    RfqSequencerStatus status_native;
    memset(&status_native, 0, sizeof(status_native));
    RfqStatus status = rfq_sequencer_report_get(report_native, &status_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqSequencerStatus(&status_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_spi_rack_add_spi_module(SEXP rack_value, SEXP address_value, SEXP module_type_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t address_native = (uint8_t)read_whole(get_only(address_value, "address"), 0, "address", 0, UINT8_MAX);
    RfqSpiModuleType module_type_native = read_RfqSpiModuleType(get_only(module_type_value, "module_type"), 0, "module_type");
    RfqStatus status = rfq_spi_rack_add_spi_module(rack_native, address_native, module_type_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_spi_rack_clear_ramp(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    RfqStatus status = rfq_spi_rack_clear_ramp(rack_native, module_native, dac_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_spi_rack_connect(SEXP port_value, SEXP timeout_ms_value) {
    const char *port_native = read_text_or_null(port_value, "port");
    uint32_t timeout_ms_native = (uint32_t)read_whole(get_only(timeout_ms_value, "timeout_ms"), 0, "timeout_ms", 0, UINT32_MAX);
    RfqSpiRack *rack_native = NULL;
    SEXP rack_owner = PROTECT(make_owner("RfqSpiRack", free_RfqSpiRack));
    RfqStatus status = rfq_spi_rack_connect(port_native, timeout_ms_native, &rack_native);
    R_SetExternalPtrAddr(rack_owner, rack_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(rack_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_spi_rack_get_battery_voltages(SEXP rack_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    double positive_native = 0;
    double negative_native = 0;
    RfqStatus status = rfq_spi_rack_get_battery_voltages(rack_native, &positive_native, &negative_native);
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

static SEXP C_rfq_spi_rack_get_current(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double current_native = 0;
    RfqStatus status = rfq_spi_rack_get_current(rack_native, module_native, dac_native, &current_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(current_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_spi_rack_get_firmware_version(SEXP rack_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    char *text_native = NULL;
    SEXP text_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_spi_rack_get_firmware_version(rack_native, &text_native);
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

static SEXP C_rfq_spi_rack_get_modules(SEXP rack_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    RfqSpiModules modules_native;
    memset(&modules_native, 0, sizeof(modules_native));
    RfqStatus status = rfq_spi_rack_get_modules(rack_native, &modules_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_RfqSpiModules(&modules_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_spi_rack_get_ramp(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double rate_native = 0;
    double max_step_native = 0;
    RfqStatus status = rfq_spi_rack_get_ramp(rack_native, module_native, dac_native, &rate_native, &max_step_native);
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

static SEXP C_rfq_spi_rack_get_ramp_control(SEXP rack_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    RfqRampControl *control_native = NULL;
    SEXP control_owner = PROTECT(make_owner("RfqRampControl", free_RfqRampControl));
    RfqStatus status = rfq_spi_rack_get_ramp_control(rack_native, &control_native);
    R_SetExternalPtrAddr(control_owner, control_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(control_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_spi_rack_get_span(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    RfqSpan span_native = (RfqSpan)0;
    RfqStatus status = rfq_spi_rack_get_span(rack_native, module_native, dac_native, &span_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(make_text(get_RfqSpan_name(span_native)));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_spi_rack_get_stepsize(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double stepsize_native = 0;
    RfqStatus status = rfq_spi_rack_get_stepsize(rack_native, module_native, dac_native, &stepsize_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(stepsize_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_spi_rack_get_temperature(SEXP rack_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    double temperature_native = 0;
    RfqStatus status = rfq_spi_rack_get_temperature(rack_native, &temperature_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(temperature_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_spi_rack_get_voltage(SEXP rack_value, SEXP module_value, SEXP dac_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double voltage_native = 0;
    RfqStatus status = rfq_spi_rack_get_voltage(rack_native, module_native, dac_native, &voltage_native);
    if (status != 0) {
        return make_failure(status);
    }
    SEXP result = PROTECT(Rf_ScalarReal(voltage_native));
    UNPROTECT(1);
    return result;
}

static SEXP C_rfq_spi_rack_set_current(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP current_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double current_native = read_number(get_only(current_value, "current"), 0, "current");
    RfqStatus status = rfq_spi_rack_set_current(rack_native, module_native, dac_native, current_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_spi_rack_set_dacs_zero(SEXP rack_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    RfqStatus status = rfq_spi_rack_set_dacs_zero(rack_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_spi_rack_set_ramp(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP rate_value, SEXP max_step_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double rate_native = read_number(get_only(rate_value, "rate"), 0, "rate");
    double max_step_native = read_number(get_only(max_step_value, "max_step"), 0, "max_step");
    RfqStatus status = rfq_spi_rack_set_ramp(rack_native, module_native, dac_native, rate_native, max_step_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_spi_rack_set_span(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP span_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    RfqSpan span_native = read_RfqSpan(get_only(span_value, "span"), 0, "span");
    RfqStatus status = rfq_spi_rack_set_span(rack_native, module_native, dac_native, span_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_spi_rack_set_voltage(SEXP rack_value, SEXP module_value, SEXP dac_value, SEXP voltage_value) {
    RfqSpiRack *rack_native = read_handle(rack_value, "rack", "RfqSpiRack");
    uint8_t module_native = (uint8_t)read_whole(get_only(module_value, "module"), 0, "module", 0, UINT8_MAX);
    uint8_t dac_native = (uint8_t)read_whole(get_only(dac_value, "dac"), 0, "dac", 0, UINT8_MAX);
    double voltage_native = read_number(get_only(voltage_value, "voltage"), 0, "voltage");
    RfqStatus status = rfq_spi_rack_set_voltage(rack_native, module_native, dac_native, voltage_native);
    if (status != 0) {
        return make_failure(status);
    }
    return R_NilValue;
}

static SEXP C_rfq_timed_schedule_read(SEXP text_value, SEXP format_value) {
    const char *text_native = read_text_or_null(text_value, "text");
    RfqFormat format_native = read_RfqFormat(get_only(format_value, "format"), 0, "format");
    RfqTimedSchedule *schedule_native = NULL;
    SEXP schedule_owner = PROTECT(make_owner("RfqTimedSchedule", free_RfqTimedSchedule));
    RfqStatus status = rfq_timed_schedule_read(text_native, format_native, &schedule_native);
    R_SetExternalPtrAddr(schedule_owner, schedule_native);
    if (status != 0) {
        UNPROTECT(1);
        return make_failure(status);
    }
    SEXP result = PROTECT(schedule_owner);
    UNPROTECT(2);
    return result;
}

static SEXP C_rfq_timed_schedule_to_json(SEXP schedule_value) {
    RfqTimedSchedule *schedule_native = read_handle(schedule_value, "schedule", "RfqTimedSchedule");
    char *json_native = NULL;
    SEXP json_owner = PROTECT(make_owner("text", free_text));
    RfqStatus status = rfq_timed_schedule_to_json(schedule_native, &json_native);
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

const R_CallMethodDef rfqontrol_functions[] = {
    {"C_rfq_acquisitions_free", (DL_FUNC)&C_rfq_acquisitions_free, 1},
    {"C_rfq_channels_free", (DL_FUNC)&C_rfq_channels_free, 1},
    {"C_rfq_cluster_instructions_free", (DL_FUNC)&C_rfq_cluster_instructions_free, 1},
    {"C_rfq_compiled_instructions_free", (DL_FUNC)&C_rfq_compiled_instructions_free, 1},
    {"C_rfq_conversion_options_free", (DL_FUNC)&C_rfq_conversion_options_free, 1},
    {"C_rfq_device_config_free", (DL_FUNC)&C_rfq_device_config_free, 1},
    {"C_rfq_hardware_config_free", (DL_FUNC)&C_rfq_hardware_config_free, 1},
    {"C_rfq_numbers_free", (DL_FUNC)&C_rfq_numbers_free, 1},
    {"C_rfq_operation_free", (DL_FUNC)&C_rfq_operation_free, 1},
    {"C_rfq_outputs_free", (DL_FUNC)&C_rfq_outputs_free, 1},
    {"C_rfq_qblox_close", (DL_FUNC)&C_rfq_qblox_close, 1},
    {"C_rfq_ramp_control_free", (DL_FUNC)&C_rfq_ramp_control_free, 1},
    {"C_rfq_results_free", (DL_FUNC)&C_rfq_results_free, 1},
    {"C_rfq_schedule_free", (DL_FUNC)&C_rfq_schedule_free, 1},
    {"C_rfq_schedule_builder_free", (DL_FUNC)&C_rfq_schedule_builder_free, 1},
    {"C_rfq_sequence_free", (DL_FUNC)&C_rfq_sequence_free, 1},
    {"C_rfq_sequencer_report_free", (DL_FUNC)&C_rfq_sequencer_report_free, 1},
    {"C_rfq_spi_rack_close", (DL_FUNC)&C_rfq_spi_rack_close, 1},
    {"C_rfq_timed_schedule_free", (DL_FUNC)&C_rfq_timed_schedule_free, 1},
    {"C_rfq_acquisitions_get", (DL_FUNC)&C_rfq_acquisitions_get, 2},
    {"C_rfq_acquisitions_get_count", (DL_FUNC)&C_rfq_acquisitions_get_count, 1},
    {"C_rfq_channels_get", (DL_FUNC)&C_rfq_channels_get, 1},
    {"C_rfq_cluster_instructions_read", (DL_FUNC)&C_rfq_cluster_instructions_read, 2},
    {"C_rfq_cluster_instructions_to_json", (DL_FUNC)&C_rfq_cluster_instructions_to_json, 1},
    {"C_rfq_compile", (DL_FUNC)&C_rfq_compile, 5},
    {"C_rfq_compile_to_device", (DL_FUNC)&C_rfq_compile_to_device, 2},
    {"C_rfq_compiled_instructions_get_cluster", (DL_FUNC)&C_rfq_compiled_instructions_get_cluster, 2},
    {"C_rfq_compiled_instructions_get_generic", (DL_FUNC)&C_rfq_compiled_instructions_get_generic, 2},
    {"C_rfq_compiled_instructions_get_generic_count", (DL_FUNC)&C_rfq_compiled_instructions_get_generic_count, 1},
    {"C_rfq_compiled_instructions_get_name", (DL_FUNC)&C_rfq_compiled_instructions_get_name, 2},
    {"C_rfq_compiled_instructions_get_name_count", (DL_FUNC)&C_rfq_compiled_instructions_get_name_count, 1},
    {"C_rfq_compiled_instructions_to_json", (DL_FUNC)&C_rfq_compiled_instructions_to_json, 1},
    {"C_rfq_compute_outputs", (DL_FUNC)&C_rfq_compute_outputs, 4},
    {"C_rfq_conversion_options_add_bools", (DL_FUNC)&C_rfq_conversion_options_add_bools, 4},
    {"C_rfq_conversion_options_add_floats", (DL_FUNC)&C_rfq_conversion_options_add_floats, 4},
    {"C_rfq_conversion_options_add_include", (DL_FUNC)&C_rfq_conversion_options_add_include, 3},
    {"C_rfq_conversion_options_add_integers", (DL_FUNC)&C_rfq_conversion_options_add_integers, 4},
    {"C_rfq_conversion_options_new", (DL_FUNC)&C_rfq_conversion_options_new, 0},
    {"C_rfq_conversion_options_set_device", (DL_FUNC)&C_rfq_conversion_options_set_device, 2},
    {"C_rfq_conversion_options_set_loop_strategy", (DL_FUNC)&C_rfq_conversion_options_set_loop_strategy, 2},
    {"C_rfq_conversion_options_set_max_operations", (DL_FUNC)&C_rfq_conversion_options_set_max_operations, 2},
    {"C_rfq_conversion_options_set_time_step", (DL_FUNC)&C_rfq_conversion_options_set_time_step, 2},
    {"C_rfq_convert_to_schedule", (DL_FUNC)&C_rfq_convert_to_schedule, 2},
    {"C_rfq_device_config_read", (DL_FUNC)&C_rfq_device_config_read, 2},
    {"C_rfq_device_config_to_json", (DL_FUNC)&C_rfq_device_config_to_json, 1},
    {"C_rfq_get_version", (DL_FUNC)&C_rfq_get_version, 0},
    {"C_rfq_hardware_config_read", (DL_FUNC)&C_rfq_hardware_config_read, 2},
    {"C_rfq_hardware_config_to_json", (DL_FUNC)&C_rfq_hardware_config_to_json, 1},
    {"C_rfq_numbers_get", (DL_FUNC)&C_rfq_numbers_get, 1},
    {"C_rfq_operation_conditional", (DL_FUNC)&C_rfq_operation_conditional, 3},
    {"C_rfq_operation_conditional_reset", (DL_FUNC)&C_rfq_operation_conditional_reset, 3},
    {"C_rfq_operation_drag_pulse", (DL_FUNC)&C_rfq_operation_drag_pulse, 7},
    {"C_rfq_operation_gate", (DL_FUNC)&C_rfq_operation_gate, 3},
    {"C_rfq_operation_gauss_pulse", (DL_FUNC)&C_rfq_operation_gauss_pulse, 6},
    {"C_rfq_operation_idle_pulse", (DL_FUNC)&C_rfq_operation_idle_pulse, 1},
    {"C_rfq_operation_iq_integration", (DL_FUNC)&C_rfq_operation_iq_integration, 7},
    {"C_rfq_operation_loop", (DL_FUNC)&C_rfq_operation_loop, 3},
    {"C_rfq_operation_marker_pulse", (DL_FUNC)&C_rfq_operation_marker_pulse, 5},
    {"C_rfq_operation_measure", (DL_FUNC)&C_rfq_operation_measure, 6},
    {"C_rfq_operation_numerical_pulse", (DL_FUNC)&C_rfq_operation_numerical_pulse, 7},
    {"C_rfq_operation_ramp_pulse", (DL_FUNC)&C_rfq_operation_ramp_pulse, 5},
    {"C_rfq_operation_read_clock_phase", (DL_FUNC)&C_rfq_operation_read_clock_phase, 2},
    {"C_rfq_operation_reset_clock_phase", (DL_FUNC)&C_rfq_operation_reset_clock_phase, 1},
    {"C_rfq_operation_rxy", (DL_FUNC)&C_rfq_operation_rxy, 4},
    {"C_rfq_operation_rz", (DL_FUNC)&C_rfq_operation_rz, 3},
    {"C_rfq_operation_schedule", (DL_FUNC)&C_rfq_operation_schedule, 1},
    {"C_rfq_operation_set_clock_frequency", (DL_FUNC)&C_rfq_operation_set_clock_frequency, 2},
    {"C_rfq_operation_set_clock_phase", (DL_FUNC)&C_rfq_operation_set_clock_phase, 2},
    {"C_rfq_operation_set_clock_phase_by_readings", (DL_FUNC)&C_rfq_operation_set_clock_phase_by_readings, 4},
    {"C_rfq_operation_shift_clock_phase", (DL_FUNC)&C_rfq_operation_shift_clock_phase, 2},
    {"C_rfq_operation_shift_clock_phase_by_readings", (DL_FUNC)&C_rfq_operation_shift_clock_phase_by_readings, 4},
    {"C_rfq_operation_soft_square_pulse", (DL_FUNC)&C_rfq_operation_soft_square_pulse, 5},
    {"C_rfq_operation_square_pulse", (DL_FUNC)&C_rfq_operation_square_pulse, 5},
    {"C_rfq_operation_stepped", (DL_FUNC)&C_rfq_operation_stepped, 2},
    {"C_rfq_operation_stretch_delay", (DL_FUNC)&C_rfq_operation_stretch_delay, 3},
    {"C_rfq_operation_synchronize", (DL_FUNC)&C_rfq_operation_synchronize, 0},
    {"C_rfq_operation_thresholded_iq_integration", (DL_FUNC)&C_rfq_operation_thresholded_iq_integration, 8},
    {"C_rfq_operation_thresholded_trigger_count", (DL_FUNC)&C_rfq_operation_thresholded_trigger_count, 8},
    {"C_rfq_operation_timestamp", (DL_FUNC)&C_rfq_operation_timestamp, 2},
    {"C_rfq_operation_timetag", (DL_FUNC)&C_rfq_operation_timetag, 10},
    {"C_rfq_operation_timetag_trace", (DL_FUNC)&C_rfq_operation_timetag_trace, 8},
    {"C_rfq_operation_trace", (DL_FUNC)&C_rfq_operation_trace, 4},
    {"C_rfq_operation_trigger_count", (DL_FUNC)&C_rfq_operation_trigger_count, 7},
    {"C_rfq_operation_trigger_count_distribution", (DL_FUNC)&C_rfq_operation_trigger_count_distribution, 6},
    {"C_rfq_operation_voltage_offset", (DL_FUNC)&C_rfq_operation_voltage_offset, 4},
    {"C_rfq_outputs_get", (DL_FUNC)&C_rfq_outputs_get, 2},
    {"C_rfq_outputs_get_count", (DL_FUNC)&C_rfq_outputs_get_count, 1},
    {"C_rfq_qasm_inspect", (DL_FUNC)&C_rfq_qasm_inspect, 2},
    {"C_rfq_qasm_parse", (DL_FUNC)&C_rfq_qasm_parse, 1},
    {"C_rfq_qblox_arm", (DL_FUNC)&C_rfq_qblox_arm, 2},
    {"C_rfq_qblox_arm_sequencer", (DL_FUNC)&C_rfq_qblox_arm_sequencer, 3},
    {"C_rfq_qblox_check_error_queue", (DL_FUNC)&C_rfq_qblox_check_error_queue, 1},
    {"C_rfq_qblox_compile", (DL_FUNC)&C_rfq_qblox_compile, 2},
    {"C_rfq_qblox_connect", (DL_FUNC)&C_rfq_qblox_connect, 2},
    {"C_rfq_qblox_delete_acquisition_data", (DL_FUNC)&C_rfq_qblox_delete_acquisition_data, 3},
    {"C_rfq_qblox_get_acquisition_channel_map", (DL_FUNC)&C_rfq_qblox_get_acquisition_channel_map, 3},
    {"C_rfq_qblox_get_acquisitions", (DL_FUNC)&C_rfq_qblox_get_acquisitions, 3},
    {"C_rfq_qblox_get_channel_map", (DL_FUNC)&C_rfq_qblox_get_channel_map, 3},
    {"C_rfq_qblox_get_identity", (DL_FUNC)&C_rfq_qblox_get_identity, 1},
    {"C_rfq_qblox_get_io_channel_config", (DL_FUNC)&C_rfq_qblox_get_io_channel_config, 3},
    {"C_rfq_qblox_get_io_channel_scope_data", (DL_FUNC)&C_rfq_qblox_get_io_channel_scope_data, 3},
    {"C_rfq_qblox_get_module", (DL_FUNC)&C_rfq_qblox_get_module, 2},
    {"C_rfq_qblox_get_module_count", (DL_FUNC)&C_rfq_qblox_get_module_count, 1},
    {"C_rfq_qblox_get_module_parameter", (DL_FUNC)&C_rfq_qblox_get_module_parameter, 4},
    {"C_rfq_qblox_get_results", (DL_FUNC)&C_rfq_qblox_get_results, 2},
    {"C_rfq_qblox_get_scope_config", (DL_FUNC)&C_rfq_qblox_get_scope_config, 2},
    {"C_rfq_qblox_get_sequencer_config", (DL_FUNC)&C_rfq_qblox_get_sequencer_config, 3},
    {"C_rfq_qblox_get_sequencer_status", (DL_FUNC)&C_rfq_qblox_get_sequencer_status, 3},
    {"C_rfq_qblox_join_bits", (DL_FUNC)&C_rfq_qblox_join_bits, 2},
    {"C_rfq_qblox_prepare", (DL_FUNC)&C_rfq_qblox_prepare, 2},
    {"C_rfq_qblox_set_acquisition_channel_map", (DL_FUNC)&C_rfq_qblox_set_acquisition_channel_map, 4},
    {"C_rfq_qblox_set_channel_map", (DL_FUNC)&C_rfq_qblox_set_channel_map, 4},
    {"C_rfq_qblox_set_module_parameter", (DL_FUNC)&C_rfq_qblox_set_module_parameter, 5},
    {"C_rfq_qblox_set_reference_source", (DL_FUNC)&C_rfq_qblox_set_reference_source, 2},
    {"C_rfq_qblox_start", (DL_FUNC)&C_rfq_qblox_start, 2},
    {"C_rfq_qblox_start_all_sequencers", (DL_FUNC)&C_rfq_qblox_start_all_sequencers, 1},
    {"C_rfq_qblox_start_sequencer", (DL_FUNC)&C_rfq_qblox_start_sequencer, 3},
    {"C_rfq_qblox_stop_all_sequencers", (DL_FUNC)&C_rfq_qblox_stop_all_sequencers, 1},
    {"C_rfq_qblox_stop_sequencer", (DL_FUNC)&C_rfq_qblox_stop_sequencer, 3},
    {"C_rfq_qblox_store_scope_acquisition", (DL_FUNC)&C_rfq_qblox_store_scope_acquisition, 4},
    {"C_rfq_qblox_update_io_channel_config", (DL_FUNC)&C_rfq_qblox_update_io_channel_config, 4},
    {"C_rfq_qblox_update_scope_config", (DL_FUNC)&C_rfq_qblox_update_scope_config, 3},
    {"C_rfq_qblox_update_sequencer_config", (DL_FUNC)&C_rfq_qblox_update_sequencer_config, 4},
    {"C_rfq_qblox_upload_sequence", (DL_FUNC)&C_rfq_qblox_upload_sequence, 4},
    {"C_rfq_qblox_wait_done", (DL_FUNC)&C_rfq_qblox_wait_done, 3},
    {"C_rfq_qblox_wait_for_sequencer", (DL_FUNC)&C_rfq_qblox_wait_for_sequencer, 4},
    {"C_rfq_ramp_control_is_ramping", (DL_FUNC)&C_rfq_ramp_control_is_ramping, 1},
    {"C_rfq_ramp_control_stop", (DL_FUNC)&C_rfq_ramp_control_stop, 1},
    {"C_rfq_results_get", (DL_FUNC)&C_rfq_results_get, 2},
    {"C_rfq_results_get_count", (DL_FUNC)&C_rfq_results_get_count, 1},
    {"C_rfq_schedule_builder_add", (DL_FUNC)&C_rfq_schedule_builder_add, 4},
    {"C_rfq_schedule_builder_build", (DL_FUNC)&C_rfq_schedule_builder_build, 1},
    {"C_rfq_schedule_builder_new", (DL_FUNC)&C_rfq_schedule_builder_new, 2},
    {"C_rfq_schedule_builder_set_clock", (DL_FUNC)&C_rfq_schedule_builder_set_clock, 3},
    {"C_rfq_schedule_builder_set_duration", (DL_FUNC)&C_rfq_schedule_builder_set_duration, 2},
    {"C_rfq_schedule_read", (DL_FUNC)&C_rfq_schedule_read, 2},
    {"C_rfq_schedule_to_json", (DL_FUNC)&C_rfq_schedule_to_json, 1},
    {"C_rfq_schedule_with_repetitions", (DL_FUNC)&C_rfq_schedule_with_repetitions, 2},
    {"C_rfq_sequence_new", (DL_FUNC)&C_rfq_sequence_new, 4},
    {"C_rfq_sequence_read", (DL_FUNC)&C_rfq_sequence_read, 2},
    {"C_rfq_sequencer_report_get", (DL_FUNC)&C_rfq_sequencer_report_get, 1},
    {"C_rfq_spi_rack_add_spi_module", (DL_FUNC)&C_rfq_spi_rack_add_spi_module, 3},
    {"C_rfq_spi_rack_clear_ramp", (DL_FUNC)&C_rfq_spi_rack_clear_ramp, 3},
    {"C_rfq_spi_rack_connect", (DL_FUNC)&C_rfq_spi_rack_connect, 2},
    {"C_rfq_spi_rack_get_battery_voltages", (DL_FUNC)&C_rfq_spi_rack_get_battery_voltages, 1},
    {"C_rfq_spi_rack_get_current", (DL_FUNC)&C_rfq_spi_rack_get_current, 3},
    {"C_rfq_spi_rack_get_firmware_version", (DL_FUNC)&C_rfq_spi_rack_get_firmware_version, 1},
    {"C_rfq_spi_rack_get_modules", (DL_FUNC)&C_rfq_spi_rack_get_modules, 1},
    {"C_rfq_spi_rack_get_ramp", (DL_FUNC)&C_rfq_spi_rack_get_ramp, 3},
    {"C_rfq_spi_rack_get_ramp_control", (DL_FUNC)&C_rfq_spi_rack_get_ramp_control, 1},
    {"C_rfq_spi_rack_get_span", (DL_FUNC)&C_rfq_spi_rack_get_span, 3},
    {"C_rfq_spi_rack_get_stepsize", (DL_FUNC)&C_rfq_spi_rack_get_stepsize, 3},
    {"C_rfq_spi_rack_get_temperature", (DL_FUNC)&C_rfq_spi_rack_get_temperature, 1},
    {"C_rfq_spi_rack_get_voltage", (DL_FUNC)&C_rfq_spi_rack_get_voltage, 3},
    {"C_rfq_spi_rack_set_current", (DL_FUNC)&C_rfq_spi_rack_set_current, 4},
    {"C_rfq_spi_rack_set_dacs_zero", (DL_FUNC)&C_rfq_spi_rack_set_dacs_zero, 1},
    {"C_rfq_spi_rack_set_ramp", (DL_FUNC)&C_rfq_spi_rack_set_ramp, 5},
    {"C_rfq_spi_rack_set_span", (DL_FUNC)&C_rfq_spi_rack_set_span, 4},
    {"C_rfq_spi_rack_set_voltage", (DL_FUNC)&C_rfq_spi_rack_set_voltage, 4},
    {"C_rfq_timed_schedule_read", (DL_FUNC)&C_rfq_timed_schedule_read, 2},
    {"C_rfq_timed_schedule_to_json", (DL_FUNC)&C_rfq_timed_schedule_to_json, 1},
    {NULL, NULL, 0},
};
