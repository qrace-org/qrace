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

// The functions of glibc that the libraries of the packages call on Linux, as a glibc 2.34 has them.
// Built with a newer glibc, a library would ask for versions of them that 2.34 lacks.
// build-library.sh links these in with `--wrap`, which sends the calls of `x` to `__wrap_x`.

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

// C code built with glibc 2.38 or later calls `strtol` and `sscanf` by names of C23's. They read
// binary numbers too, `0b101`, which nothing in the libraries is given. No header is included here,
// since it would give the older two the new names again.
long strtol(const char *text, char **end, int base);
int vsscanf(const char *text, const char *format, __builtin_va_list values);

long __wrap___isoc23_strtol(const char *text, char **end, int base) {
    return strtol(text, end, base);
}

int __wrap___isoc23_sscanf(const char *text, const char *format, ...) {
    __builtin_va_list values;
    __builtin_va_start(values, format);
    int count = vsscanf(text, format, values);
    __builtin_va_end(values);
    return count;
}
