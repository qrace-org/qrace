# frozen_string_literal: true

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
  # Calls of the library that wait for an instrument, and that something else can stop.
  module StoppableCall # :nodoc:
    # Does the call of the block on a thread of its own, as nothing interrupts a thread that is in the library. An
    # Interrupt meanwhile, such as Ctrl-C, makes `stop` end the call.
    def self.wait_for(stop)
      call = Thread.new do
        Thread.current.report_on_exception = false
        yield
      end
      call.value
    ensure
      if call&.alive?
        stop.call
        # The call is then an Error, which the Interrupt goes before.
        call.join rescue nil # rubocop:disable Style/RescueModifier
      end
    end
  end
  private_constant :StoppableCall
end
