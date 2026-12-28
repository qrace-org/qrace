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

#ifndef ALQONTROL_INTERRUPT_H
#define ALQONTROL_INTERRUPT_H

#define R_NO_REMAP
#include <Rinternals.h>

// Stops what R runs if the user has interrupted it.
SEXP C_check_interrupt(void);

#endif
