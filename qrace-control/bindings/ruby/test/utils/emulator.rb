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


# The emulator of qrace-control, run as a program of its own.
module Emulator
  REPOSITORY = File.expand_path('../../../..', __dir__)
  PATH = ENV.fetch('QRACE_INSTRUMENTS_EMULATOR') do
    "#{ENV.fetch('CARGO_TARGET_DIR', "#{REPOSITORY}/target")}/release/qrace-instruments-emulator"
  end

  # Starts an emulator of `qblox` or `spirack` until the block is done, and gives the block where it listens.
  def self.start(*arguments)
    IO.popen([PATH, *arguments], 'r') do |process|
      line = process.gets or raise 'the emulator said nothing'
      yield line.split.last
    ensure
      Process.kill(:KILL, process.pid)
    end
  end
end
