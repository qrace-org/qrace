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

require_relative 'native'
require_relative 'runtime'

module QraceTwinLayer
  # A running twin: its cluster and SPI racks, until `qrace_twin_stop`.
  class QraceControlTwin < NativeHandle
    FREE = Native::STOP
    # Whether several threads may read one at the same time.
    IS_SHARED = false
  end

  # A chip, checked: each value in its range, and its names matching.
  class Chip < NativeHandle
    FREE = Native::CHIP_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end

  # How the instruments are wired to a chip, checked as far as it can be without the chip and the
  # cluster, which starting a twin checks.
  class Wiring < NativeHandle
    FREE = Native::WIRING_FREE
    # Whether several threads may read one at the same time.
    IS_SHARED = true
  end
end
