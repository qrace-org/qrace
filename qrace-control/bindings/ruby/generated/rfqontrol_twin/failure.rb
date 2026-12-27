# This code is part of rfqontrol.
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
#
# Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

module RfqontrolTwinLayer
  # A call to the library that failed.
  class Failure < StandardError
    # The status of the call, as `:invalid_input`.
    attr_reader :status
    # The line and the column of a program's text the failure is at, from 1, or 0.
    attr_reader :line, :column
    # What a program is refused for, as JSON text, or nil.
    attr_reader :detail

    def initialize(status, message, line, column, detail)
      super(message)
      @status = status
      @line = line
      @column = column
      @detail = detail
    end
  end
end
