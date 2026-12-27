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
struct BackgroundTests {
    private static let coreCount = ProcessInfo.processInfo.activeProcessorCount

    @Test("No more long calls run at once than there are cores")
    func limitsCalls() async throws {
        let running = Counter()

        try await withThrowingTaskGroup(of: Void.self) { group in
            for _ in 0..<(10 * Self.coreCount) {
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

        #expect(running.highest <= Self.coreCount)
        #expect(running.current == 0)
    }

    @Test("A call that fails gives its turn back")
    func givesTurnBack() async throws {
        for _ in 0...Self.coreCount {
            await #expect(throws: AlqontrolError.self) {
                try await Background.run { _ = try QuantumCircuit(qasm: "¤") }
            }
        }

        #expect(try await Background.run { 1 } == 1)
    }

    @Test("A task that is cancelled while it waits for its turn starts nothing")
    func startsNothingOnceCancelled() async throws {
        let gate = DispatchSemaphore(value: 0)
        let running = Counter()
        let started = Counter()

        try await withThrowingTaskGroup(of: Void.self) { group in
            for _ in 0..<Self.coreCount {
                group.addTask {
                    try await Background.run {
                        running.add(1)
                        gate.wait()
                    }
                }
            }
            while running.current < Self.coreCount {
                try await Task.sleep(for: .milliseconds(1))
            }
            let waiting = Task { try await Background.run { started.add(1) } }
            try await Task.sleep(for: .milliseconds(20))
            waiting.cancel()
            for _ in 0..<Self.coreCount {
                gate.signal()
            }
            try await group.waitForAll()
            await #expect(throws: CancellationError.self) { try await waiting.value }
        }

        #expect(started.highest == 0)
    }
}
