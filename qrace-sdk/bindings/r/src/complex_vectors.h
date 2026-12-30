// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

#ifndef QRACE_COMPLEX_VECTORS_H
#define QRACE_COMPLEX_VECTORS_H

#define R_NO_REMAP
#include <Rinternals.h>

// What the library has as arrays of complex numbers, copied into vectors of R's own complex numbers. The generated
// layer would make a list of each number. An index is a number from 0 that the caller has checked.

// Copies the amplitudes of a state.
SEXP C_copy_amplitudes(SEXP statevector);

// Copies the points of a measured bit of a circuit of a result.
SEXP C_copy_points_of_result(SEXP result, SEXP circuit, SEXP measured_bit);

// Copies the points of a measurement of a job's data.
SEXP C_copy_points_of_data(SEXP data, SEXP measurement);

#endif
