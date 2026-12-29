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

module Qrace::Control
  # The library refused what it was asked, or an instrument failed.
  class Error < StandardError
    # The kinds that the library, or its twin, names otherwise.
    KINDS = {
      connection_error: :connection,
      listen_error: :connection,
      protocol_error: :protocol,
      instrument_error: :instrument,
      internal_error: :internal,
    }.freeze
    private_constant :KINDS

    # What went wrong, as a program may want to tell it apart: `:connection`, `:timeout`, `:protocol`,
    # `:instrument`, `:unsupported`, `:invalid_input`, `:stopped` or `:internal`.
    attr_reader :kind
    # The line and the column of the program the mistake is at, from 1, or nil if it is at none.
    attr_reader :line, :column
    # What a program is refused for, as the text of JSON, or nil if the message says it all.
    attr_reader :detail

    # Makes the error of what the library says of a call that failed.
    def initialize(status, message, line, column, detail)
      super(message)
      @kind = KINDS.fetch(status, status)
      @line = line.nonzero?
      @column = column.nonzero?
      @detail = detail
    end
  end
end
