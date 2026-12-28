// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

// The `hypot` that the libraries of the packages call on Linux. A library built with glibc 2.35 or
// later would ask for the one of 2.35, the only thing in it that a glibc 2.34 does not have. This is
// the older `hypot`, which every glibc still has. build-library.sh links it in with `--wrap`.

double older_hypot(double x, double y);

// The version a glibc has had `hypot` under since it first was on each processor.
#if defined(__x86_64__)
__asm__(".symver older_hypot, hypot@GLIBC_2.2.5");
#elif defined(__aarch64__)
__asm__(".symver older_hypot, hypot@GLIBC_2.17");
#else
#error "the packages are for x86_64 and arm64"
#endif

double __wrap_hypot(double x, double y) { return older_hypot(x, y); }
