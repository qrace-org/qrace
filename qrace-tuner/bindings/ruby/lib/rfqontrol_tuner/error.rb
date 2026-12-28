# This code is part of rfqontrol-tuner.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

module RfqontrolTuner
  # The library refused what it was asked, an instrument failed, or a node did not calibrate an element.
  class Error < StandardError
    # The kinds that the library names otherwise.
    KINDS = {
      connection_error: :connection,
      protocol_error: :protocol,
      instrument_error: :instrument,
      internal_error: :internal,
      io_error: :io,
    }.freeze
    private_constant :KINDS

    # What went wrong, as a program may want to tell it apart: `:connection`, `:timeout`, `:protocol`,
    # `:instrument`, `:unsupported`, `:invalid_input`, `:stopped`, `:io`, `:analysis_failed` or `:internal`.
    attr_reader :kind

    # Makes the error of what the library says of a call that failed, or of an element.
    def initialize(status, message, *)
      super(message)
      @kind = KINDS.fetch(status, status)
    end
  end
end
