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

/// Who has a turn, and when.
@Suite(.longCallLimit)
struct TurnsTests {
    @Test("Tasks have their turns in the order they came")
    func keepsOrder() async throws {
        let turns = Turns(count: 1)
        try await turns.take()

        let order = try await withThrowingTaskGroup(of: Int.self) { group in
            for place in 0..<20 {
                group.addTask {
                    try await turns.take()
                    return place
                }
                try await turns.waitUntilWaiting(place + 1)
            }
            // The next turn is given once the task that had the last is done.
            var order: [Int] = []
            for _ in 0..<20 {
                await turns.giveBack()
                order.append(try #require(try await group.next()))
            }
            return order
        }

        #expect(order == Array(0..<20))
    }

    @Test("A task that is cancelled leaves the queue, and those behind it keep their places")
    func leavesQueue() async throws {
        let turns = Turns(count: 1)
        try await turns.take()
        var tasks: [Task<Void, any Error>] = []
        for place in 0..<3 {
            tasks.append(Task { try await turns.take() })
            try await turns.waitUntilWaiting(place + 1)
        }

        tasks[1].cancel()
        try await turns.waitUntilWaiting(2)
        await #expect(throws: CancellationError.self) { try await tasks[1].valueInTime }
        await turns.giveBack()
        try await tasks[0].valueInTime
        await turns.giveBack()
        try await tasks[2].valueInTime
    }

    @Test("A task that is cancelled as it is given its turn has it or not, and no turn is lost")
    func losesNoTurn() async throws {
        let turns = Turns(count: 1)

        for index in 0..<2000 {
            try await turns.take()
            let task = Task { try await Background.run(taking: turns) {} }
            try await turns.waitUntilWaiting(1)
            // Either comes first, and more or less close after the other.
            if index.isMultiple(of: 2) {
                task.cancel()
                await yield(times: index % 5)
                await turns.giveBack()
            } else {
                await turns.giveBack()
                await yield(times: index % 5)
                task.cancel()
            }
            _ = await task.result

            try #require(await turns.freeCount == 1)
            try #require(await turns.waitingCount == 0)
        }
    }

    private func yield(times: Int) async {
        for _ in 0..<times {
            await Task.yield()
        }
    }
}
