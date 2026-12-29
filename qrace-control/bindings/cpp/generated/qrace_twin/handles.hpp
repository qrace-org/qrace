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
//
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

#pragma once

#include <memory>

#include <qrace_twin.h>

namespace qrace_twin::generated {

struct FreeQraceControlTwin {
    void operator()(::QraceControlTwin* pointer) const {
        ::qrace_twin_stop(pointer);
    }
};

/// A running twin: its cluster and SPI racks, until `qrace_twin_stop`.
using QraceControlTwin = std::unique_ptr<::QraceControlTwin, FreeQraceControlTwin>;

struct FreeChip {
    void operator()(::QraceTwinChip* pointer) const {
        ::qrace_twin_chip_free(pointer);
    }
};

/// A chip, checked: each value in its range, and its names matching.
using Chip = std::unique_ptr<::QraceTwinChip, FreeChip>;

struct FreeWiring {
    void operator()(::QraceTwinWiring* pointer) const {
        ::qrace_twin_wiring_free(pointer);
    }
};

/// How the instruments are wired to a chip, checked as far as it can be without the chip and the
/// cluster, which starting a twin checks.
using Wiring = std::unique_ptr<::QraceTwinWiring, FreeWiring>;

}  // namespace qrace_twin::generated
