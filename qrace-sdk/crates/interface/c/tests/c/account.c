/*
 * This code is part of qrace.
 *
 * (C) Copyright Chalmers Next Labs AB 2026
 *
 * This code is licensed under the Apache License, Version 2.0. You may
 * obtain a copy of this license in the LICENSE file in the root directory
 * of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
 *
 * Any modifications or derivative works of this code must retain this
 * copyright notice, and modified files need to carry a notice indicating
 * that they have been altered from the originals.
 */

/* The bookings, the projects and the requests of the user of the cloud whose URL is the program's argument. */

#include <math.h>
#include <string.h>

#include "check.h"

/* 1 January 2100 at 9 in UTC, when someone else has booked the backend for an hour. */
#define NINE 4102477200.0
#define HOUR 3600.0

static QraceProvider *new_provider(const char *url) {
    QraceProvider *provider = NULL;
    CHECK(qrace_provider_new(url, "app-token", &provider) == QRACE_OK);
    return provider;
}

static QraceBackend *get_simulator(const char *url) {
    QraceProvider *provider = new_provider(url);
    QraceBackend *backend = NULL;
    CHECK(qrace_provider_get_backend(provider, "sim_3q", &backend) == QRACE_OK);
    qrace_provider_free(provider);
    return backend;
}

static size_t count_my_bookings(const QraceBackend *backend) {
    QraceBookings *bookings = NULL;
    size_t count = 0;
    CHECK(qrace_backend_get_my_bookings(backend, &bookings) == QRACE_OK);
    CHECK(qrace_bookings_get_count(bookings, &count) == QRACE_OK);
    qrace_bookings_free(bookings);
    return count;
}

static void a_backend_is_booked_and_the_booking_moved_and_cancelled(const char *url) {
    QraceBackend *backend = get_simulator(url);
    QraceBookings *bookings = NULL;
    QraceBooking booking;
    char *id = NULL;
    size_t count = 0;

    CHECK(qrace_backend_create_booking(backend, NINE + HOUR, NINE + 2 * HOUR, &id) == QRACE_OK);
    CHECK(qrace_backend_change_booking(backend, id, NINE + 3 * HOUR, NINE + 4 * HOUR) == QRACE_OK);
    CHECK(count_my_bookings(backend) == 1);
    CHECK(qrace_backend_get_bookings(backend, &bookings) == QRACE_OK);
    CHECK(qrace_bookings_get_count(bookings, &count) == QRACE_OK);
    CHECK(count == 2);
    CHECK(qrace_bookings_get_booking(bookings, 0, &booking) == QRACE_OK);
    CHECK(strcmp(booking.user_id, "") == 0);
    CHECK(booking.starts_at == NINE);
    CHECK(qrace_bookings_get_booking(bookings, 1, &booking) == QRACE_OK);
    CHECK(strcmp(booking.id, id) == 0);
    CHECK(strcmp(booking.user_id, "ada") == 0);
    CHECK(booking.starts_at == NINE + 3 * HOUR);
    CHECK(booking.ends_at == NINE + 4 * HOUR);
    CHECK(qrace_bookings_get_booking(bookings, 2, &booking) == QRACE_INVALID_INPUT);
    CHECK(qrace_backend_cancel_booking(backend, id) == QRACE_OK);
    CHECK(count_my_bookings(backend) == 0);
    qrace_bookings_free(bookings);
    qrace_free_string(id);
    qrace_backend_free(backend);
}

static void a_booking_that_cannot_be_is_refused(const char *url) {
    QraceBackend *backend = get_simulator(url);
    char *id = NULL;

    CHECK(qrace_backend_create_booking(backend, NINE, NINE + HOUR, &id) == QRACE_INVALID_INPUT);
    CHECK(strstr(qrace_last_error_message(), "another booking is in the way") != NULL);
    CHECK(qrace_backend_create_booking(backend, NAN, NINE, &id) == QRACE_INVALID_INPUT);
    CHECK(qrace_backend_create_booking(backend, -1, NINE, &id) == QRACE_INVALID_INPUT);
    CHECK(id == NULL);
    qrace_backend_free(backend);
}

static void the_rules_for_bookings_are_read(const char *url) {
    QraceBackend *backend = get_simulator(url);
    QraceBookingRules rules;

    CHECK(qrace_backend_get_booking_rules(backend, &rules) == QRACE_OK);

    CHECK(rules.min_length == 60);
    CHECK(rules.max_length == 7200);
    CHECK(rules.max_per_day == 4);
    CHECK(rules.max_idle_time == 300);
    CHECK(rules.max_days_ahead == 14);
    qrace_backend_free(backend);
}

static void the_projects_of_a_user_are_listed_with_the_time_left(const char *url) {
    QraceProvider *provider = new_provider(url);
    QraceProjects *projects = NULL;
    QraceProject project;
    size_t count = 0;

    CHECK(qrace_provider_get_projects(provider, &projects) == QRACE_OK);

    CHECK(qrace_projects_get_count(projects, &count) == QRACE_OK);
    CHECK(count == 2);
    CHECK(qrace_projects_get_project(projects, 0, &project) == QRACE_OK);
    CHECK(project.is_personal && project.is_active && !project.is_pulse_allowed);
    CHECK(qrace_projects_get_project(projects, 1, &project) == QRACE_OK);
    CHECK(strcmp(project.id, "project-2") == 0);
    CHECK(strcmp(project.name, "Qubit physics") == 0);
    CHECK(strcmp(project.description, "Coherence of new chips") == 0);
    CHECK(project.qpu_seconds == -1.5);
    CHECK(qrace_projects_get_project(projects, 2, &project) == QRACE_INVALID_INPUT);
    qrace_projects_free(projects);
    qrace_provider_free(provider);
}

static void time_is_asked_for_and_the_answer_read(const char *url) {
    QraceProvider *provider = new_provider(url);
    QraceRequests *requests = NULL;
    QraceRequest request;
    char *id = NULL;
    size_t count = 0;

    CHECK(qrace_provider_create_time_request(provider, "project-2", 7200, "One more sweep", &id) == QRACE_OK);

    CHECK(qrace_provider_get_requests(provider, &requests) == QRACE_OK);
    CHECK(qrace_requests_get_count(requests, &count) == QRACE_OK);
    CHECK(count == 2);
    CHECK(qrace_requests_get_request(requests, 0, &request) == QRACE_OK);
    CHECK(strcmp(request.id, id) == 0);
    CHECK(strcmp(request.reason, "One more sweep") == 0);
    CHECK(request.status == QRACE_REQUEST_PENDING);
    CHECK(strcmp(request.answer, "") == 0);
    CHECK(qrace_requests_get_request(requests, 1, &request) == QRACE_OK);
    CHECK(strcmp(request.kind, "time") == 0);
    CHECK(strcmp(request.project_name, "Qubit physics") == 0);
    CHECK(request.qpu_seconds == 3600);
    CHECK(request.status == QRACE_REQUEST_GRANTED);
    CHECK(strcmp(request.answer, "Half of it for now") == 0);
    CHECK(request.granted_qpu_seconds == 1800);
    CHECK(request.created_at == 1798452000.0);
    CHECK(qrace_requests_get_request(requests, 2, &request) == QRACE_INVALID_INPUT);
    qrace_requests_free(requests);
    qrace_free_string(id);
    qrace_provider_free(provider);
}

static void a_job_takes_the_time_of_the_project_it_names(const char *url) {
    QraceBackend *backend = get_simulator(url);
    QraceQuantumCircuit *circuit = NULL;
    QraceCircuits *circuits = NULL;
    QraceRunOptions *options = NULL;
    QraceJob *job = NULL;
    CHECK(qrace_quantum_circuit_new(1, 1, &circuit) == QRACE_OK);
    CHECK(qrace_quantum_circuit_measure(circuit, 0, 0) == QRACE_OK);
    CHECK(qrace_circuits_new(&circuits) == QRACE_OK);
    CHECK(qrace_circuits_add(circuits, circuit) == QRACE_OK);
    CHECK(qrace_run_options_new(&options) == QRACE_OK);

    CHECK(qrace_run_options_set_project_id(options, "project-3") == QRACE_OK);
    CHECK(qrace_backend_run(backend, circuits, options, &job) == QRACE_INVALID_INPUT);
    CHECK(strstr(qrace_last_error_message(), "there is no such project") != NULL);
    CHECK(qrace_run_options_set_project_id(options, "project-1") == QRACE_OK);
    CHECK(qrace_backend_run(backend, circuits, options, &job) == QRACE_OK);

    qrace_job_free(job);
    qrace_run_options_free(options);
    qrace_circuits_free(circuits);
    qrace_quantum_circuit_free(circuit);
    qrace_backend_free(backend);
}

int main(int argc, char **argv) {
    CHECK(argc == 2);
    a_backend_is_booked_and_the_booking_moved_and_cancelled(argv[1]);
    a_booking_that_cannot_be_is_refused(argv[1]);
    the_rules_for_bookings_are_read(argv[1]);
    the_projects_of_a_user_are_listed_with_the_time_left(argv[1]);
    time_is_asked_for_and_the_answer_read(argv[1]);
    a_job_takes_the_time_of_the_project_it_names(argv[1]);
    return 0;
}
