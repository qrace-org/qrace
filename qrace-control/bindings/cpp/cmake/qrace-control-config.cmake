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
# What CMake reads of the package: `find_package(qrace-control REQUIRED)` gives the targets
# `qrace::control` and `qrace::twin`, and the twin brings qrace-control with it.

# The folder of the package: this file is in its lib/cmake/qrace-control.
get_filename_component(_control_dir "${CMAKE_CURRENT_LIST_DIR}/../../.." ABSOLUTE)

# Adds a library of the package's lib folder as a target, once.
function(_qrace_control_add_library target file_name)
  if(TARGET ${target})
    return()
  endif()
  add_library(${target} SHARED IMPORTED)
  set_target_properties(${target} PROPERTIES IMPORTED_LOCATION
    "${_control_dir}/lib/${CMAKE_SHARED_LIBRARY_PREFIX}${file_name}${CMAKE_SHARED_LIBRARY_SUFFIX}")
  if(NOT APPLE)
    # The library names no file for a program to load, so the linker is given its name and
    # its folder, not its path, which a program would else look for wherever it runs.
    set_target_properties(${target} PROPERTIES IMPORTED_NO_SONAME TRUE)
  endif()
endfunction()

_qrace_control_add_library(qrace::control qrace_control_ffi)
set_target_properties(qrace::control PROPERTIES
  INTERFACE_INCLUDE_DIRECTORIES "${_control_dir}/include"
  INTERFACE_COMPILE_FEATURES cxx_std_17)

_qrace_control_add_library(qrace::twin qrace_twin_ffi)
set_target_properties(qrace::twin PROPERTIES INTERFACE_LINK_LIBRARIES qrace::control)

unset(_control_dir)
