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
import Foundation

/// Runs what may take long apart from the threads that tasks share, of which there is one a core: a few simulations
/// would hold up every other task.
enum Background {
    /// As many may run at once as there are cores: more would be no faster, and each takes threads and memory.
    private static let turns = Turns(count: ProcessInfo.processInfo.activeProcessorCount)

    /// Runs `work` on a thread of its own once it has a turn, and waits for it without holding a thread. A task that
    /// is cancelled before that does not start it.
    static func run<Value: Sendable>(_ work: @escaping @Sendable () throws -> Value) async throws -> Value {
        try Task.checkCancellation()
        await turns.take()
        let result = Task.isCancelled ? .failure(CancellationError()) : await runOnThread(work)
        await turns.giveBack()
        return try result.get()
    }

    private static func runOnThread<Value: Sendable>(
        _ work: @escaping @Sendable () throws -> Value
    ) async -> Result<Value, any Error> {
        await withCheckedContinuation { continuation in
            // On Linux the global queue has the threads of the tasks. A queue of one's own has others.
            DispatchQueue(label: "alqontrol").async {
                continuation.resume(returning: Result(catching: work))
            }
        }
    }
}

/// Turns that a number of tasks may have at once. The others wait, and have theirs in the order they came.
private actor Turns {
    private var freeCount: Int
    private var waiting: [CheckedContinuation<Void, Never>] = []

    init(count: Int) {
        freeCount = count
    }

    /// Takes a turn, or waits for one.
    func take() async {
        if freeCount > 0 {
            freeCount -= 1
        } else {
            await withCheckedContinuation { waiting.append($0) }
        }
    }

    /// Gives a turn to the task that has waited longest, if there is one.
    func giveBack() {
        if waiting.isEmpty {
            freeCount += 1
        } else {
            waiting.removeFirst().resume()
        }
    }
}
