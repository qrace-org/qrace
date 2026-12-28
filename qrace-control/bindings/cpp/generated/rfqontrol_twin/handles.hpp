// This code is part of rfqontrol.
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
//
// Generated from the abi.json of rfqontrol_twin by rfqontrol-bindgen. Do not edit.

#pragma once

#include <memory>

#include <rfqontrol_twin.h>

namespace rfqontrol_twin::generated {

struct FreeRfqTwin {
    void operator()(::RfqTwin* pointer) const {
        ::rfq_twin_stop(pointer);
    }
};

/// A running twin: its cluster and SPI racks, until `rfq_twin_stop`.
using RfqTwin = std::unique_ptr<::RfqTwin, FreeRfqTwin>;

struct FreeChip {
    void operator()(::RfqTwinChip* pointer) const {
        ::rfq_twin_chip_free(pointer);
    }
};

/// A chip, checked: each value in its range, and its names matching.
using Chip = std::unique_ptr<::RfqTwinChip, FreeChip>;

struct FreeWiring {
    void operator()(::RfqTwinWiring* pointer) const {
        ::rfq_twin_wiring_free(pointer);
    }
};

/// How the instruments are wired to a chip, checked as far as it can be without the chip and the
/// cluster, which starting a twin checks.
using Wiring = std::unique_ptr<::RfqTwinWiring, FreeWiring>;

}  // namespace rfqontrol_twin::generated
