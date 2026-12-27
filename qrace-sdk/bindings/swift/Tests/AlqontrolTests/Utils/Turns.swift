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

import Testing

@testable import Alqontrol

extension Trait where Self == TimeLimitTrait {
    /// For tests with long calls. If a turn is lost, a call waits for ever: the limit cancels it, and names the test.
    static var longCallLimit: Self { .timeLimit(.minutes(1)) }
}

extension Turns {
    /// Waits until this many tasks wait for a turn.
    nonisolated func waitUntilWaiting(_ count: Int) async throws {
        while await waitingCount != count {
            try Task.checkCancellation()
            await Task.yield()
        }
    }
}

extension Task where Failure == any Error {
    /// What the task gives. It is cancelled with the test that asks, so that a limit of time ends both.
    var valueInTime: Success {
        get async throws {
            try await withTaskCancellationHandler {
                try await value
            } onCancel: {
                cancel()
            }
        }
    }
}
