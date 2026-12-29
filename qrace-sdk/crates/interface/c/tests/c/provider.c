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

/* Circuits are sent as a job to the server whose URL is the program's argument. */

#include <math.h>
#include <string.h>

#include "check.h"

#define CLIENT_KEY "../../remote/stand-in/client_key.pem"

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

/* A circuit that measures two qubits, `count` times in a list. */
static QraceCircuits *new_circuits(size_t count) {
    QraceQuantumCircuit *circuit = NULL;
    QraceCircuits *circuits = NULL;
    size_t index;
    CHECK(qrace_quantum_circuit_new(2, 2, &circuit) == QRACE_OK);
    CHECK(qrace_quantum_circuit_measure(circuit, 0, 0) == QRACE_OK);
    CHECK(qrace_quantum_circuit_measure(circuit, 1, 1) == QRACE_OK);
    CHECK(qrace_circuits_new(&circuits) == QRACE_OK);
    for (index = 0; index < count; index++) {
        CHECK(qrace_circuits_add(circuits, circuit) == QRACE_OK);
    }
    qrace_quantum_circuit_free(circuit);
    return circuits;
}

static QraceJob *send_job(const char *url, size_t circuit_count, uint64_t shots) {
    QraceBackend *backend = get_simulator(url);
    QraceCircuits *circuits = new_circuits(circuit_count);
    QraceRunOptions *options = NULL;
    QraceJob *job = NULL;
    CHECK(qrace_run_options_new(&options) == QRACE_OK);
    CHECK(qrace_run_options_set_shots(options, shots) == QRACE_OK);
    CHECK(qrace_backend_run(backend, circuits, options, &job) == QRACE_OK);
    qrace_run_options_free(options);
    qrace_circuits_free(circuits);
    qrace_backend_free(backend);
    return job;
}

static void the_backends_of_a_server_are_listed(const char *url) {
    QraceProvider *provider = new_provider(url);
    QraceBackends *backends = NULL;
    QraceBackend *backend = NULL;
    QraceBackendInfo info;
    size_t count = 0;

    CHECK(qrace_provider_get_backends(provider, &backends) == QRACE_OK);
    CHECK(qrace_backends_get_count(backends, &count) == QRACE_OK);
    CHECK(count == 2);
    CHECK(qrace_backends_get_backend(backends, 2, &backend) == QRACE_INVALID_INPUT);
    CHECK(qrace_backends_get_backend(backends, 0, &backend) == QRACE_OK);
    qrace_backends_free(backends);
    CHECK(qrace_backend_get_info(backend, &info) == QRACE_OK);
    CHECK(strcmp(info.name, "sim_3q") == 0);
    CHECK(strcmp(info.version, "2027.1.0-rc.2") == 0);
    CHECK(strcmp(info.description, "Three qubits in a row") == 0);
    CHECK(info.num_qubits == 3 && info.is_online && info.is_simulator);
    qrace_backend_free(backend);
    CHECK(qrace_provider_get_backend(provider, "none", &backend) == QRACE_INVALID_INPUT);
    CHECK(backend == NULL);
    qrace_provider_free(provider);
}

static void a_backend_gives_the_target_of_its_circuits(const char *url) {
    QraceBackend *backend = get_simulator(url);
    QraceTarget *target = NULL;
    size_t count = 0;

    CHECK(qrace_backend_get_target(backend, &target) == QRACE_OK);
    CHECK(qrace_target_get_coupling_count(target, &count) == QRACE_OK);
    CHECK(count == 2);
    qrace_target_free(target);
    qrace_backend_free(backend);
}

static void the_circuits_of_a_job_are_run_and_counted(const char *url) {
    QraceJob *job = send_job(url, 2, 100);
    QraceJobStatus status = QRACE_JOB_FAILED;
    QraceJobResult *result = NULL;
    QraceCounts *counts = NULL;
    QraceCount entry;
    size_t circuit_count = 0;
    uint64_t shots = 0;

    CHECK(qrace_job_get_status(job, &status) == QRACE_OK);
    CHECK(status == QRACE_JOB_QUEUED);
    CHECK(qrace_job_wait(job, 60, &status) == QRACE_OK);
    CHECK(status == QRACE_JOB_DONE);
    CHECK(qrace_job_get_result(job, &result) == QRACE_OK);
    qrace_job_free(job);
    CHECK(qrace_job_result_get_shots(result, &shots) == QRACE_OK);
    CHECK(shots == 100);
    CHECK(qrace_job_result_get_circuit_count(result, &circuit_count) == QRACE_OK);
    CHECK(circuit_count == 2);
    CHECK(qrace_job_result_get_counts(result, 2, &counts) == QRACE_INVALID_INPUT);
    CHECK(qrace_job_result_get_counts(result, 1, &counts) == QRACE_OK);
    qrace_job_result_free(result);
    CHECK(qrace_counts_get(counts, 1, &entry) == QRACE_OK);
    CHECK(strcmp(entry.key, "11") == 0 && entry.count == 50);
    qrace_counts_free(counts);
}

static void a_job_is_found_by_its_id(const char *url) {
    QraceProvider *provider = new_provider(url);
    QraceJob *sent = send_job(url, 1, 10);
    QraceJob *found = NULL;
    QraceJobResult *result = NULL;
    const char *job_id = NULL;

    CHECK(qrace_job_get_id(sent, &job_id) == QRACE_OK);
    CHECK(qrace_provider_get_job(provider, job_id, &found) == QRACE_OK);
    CHECK(qrace_job_cancel(found) == QRACE_UNSUPPORTED);
    CHECK(qrace_job_get_result(found, &result) == QRACE_OK);
    qrace_job_result_free(result);
    qrace_job_free(found);
    qrace_job_free(sent);
    qrace_provider_free(provider);
}

static void a_job_is_cancelled(const char *url) {
    QraceJob *job = send_job(url, 1, 10);
    QraceJobStatus status = QRACE_JOB_FAILED;

    CHECK(qrace_job_cancel(job) == QRACE_OK);
    CHECK(qrace_job_get_status(job, &status) == QRACE_OK);
    CHECK(status == QRACE_JOB_CANCELLED);
    qrace_job_free(job);
}

static void a_job_that_does_not_end_is_waited_for_no_longer_than_asked(const char *url) {
    QraceProvider *provider = new_provider(url);
    QraceJob *job = NULL;
    QraceJobStatus status = QRACE_JOB_FAILED;

    CHECK(qrace_provider_get_job(provider, "queued-job", &job) == QRACE_OK);
    CHECK(qrace_job_wait(job, 0.01, &status) == QRACE_OK);
    CHECK(status == QRACE_JOB_QUEUED);
    CHECK(qrace_job_wait(job, -1, &status) == QRACE_INVALID_INPUT);
    CHECK(qrace_job_wait(job, NAN, &status) == QRACE_INVALID_INPUT);
    qrace_job_free(job);
    qrace_provider_free(provider);
}

static void what_goes_wrong_has_a_status_of_its_own(const char *url) {
    QraceProvider *provider = new_provider(url);
    QraceProvider *nowhere = NULL;
    QraceBackend *backend = get_simulator(url);
    QraceBackends *backends = NULL;
    QraceCircuits *circuits = new_circuits(0);
    QraceJob *job = NULL;
    QraceJobResult *result = NULL;

    CHECK(qrace_provider_get_job(provider, "failed-job", &job) == QRACE_OK);
    CHECK(qrace_job_get_result(job, &result) == QRACE_BACKEND_ERROR);
    CHECK(strstr(qrace_last_error_message(), "qubit 0 is not calibrated") != NULL);
    qrace_job_free(job);
    CHECK(qrace_backend_run(backend, circuits, NULL, &job) == QRACE_INVALID_INPUT);
    CHECK(job == NULL);
    /* Nothing listens on port 1. */
    CHECK(qrace_provider_new("http://127.0.0.1:1", NULL, &nowhere) == QRACE_OK);
    CHECK(qrace_provider_get_backends(nowhere, &backends) == QRACE_CONNECTION_ERROR);
    qrace_provider_free(nowhere);
    qrace_circuits_free(circuits);
    qrace_backend_free(backend);
    qrace_provider_free(provider);
}

/* The key file is found from the folder that the program is run in: that of the C ABI's crate. */
static void a_client_with_a_key_sends_jobs_for_its_users(const char *url) {
    QraceProvider *backend_itself = NULL;
    QraceProvider *of_ada = NULL;
    QraceBackend *backend = NULL;
    QraceCircuits *circuits = new_circuits(1);
    QraceJob *job = NULL;
    QraceJob *found = NULL;
    const char *job_id = NULL;

    CHECK(qrace_provider_new_with_key(url, "lab", "missing.key", &backend_itself) == QRACE_INVALID_INPUT);
    CHECK(qrace_provider_new_with_key(url, "lab", CLIENT_KEY, &backend_itself) == QRACE_OK);
    CHECK(qrace_provider_get_for_user(backend_itself, "ada", &of_ada) == QRACE_OK);
    CHECK(qrace_provider_get_backend(of_ada, "sim_3q", &backend) == QRACE_OK);
    CHECK(qrace_backend_run(backend, circuits, NULL, &job) == QRACE_OK);
    CHECK(qrace_job_get_id(job, &job_id) == QRACE_OK);
    CHECK(qrace_provider_get_job(backend_itself, job_id, &found) == QRACE_INVALID_INPUT);
    CHECK(qrace_provider_get_job(of_ada, job_id, &found) == QRACE_OK);
    CHECK(qrace_job_cancel(found) == QRACE_OK);
    qrace_job_free(found);
    qrace_job_free(job);
    qrace_circuits_free(circuits);
    qrace_backend_free(backend);
    qrace_provider_free(of_ada);
    qrace_provider_free(backend_itself);
}

int main(int argc, char **argv) {
    CHECK(argc == 2);
    a_client_with_a_key_sends_jobs_for_its_users(argv[1]);
    the_backends_of_a_server_are_listed(argv[1]);
    a_backend_gives_the_target_of_its_circuits(argv[1]);
    the_circuits_of_a_job_are_run_and_counted(argv[1]);
    a_job_is_found_by_its_id(argv[1]);
    a_job_is_cancelled(argv[1]);
    a_job_that_does_not_end_is_waited_for_no_longer_than_asked(argv[1]);
    what_goes_wrong_has_a_status_of_its_own(argv[1]);
    return 0;
}
