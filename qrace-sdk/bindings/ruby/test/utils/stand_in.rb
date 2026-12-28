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

require_relative 'files'

# The server that stands in for one with quantum computers, which crates/remote/stand-in describes.
module StandIn
  TOKEN = 'app-token'
  # The private key of `lab`, a client that the stand-in knows.
  CLIENT_KEY = File.join(Files::ROOT, 'crates/remote/stand-in/client_key.pem')
  COMMAND = %w[cargo run --quiet --release --locked --package alqontrol-stand-in].freeze

  # Gives the URL of the server, which is started the first time and stops once the tests are done.
  def self.url
    @url ||= start
  end

  def self.start
    server = IO.popen(COMMAND, 'r+', chdir: Files::ROOT)
    Minitest.after_run { server.close }
    server.readline.strip
  end
  private_class_method :start
end
