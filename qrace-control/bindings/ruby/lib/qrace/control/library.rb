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

# Finds the shared libraries, and loads the layer that is generated over each.

require 'rbconfig'

module Qrace::Control
  # Gives the path of a shared library that comes with the gem, for the system this runs on.
  def self.find_library(name)
    is_mac = RbConfig::CONFIG['host_os'].start_with?('darwin')
    system = "#{is_mac ? 'macos' : 'linux'}-#{RbConfig::CONFIG['host_cpu']}"
    path = File.expand_path("../../../native/#{system}/lib#{name}.#{is_mac ? 'dylib' : 'so'}", __dir__)
    raise LoadError, "qrace-control has no library for this system: there is no #{path}" unless File.exist?(path)

    path
  end
end

module QraceControlLayer # :nodoc:
  LIBRARY_PATH = Qrace::Control.find_library('qrace_control_ffi')
end

module QraceTwinLayer # :nodoc:
  LIBRARY_PATH = Qrace::Control.find_library('qrace_twin_ffi')
end

Qrace::Control.private_class_method :find_library

require_relative '../../../generated/qrace_control/api'
require_relative '../../../generated/qrace_twin/api'
