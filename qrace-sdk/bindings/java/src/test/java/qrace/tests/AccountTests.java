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

package qrace.tests;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import qrace.Backend;
import qrace.Booking;
import qrace.BookingRules;
import qrace.ErrorKind;
import qrace.Job;
import qrace.JobStatus;
import qrace.Project;
import qrace.Provider;
import qrace.QraceException;
import qrace.QuantumCircuit;
import qrace.Request;
import qrace.RequestStatus;
import qrace.RunOptions;
import qrace.tests.utils.Circuits;
import qrace.tests.utils.StandIn;
import java.io.IOException;
import java.time.Duration;
import java.time.Instant;
import java.util.List;
import org.junit.jupiter.api.AfterAll;
import org.junit.jupiter.api.BeforeAll;
import org.junit.jupiter.api.Test;

class AccountTests {
    /** When someone else has booked the backend, for an hour. */
    private static final Instant NINE = Instant.parse("2100-01-01T09:00:00Z");
    private static final Duration HOUR = Duration.ofHours(1);

    private static StandIn standIn;
    private static Provider provider;

    @BeforeAll
    static void startStandIn() throws IOException {
        standIn = new StandIn();
        provider = new Provider(standIn.url(), "app-token");
    }

    @AfterAll
    static void stopStandIn() throws IOException {
        provider.close();
        standIn.close();
    }

    @Test
    void a_backend_is_booked_and_the_booking_moved_and_cancelled() {
        try (Backend backend = provider.getBackend("sim_3q")) {
            String id = backend.createBooking(NINE.plus(HOUR), NINE.plus(HOUR.multipliedBy(2)));
            Instant startsAt = NINE.plus(HOUR.multipliedBy(3));
            Instant endsAt = NINE.plus(HOUR.multipliedBy(4));
            backend.changeBooking(id, startsAt, endsAt);
            List<Booking> mine = backend.myBookings();
            List<Booking> all = backend.bookings();
            backend.cancelBooking(id);

            assertEquals(List.of(new Booking(id, "ada", startsAt, endsAt)), mine);
            assertEquals(2, all.size());
            assertEquals("", all.get(0).userId());
            assertEquals(NINE, all.get(0).startsAt());
            assertEquals(List.of(), backend.myBookings());
            QraceException taken =
                assertThrows(QraceException.class, () -> backend.createBooking(NINE, NINE.plus(HOUR)));
            assertEquals(ErrorKind.INVALID_INPUT, taken.getKind());
            assertTrue(taken.getMessage().contains("another booking is in the way"));
        }
    }

    @Test
    void the_rules_for_bookings_are_read() {
        try (Backend backend = provider.getBackend("sim_3q")) {
            BookingRules expected =
                new BookingRules(Duration.ofMinutes(1), Duration.ofHours(2), 4, Duration.ofMinutes(5), 14);
            assertEquals(expected, backend.bookingRules());
        }
    }

    @Test
    void the_projects_of_a_user_are_listed_with_the_time_left() {
        List<Project> projects = provider.projects();

        assertEquals(2, projects.size());
        assertTrue(projects.get(0).isPersonal());
        assertEquals(
            new Project("project-2", "Qubit physics", "Coherence of new chips", false, false, true, -1.5),
            projects.get(1));
    }

    @Test
    void time_is_asked_for_and_the_answer_read() {
        String id = provider.createTimeRequest("project-2", 7200, "One more sweep");

        List<Request> requests = provider.requests();
        Request granted = new Request(
            "granted-request",
            "time",
            "Qubit physics",
            3600,
            "A sweep of all couplers",
            RequestStatus.GRANTED,
            "Half of it for now",
            1800,
            Instant.parse("2026-12-28T10:00:00Z"));
        assertEquals(2, requests.size());
        assertEquals(id, requests.get(0).id());
        assertEquals("One more sweep", requests.get(0).reason());
        assertEquals(RequestStatus.PENDING, requests.get(0).status());
        assertEquals(granted, requests.get(1));
    }

    @Test
    void a_job_takes_the_time_of_the_project_it_names() throws InterruptedException {
        try (Backend backend = provider.getBackend("sim_3q");
                QuantumCircuit circuit = Circuits.newBellPair();
                Job job = backend.run(circuit, new RunOptions().withProjectId("project-1"))) {
            assertEquals(JobStatus.DONE, job.waitFor(Duration.ofSeconds(10)));
            RunOptions ofAnother = new RunOptions().withProjectId("project-3");
            QraceException refused = assertThrows(QraceException.class, () -> backend.run(circuit, ofAnother));
            assertTrue(refused.getMessage().contains("there is no such project"));
        }
    }
}
