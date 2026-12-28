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

import Foundation

/// A number that several threads change, and the highest it has been.
final class Counter: @unchecked Sendable {
    private let lock = NSLock()
    private var number = 0
    private var highestNumber = 0

    var current: Int { lock.withLock { number } }
    var highest: Int { lock.withLock { highestNumber } }

    func add(_ change: Int) {
        lock.withLock {
            number += change
            highestNumber = max(highestNumber, number)
        }
    }
}
