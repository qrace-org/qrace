/*
 * This code is part of alqontrol.
 *
 * (C) Copyright Chalmers Next Labs 2026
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

static AlqProvider *new_provider(const char *url) {
    AlqProvider *provider = NULL;
    CHECK(alq_provider_new(url, "app-token", &provider) == ALQ_OK);
    return provider;
}

static AlqBackend *get_simulator(const char *url) {
    AlqProvider *provider = new_provider(url);
    AlqBackend *backend = NULL;
    CHECK(alq_provider_get_backend(provider, "sim_3q", &backend) == ALQ_OK);
    alq_provider_free(provider);
    return backend;
}

/* A circuit that measures two qubits, `count` times in a list. */
static AlqCircuits *new_circuits(size_t count) {
    AlqQuantumCircuit *circuit = NULL;
    AlqCircuits *circuits = NULL;
    size_t index;
    CHECK(alq_quantum_circuit_new(2, 2, &circuit) == ALQ_OK);
    CHECK(alq_quantum_circuit_measure(circuit, 0, 0) == ALQ_OK);
    CHECK(alq_quantum_circuit_measure(circuit, 1, 1) == ALQ_OK);
    CHECK(alq_circuits_new(&circuits) == ALQ_OK);
    for (index = 0; index < count; index++) {
        CHECK(alq_circuits_add(circuits, circuit) == ALQ_OK);
    }
    alq_quantum_circuit_free(circuit);
    return circuits;
}

static AlqJob *send_job(const char *url, size_t circuit_count, uint64_t shots) {
    AlqBackend *backend = get_simulator(url);
    AlqCircuits *circuits = new_circuits(circuit_count);
    AlqRunOptions *options = NULL;
    AlqJob *job = NULL;
    CHECK(alq_run_options_new(&options) == ALQ_OK);
    CHECK(alq_run_options_set_shots(options, shots) == ALQ_OK);
    CHECK(alq_backend_run(backend, circuits, options, &job) == ALQ_OK);
    alq_run_options_free(options);
    alq_circuits_free(circuits);
    alq_backend_free(backend);
    return job;
}

static void the_backends_of_a_server_are_listed(const char *url) {
    AlqProvider *provider = new_provider(url);
    AlqBackends *backends = NULL;
    AlqBackend *backend = NULL;
    AlqBackendInfo info;
    size_t count = 0;

    CHECK(alq_provider_get_backends(provider, &backends) == ALQ_OK);
    CHECK(alq_backends_get_count(backends, &count) == ALQ_OK);
    CHECK(count == 2);
    CHECK(alq_backends_get_backend(backends, 2, &backend) == ALQ_INVALID_INPUT);
    CHECK(alq_backends_get_backend(backends, 0, &backend) == ALQ_OK);
    alq_backends_free(backends);
    CHECK(alq_backend_get_info(backend, &info) == ALQ_OK);
    CHECK(strcmp(info.name, "sim_3q") == 0);
    CHECK(strcmp(info.version, "2026.12.0") == 0);
    CHECK(strcmp(info.description, "Three qubits in a row") == 0);
    CHECK(info.num_qubits == 3 && info.is_online && info.is_simulator);
    alq_backend_free(backend);
    CHECK(alq_provider_get_backend(provider, "none", &backend) == ALQ_INVALID_INPUT);
    CHECK(backend == NULL);
    alq_provider_free(provider);
}

static void a_backend_gives_the_target_of_its_circuits(const char *url) {
    AlqBackend *backend = get_simulator(url);
    AlqTarget *target = NULL;
    size_t count = 0;

    CHECK(alq_backend_get_target(backend, &target) == ALQ_OK);
    CHECK(alq_target_get_coupling_count(target, &count) == ALQ_OK);
    CHECK(count == 2);
    alq_target_free(target);
    alq_backend_free(backend);
}

static void the_circuits_of_a_job_are_run_and_counted(const char *url) {
    AlqJob *job = send_job(url, 2, 100);
    AlqJobStatus status = ALQ_JOB_FAILED;
    AlqJobResult *result = NULL;
    AlqCounts *counts = NULL;
    AlqCount entry;
    size_t circuit_count = 0;
    uint64_t shots = 0;

    CHECK(alq_job_get_status(job, &status) == ALQ_OK);
    CHECK(status == ALQ_JOB_QUEUED);
    CHECK(alq_job_wait(job, 60, &status) == ALQ_OK);
    CHECK(status == ALQ_JOB_DONE);
    CHECK(alq_job_get_result(job, &result) == ALQ_OK);
    alq_job_free(job);
    CHECK(alq_job_result_get_shots(result, &shots) == ALQ_OK);
    CHECK(shots == 100);
    CHECK(alq_job_result_get_circuit_count(result, &circuit_count) == ALQ_OK);
    CHECK(circuit_count == 2);
    CHECK(alq_job_result_get_counts(result, 2, &counts) == ALQ_INVALID_INPUT);
    CHECK(alq_job_result_get_counts(result, 1, &counts) == ALQ_OK);
    alq_job_result_free(result);
    CHECK(alq_counts_get(counts, 1, &entry) == ALQ_OK);
    CHECK(strcmp(entry.key, "11") == 0 && entry.count == 50);
    alq_counts_free(counts);
}

static void a_job_is_found_by_its_id(const char *url) {
    AlqProvider *provider = new_provider(url);
    AlqJob *sent = send_job(url, 1, 10);
    AlqJob *found = NULL;
    AlqJobResult *result = NULL;
    const char *job_id = NULL;

    CHECK(alq_job_get_id(sent, &job_id) == ALQ_OK);
    CHECK(alq_provider_get_job(provider, job_id, &found) == ALQ_OK);
    CHECK(alq_job_cancel(found) == ALQ_UNSUPPORTED);
    CHECK(alq_job_get_result(found, &result) == ALQ_OK);
    alq_job_result_free(result);
    alq_job_free(found);
    alq_job_free(sent);
    alq_provider_free(provider);
}

static void a_job_is_cancelled(const char *url) {
    AlqJob *job = send_job(url, 1, 10);
    AlqJobStatus status = ALQ_JOB_FAILED;

    CHECK(alq_job_cancel(job) == ALQ_OK);
    CHECK(alq_job_get_status(job, &status) == ALQ_OK);
    CHECK(status == ALQ_JOB_CANCELLED);
    alq_job_free(job);
}

static void a_job_that_does_not_end_is_waited_for_no_longer_than_asked(const char *url) {
    AlqProvider *provider = new_provider(url);
    AlqJob *job = NULL;
    AlqJobStatus status = ALQ_JOB_FAILED;

    CHECK(alq_provider_get_job(provider, "queued-job", &job) == ALQ_OK);
    CHECK(alq_job_wait(job, 0.01, &status) == ALQ_OK);
    CHECK(status == ALQ_JOB_QUEUED);
    CHECK(alq_job_wait(job, -1, &status) == ALQ_INVALID_INPUT);
    CHECK(alq_job_wait(job, NAN, &status) == ALQ_INVALID_INPUT);
    alq_job_free(job);
    alq_provider_free(provider);
}

static void what_goes_wrong_has_a_status_of_its_own(const char *url) {
    AlqProvider *provider = new_provider(url);
    AlqProvider *nowhere = NULL;
    AlqBackend *backend = get_simulator(url);
    AlqBackends *backends = NULL;
    AlqCircuits *circuits = new_circuits(0);
    AlqJob *job = NULL;
    AlqJobResult *result = NULL;

    CHECK(alq_provider_get_job(provider, "failed-job", &job) == ALQ_OK);
    CHECK(alq_job_get_result(job, &result) == ALQ_BACKEND_ERROR);
    CHECK(strstr(alq_last_error_message(), "qubit 0 is not calibrated") != NULL);
    alq_job_free(job);
    CHECK(alq_backend_run(backend, circuits, NULL, &job) == ALQ_INVALID_INPUT);
    CHECK(job == NULL);
    /* Nothing listens on port 1. */
    CHECK(alq_provider_new("http://127.0.0.1:1", NULL, &nowhere) == ALQ_OK);
    CHECK(alq_provider_get_backends(nowhere, &backends) == ALQ_CONNECTION_ERROR);
    alq_provider_free(nowhere);
    alq_circuits_free(circuits);
    alq_backend_free(backend);
    alq_provider_free(provider);
}

/* The key file is found from the folder that the program is run in: that of the C ABI's crate. */
static void a_client_with_a_key_sends_jobs_for_its_users(const char *url) {
    AlqProvider *backend_itself = NULL;
    AlqProvider *of_ada = NULL;
    AlqBackend *backend = NULL;
    AlqCircuits *circuits = new_circuits(1);
    AlqJob *job = NULL;
    AlqJob *found = NULL;
    const char *job_id = NULL;

    CHECK(alq_provider_new_with_key(url, "lab", "missing.key", &backend_itself) == ALQ_INVALID_INPUT);
    CHECK(alq_provider_new_with_key(url, "lab", CLIENT_KEY, &backend_itself) == ALQ_OK);
    CHECK(alq_provider_get_for_user(backend_itself, "ada", &of_ada) == ALQ_OK);
    CHECK(alq_provider_get_backend(of_ada, "sim_3q", &backend) == ALQ_OK);
    CHECK(alq_backend_run(backend, circuits, NULL, &job) == ALQ_OK);
    CHECK(alq_job_get_id(job, &job_id) == ALQ_OK);
    CHECK(alq_provider_get_job(backend_itself, job_id, &found) == ALQ_INVALID_INPUT);
    CHECK(alq_provider_get_job(of_ada, job_id, &found) == ALQ_OK);
    CHECK(alq_job_cancel(found) == ALQ_OK);
    alq_job_free(found);
    alq_job_free(job);
    alq_circuits_free(circuits);
    alq_backend_free(backend);
    alq_provider_free(of_ada);
    alq_provider_free(backend_itself);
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
