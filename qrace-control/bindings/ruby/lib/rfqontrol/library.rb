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

# Finds the shared libraries, and loads the layer that is generated over each.

require 'rbconfig'

module Rfqontrol
  # Gives the path of a shared library that comes with the gem, for the system this runs on.
  def self.find_library(name)
    is_mac = RbConfig::CONFIG['host_os'].start_with?('darwin')
    system = "#{is_mac ? 'macos' : 'linux'}-#{RbConfig::CONFIG['host_cpu']}"
    path = File.expand_path("../../native/#{system}/lib#{name}.#{is_mac ? 'dylib' : 'so'}", __dir__)
    raise LoadError, "rfqontrol has no library for this system: there is no #{path}" unless File.exist?(path)

    path
  end
end

module RfqontrolLayer # :nodoc:
  LIBRARY_PATH = Rfqontrol.find_library('rfqontrol_ffi')
end

module RfqontrolTwinLayer # :nodoc:
  LIBRARY_PATH = Rfqontrol.find_library('rfqontrol_twin_ffi')
end

Rfqontrol.private_class_method :find_library

require_relative '../../generated/rfqontrol/api'
require_relative '../../generated/rfqontrol_twin/api'
