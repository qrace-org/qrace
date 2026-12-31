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

import Foundation
import Testing

@testable import Qrace

/// 1 January 2100 at 9 in UTC, when someone else has booked the backend for an hour.
private let nine = Date(timeIntervalSince1970: 4_102_477_200)
private let hour: TimeInterval = 3600

@Suite(.longCallLimit)
struct AccountTests {
    private let provider: Provider

    init() throws {
        provider = try Provider(url: try StandIn.shared.get().url, token: "app-token")
    }

    @Test("A backend is booked and the booking moved and cancelled")
    func booksBackend() async throws {
        let backend = try await provider.getBackend("sim_3q")

        let id = try await backend.createBooking(startsAt: nine + hour, endsAt: nine + 2 * hour)
        try await backend.changeBooking(id, startsAt: nine + 3 * hour, endsAt: nine + 4 * hour)
        let mine = try await backend.myBookings()
        let all = try await backend.bookings()
        try await backend.cancelBooking(id)

        #expect(mine == [Booking(id: id, userId: "ada", startsAt: nine + 3 * hour, endsAt: nine + 4 * hour)])
        #expect(all.count == 2)
        #expect(all.first?.userId == "")
        #expect(all.first?.startsAt == nine)
        #expect(try await backend.myBookings().isEmpty)
        let taken = await #expect(throws: QraceError.self) {
            _ = try await backend.createBooking(startsAt: nine, endsAt: nine + hour)
        }
        #expect(taken?.kind == .invalidInput)
        #expect(taken?.message.contains("another booking is in the way") == true)
    }

    @Test("The rules for bookings are read")
    func readsRules() async throws {
        let rules = try await provider.getBackend("sim_3q").bookingRules()

        #expect(rules.minLength == .seconds(60))
        #expect(rules.maxLength == .seconds(7200))
        #expect(rules.maxPerDay == 4)
        #expect(rules.maxIdleTime == .seconds(300))
        #expect(rules.maxDaysAhead == 14)
    }

    @Test("The projects of a user are listed with the time left")
    func listsProjects() async throws {
        let projects = try await provider.projects()

        let shared = Project(
            id: "project-2",
            name: "Qubit physics",
            description: "Coherence of new chips",
            isPersonal: false,
            isActive: false,
            isPulseAllowed: true,
            qpuSeconds: -1.5
        )
        #expect(projects.count == 2)
        #expect(projects.first?.isPersonal == true)
        #expect(projects.last == shared)
    }

    @Test("Time is asked for and the answer read")
    func asksForTime() async throws {
        let id = try await provider.createTimeRequest(
            projectId: "project-2", qpuSeconds: 7200, reason: "One more sweep")

        let requests = try await provider.requests()
        let granted = Request(
            id: "granted-request",
            kind: "time",
            projectName: "Qubit physics",
            qpuSeconds: 3600,
            reason: "A sweep of all couplers",
            status: .granted,
            answer: "Half of it for now",
            grantedQpuSeconds: 1800,
            createdAt: Date(timeIntervalSince1970: 1_798_452_000)
        )
        #expect(requests.count == 2)
        #expect(requests.first?.id == id)
        #expect(requests.first?.reason == "One more sweep")
        #expect(requests.first?.status == .pending)
        #expect(requests.last == granted)
    }

    @Test("A job takes the time of the project it names")
    func namesProject() async throws {
        let backend = try await provider.getBackend("sim_3q")
        let circuit = try Circuits.makeBellPair()

        let job = try await backend.run(circuit, options: RunOptions(projectId: "project-1"))

        #expect(try await job.wait() == .done)
        let refused = await #expect(throws: QraceError.self) {
            _ = try await backend.run(circuit, options: RunOptions(projectId: "project-3"))
        }
        #expect(refused?.message.contains("there is no such project") == true)
    }
}
