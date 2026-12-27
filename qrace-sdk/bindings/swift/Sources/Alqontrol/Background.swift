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

import Dispatch

/// Runs what may take long apart from the threads that tasks share, of which there is one a core: a few simulations
/// would hold up every other task.
enum Background {
    /// Runs `work` on a thread of its own, and waits for it without holding a thread. A task that is cancelled does
    /// not start it.
    static func run<Value: Sendable>(_ work: @escaping @Sendable () throws -> Value) async throws -> Value {
        try Task.checkCancellation()
        return try await withCheckedThrowingContinuation { continuation in
            // On Linux the global queue has the threads of the tasks. A queue of one's own has others.
            DispatchQueue(label: "alqontrol").async {
                continuation.resume(with: Result(catching: work))
            }
        }
    }
}
