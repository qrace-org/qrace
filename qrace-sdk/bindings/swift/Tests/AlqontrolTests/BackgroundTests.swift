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
import Testing

@testable import Alqontrol

/// How long calls share the cores.
@Suite(.longCallLimit)
struct BackgroundTests {
    @Test("No more long calls run at once than there are cores")
    func limitsCalls() async throws {
        let coreCount = ProcessInfo.processInfo.activeProcessorCount
        let running = Counter()

        try await withThrowingTaskGroup(of: Void.self) { group in
            for _ in 0..<(10 * coreCount) {
                group.addTask {
                    try await Background.run {
                        running.add(1)
                        Thread.sleep(forTimeInterval: 0.005)
                        running.add(-1)
                    }
                }
            }
            try await group.waitForAll()
        }

        #expect(running.highest <= coreCount)
        #expect(running.current == 0)
    }

    @Test("A call that fails gives its turn back")
    func givesTurnBack() async throws {
        let turns = Turns(count: 1)

        await #expect(throws: AlqontrolError.self) {
            try await Background.run(taking: turns) { _ = try QuantumCircuit(qasm: "¤") }
        }

        #expect(await turns.freeCount == 1)
    }

    @Test("A task that is cancelled while it waits for its turn ends before it has one, and starts nothing")
    func startsNothingOnceCancelled() async throws {
        let turns = Turns(count: 1)
        let started = Counter()
        try await turns.take()

        let task = Task { try await Background.run(taking: turns) { started.add(1) } }
        try await turns.waitUntilWaiting(1)
        task.cancel()

        try await turns.waitUntilWaiting(0)
        await #expect(throws: CancellationError.self) { try await task.valueInTime }
        #expect(started.highest == 0)
    }

    @Test("A task that is cancelled as it is given its turn starts nothing, and gives the turn back")
    func startsNothingIfCancelledAtItsTurn() async throws {
        let turns = Turns(count: 1)
        let started = Counter()
        try await turns.take()

        let task = Task { try await Background.run(taking: turns) { started.add(1) } }
        try await turns.waitUntilWaiting(1)
        await turns.giveBack(cancelling: task)

        await #expect(throws: CancellationError.self) { try await task.valueInTime }
        #expect(started.highest == 0)
        #expect(await turns.freeCount == 1)
    }
}
