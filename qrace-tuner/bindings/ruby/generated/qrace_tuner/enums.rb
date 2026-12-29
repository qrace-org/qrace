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
# Generated from the abi.json of qrace_tuner by qrace-control-bindgen. Do not edit.

module QraceTunerLayer
  # How the text of a document is written. Defined alike in `qrace_control.h` and `qrace_twin.h`.
  QRACE_CONTROL_FORMAT = {
    json: 0,
    yaml: 1,
    toml: 2,
  }.freeze

  # Whether a node of a tune is starting or has ended.
  EVENT_KIND = {
    started: 0,
    finished: 1,
  }.freeze

  # What a function did: `QRACE_TUNER_OK`, or why it failed, which `qrace_tuner_last_error_message` says.
  STATUS = {
    ok: 0,
    # An instrument could not be reached, or the connection broke.
    connection_error: 1,
    # An instrument did not answer in time.
    timeout: 2,
    # An instrument answered with something its protocol does not allow.
    protocol_error: 3,
    # An instrument reported an error of its own.
    instrument_error: 4,
    # An instrument, or something asked of it, is not supported.
    unsupported: 5,
    # The caller passed a value that cannot be used.
    invalid_input: 6,
    # A fault in qrace-tuner itself.
    internal_error: 7,
    # The caller stopped what was being done before it was done.
    stopped: 8,
    # A file could not be read or written.
    io_error: 9,
    # An analysis could not find what it looks for.
    analysis_failed: 10,
  }.freeze
end
