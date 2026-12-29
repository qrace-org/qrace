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

require 'fiddle'

module QraceTwinLayer
  # The functions of the shared library, which the wrapper over the layer finds.
  module Native
    LIBRARY = Fiddle.dlopen(LIBRARY_PATH)

    CHIP_FREE = Fiddle::Function.new(
      LIBRARY['qrace_twin_chip_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    CHIP_GET_VALUES = Fiddle::Function.new(
      LIBRARY['qrace_twin_chip_get_values'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CHIP_NEW = Fiddle::Function.new(
      LIBRARY['qrace_twin_chip_new'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CHIP_READ = Fiddle::Function.new(
      LIBRARY['qrace_twin_chip_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    CHIP_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_twin_chip_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    FREE_STRING = Fiddle::Function.new(
      LIBRARY['qrace_twin_free_string'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    GET_ADDRESSES = Fiddle::Function.new(
      LIBRARY['qrace_twin_get_addresses'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    GET_VERSION = Fiddle::Function.new(
      LIBRARY['qrace_twin_get_version'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    LAST_ERROR_MESSAGE = Fiddle::Function.new(
      LIBRARY['qrace_twin_last_error_message'],
      [],
      Fiddle::TYPE_VOIDP
    )

    START = Fiddle::Function.new(
      LIBRARY['qrace_twin_start'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    STOP = Fiddle::Function.new(
      LIBRARY['qrace_twin_stop'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    WIRING_FREE = Fiddle::Function.new(
      LIBRARY['qrace_twin_wiring_free'],
      [Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_VOID
    )

    WIRING_GET_VALUES = Fiddle::Function.new(
      LIBRARY['qrace_twin_wiring_get_values'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    WIRING_NEW = Fiddle::Function.new(
      LIBRARY['qrace_twin_wiring_new'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    WIRING_READ = Fiddle::Function.new(
      LIBRARY['qrace_twin_wiring_read'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_INT, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )

    WIRING_TO_JSON = Fiddle::Function.new(
      LIBRARY['qrace_twin_wiring_to_json'],
      [Fiddle::TYPE_VOIDP, Fiddle::TYPE_VOIDP],
      Fiddle::TYPE_INT
    )
  end
end
