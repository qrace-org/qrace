# This code is part of alqontrol.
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

module Alqontrol
  # The library refused what it was asked.
  class Error < StandardError
    # What went wrong: `:invalid_input`, `:unsupported`, `:connection_error` and `:timeout`, of a server that could not
    # be reached or did not answer in time, `:backend_error`, of one that reports a failure, such as a failed job, or
    # `:internal_error`, a fault of alqontrol's own.
    attr_reader :kind
    # The line and the column of a program the mistake is at, from 1, or nil if it is in none.
    attr_reader :line, :column

    # Makes the error of what the library says of a call that failed. It gives no detail besides the message.
    def initialize(kind, message, line = 0, column = 0, _detail = nil)
      super(message)
      @kind = kind
      @line = line.nonzero?
      @column = column.nonzero?
    end
  end
end
