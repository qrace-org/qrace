# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Generated from the abi.json of qrace_control by qrace-control-bindgen. Do not edit.

module QraceControlLayer
  # How an acquisition was made.
  ACQUISITION_PROTOCOL = {
    ssb_integration_complex: 0,
    numerical_separated_weighted_integration: 1,
    thresholded_iq_integration: 2,
    trace: 3,
    trigger_count: 4,
    thresholded_trigger_count: 5,
    timetag: 6,
    timetag_trace: 7,
  }.freeze

  # What repeating the schedule did to an acquisition.
  BIN_MODE = {
    average: 0,
    append: 1,
    distribution: 2,
  }.freeze

  # How the text of a document is written. Defined alike in `qrace_twin.h`.
  FORMAT = {
    json: 0,
    yaml: 1,
    toml: 2,
  }.freeze

  # A gate that is no more than its qubits, for `qrace_control_operation_gate`.
  GATE = {
    # On one qubit, as each up to `QRACE_CONTROL_GATE_T_DAGGER`.
    x: 1,
    y: 2,
    x90: 3,
    y90: 4,
    z: 5,
    z90: 6,
    s: 7,
    s_dagger: 8,
    t: 9,
    t_dagger: 10,
    # On one qubit or more, as `QRACE_CONTROL_GATE_RESET`.
    h: 11,
    # Waits for the qubits to relax.
    reset: 12,
    # On a control and a target qubit, in that order, as `QRACE_CONTROL_GATE_CNOT`.
    cz: 13,
    cnot: 14,
  }.freeze

  # How a numerical pulse's samples become samples on the instrument's time grid. 0 is
  # `QRACE_CONTROL_INTERPOLATION_LINEAR`.
  INTERPOLATION = {
    linear: 1,
    nearest: 2,
    zero: 3,
    slinear: 4,
    quadratic: 5,
    cubic: 6,
  }.freeze

  # How a loop is run. 0 is the default, which writes it out unless it is told otherwise.
  LOOP_STRATEGY = {
    # The instrument runs the loop: its program has the body once.
    realtime: 1,
    # The body is written out in the timed schedule, pass after pass.
    unrolled: 2,
  }.freeze

  # A setting of a module that is one number. The index says which output, input or oscillator.
  MODULE_PARAMETER = {
    # Decibels, a whole even number. RF modules only.
    output_attenuation: 1,
    # Decibels, a whole even number. RF readout modules only.
    input_attenuation: 2,
    # Decibels, a whole number. Baseband readout modules only.
    input_gain: 3,
    # Volts, on a baseband module's output.
    dac_offset: 4,
    # Millivolts, on one path of an RF module's output: index 0 and 1 are output 0.
    output_amplifier_offset: 5,
    # Volts, on a readout module's input.
    input_offset: 6,
    # Hertz, a whole number. RF modules only. A control module has oscillator 0 for output 0
    # and 1 for output 1; a readout module has only oscillator 1.
    lo_frequency: 7,
    # 1 if the local oscillator is on, else 0. RF modules only.
    lo_enabled: 8,
  }.freeze

  # The type an `output` is declared with, or the type of its elements.
  OUTPUT_TYPE = {
    bool: 0,
    int: 1,
    uint: 2,
    float: 3,
    # In radians.
    angle: 4,
    bit: 5,
  }.freeze

  # What a device override is.
  OVERRIDE_KIND = {
    # `number`.
    number: 1,
    # `text`.
    text: 2,
    # `flag`.
    flag: 3,
  }.freeze

  # A point of an operation that another is placed against. 0 is the default.
  REFERENCE_POINT = {
    start: 1,
    center: 2,
    end: 3,
  }.freeze

  # Where a sequencer is in a run.
  SEQUENCER_STATES = {
    idle: 0,
    armed: 1,
    running: 2,
    # The program has ended; the real-time part is still finishing.
    q1_stopped: 3,
    stopped: 4,
  }.freeze

  # How bad a sequencer's flags are.
  SEQUENCER_STATUSES = {
    okay: 0,
    warning: 1,
    error: 2,
  }.freeze

  # The range of a DAC. Its 18 bits are spread over the span, so a narrower span has finer
  # steps.
  SPAN = {
    # 0 to 50 mA, on an S4g.
    span_max_uni: 0,
    # -50 to 50 mA, on an S4g.
    span_max_bi: 1,
    # -25 to 25 mA, on an S4g.
    span_min_bi: 2,
    # 0 to 4 V, on a D5a.
    span_4v_uni: 3,
    # -4 to 4 V, on a D5a.
    span_4v_bi: 4,
    # 0 to 8 V, on a D5a.
    span_8v_uni: 5,
    # -8 to 8 V, on a D5a.
    span_8v_bi: 6,
    # -2 to 2 V, on a D5a.
    span_2v_bi: 7,
  }.freeze

  # The type of a module of an SPI rack.
  SPI_MODULE_TYPE = {
    # Four current sources.
    s4g: 0,
    # Sixteen voltage sources.
    d5a: 1,
  }.freeze

  # What a call came to. Anything but `QRACE_CONTROL_OK` is a failure.
  STATUS = {
    ok: 0,
    # The instrument could not be reached, or the connection broke.
    connection_error: 1,
    # The instrument did not answer in time.
    timeout: 2,
    # The instrument answered with something its protocol does not allow.
    protocol_error: 3,
    # The instrument reported an error of its own.
    instrument_error: 4,
    # The instrument, or something asked of it, is not supported.
    unsupported: 5,
    # The caller passed a value that cannot be used.
    invalid_input: 6,
    # A fault in qrace-control itself.
    internal_error: 7,
    # The caller stopped what was being done before it was done.
    stopped: 8,
  }.freeze

  # What the time of a time tag is counted from. 0 is `QRACE_CONTROL_TIME_REF_START`.
  TIME_REF = {
    start: 1,
    end: 2,
    first: 3,
    timestamp: 4,
    # The first trigger on `time_ref_port`.
    port: 5,
  }.freeze

  # The trigger of a window whose time a time tag is. 0 is `QRACE_CONTROL_TIME_SOURCE_FIRST`.
  TIME_SOURCE = {
    first: 1,
    second: 2,
    last: 3,
  }.freeze

  # The counts of triggers a thresholded count is 1 for. 0 is
  # `QRACE_CONTROL_TRIGGER_CONDITION_GREATER_THAN_EQUAL_TO`.
  TRIGGER_CONDITION = {
    less_than: 1,
    greater_than_equal_to: 2,
  }.freeze

  # Which of the measurements a conditional operation is on came to 1 for it to be done. 0 is
  # `QRACE_CONTROL_TRIGGER_OPERATOR_OR`.
  TRIGGER_OPERATOR = {
    or: 1,
    nor: 2,
    and: 3,
    nand: 4,
    xor: 5,
    xnor: 6,
  }.freeze

  # Which arrays of an `QraceControlAcquisitionResult` hold its values.
  VALUES_KIND = {
    # Points in the IQ plane: `values` is I and `imaginary` is Q.
    iq: 0,
    # 0 or 1 per value, or the fraction that were 1: `values`.
    thresholded: 1,
    # Counts of triggers: `values`.
    counts: 2,
    # How many repetitions had each count of triggers: `counts` and `occurrences`.
    distribution: 3,
    # Times of time tags, in nanoseconds: `values`.
    times: 4,
    # The times of the triggers of each window, in nanoseconds, one after the other in
    # `values`: window `k` ends before `trace_ends[k]`.
    time_traces: 5,
  }.freeze
end
