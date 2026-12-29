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
# Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

module QraceTwinLayer
  # How the text of a chip or a wiring is written. Defined alike in `qrace_control.h`.
  QRACE_CONTROL_FORMAT = {
    json: 0,
    yaml: 1,
    toml: 2,
  }.freeze

  # The type of a module of a twin's cluster.
  MODULE_TYPE = {
    qcm: 0,
    qcm_rf: 1,
    qrm: 2,
    qrm_rf: 3,
    qtm: 4,
  }.freeze

  # Where a drive's carrier goes by a positive phase shift.
  PHASE_DIRECTION = {
    # Behind, as the `Rz` of `qblox-scheduler` needs. It is the default.
    behind: 0,
    # Ahead, as Qblox documents.
    ahead: 1,
  }.freeze

  # What a call came to. Anything but `QRACE_TWIN_OK` is a failure.
  STATUS = {
    ok: 0,
    # The caller passed a value that cannot be used: a chip, a wiring or an option the twin
    # refuses, or a null pointer.
    invalid_input: 1,
    # An instrument of the twin could not listen on a port.
    listen_error: 2,
    # A fault in the twin itself.
    internal_error: 3,
  }.freeze
end
