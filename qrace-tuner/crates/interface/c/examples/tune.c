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

/* Tunes a qubit of a chip to a node, and prints how it goes and what it found.
 *
 *     tune CHIP_FOLDER q06 cluster0=127.0.0.1:5025 ramsey_correction
 *
 * The chip folder holds device_config.toml, node_config.toml and hardware.json, as the test chips do; the
 * cluster is the hardware configuration's, at the address given. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "qrace_tuner.h"

/* The text of a file in a folder, or NULL; the caller frees it. */
static char *read_file(const char *folder, const char *name) {
    char path[4096];
    snprintf(path, sizeof path, "%s/%s", folder, name);
    FILE *file = fopen(path, "rb");
    if (file == NULL) {
        return NULL;
    }
    fseek(file, 0, SEEK_END);
    long size = ftell(file);
    fseek(file, 0, SEEK_SET);
    char *text = malloc((size_t)size + 1);
    if (text != NULL && fread(text, 1, (size_t)size, file) == (size_t)size) {
        text[size] = '\0';
    }
    fclose(file);
    return text;
}

/* Reads a document of the chip folder into a handle, with the function that reads its type. */
#define READ_DOCUMENT(reader, folder, name, format, handle)                    \
    do {                                                                       \
        char *text = read_file(folder, name);                                  \
        if (text == NULL) {                                                    \
            fprintf(stderr, "cannot read %s/%s\n", folder, name);              \
            return 2;                                                          \
        }                                                                      \
        QraceTunerStatus read_status = reader(text, format, &handle);            \
        free(text);                                                            \
        if (read_status != QRACE_TUNER_OK) {                                     \
            fprintf(stderr, "%s: %s\n", name, qrace_tuner_last_error_message()); \
            return 1;                                                          \
        }                                                                      \
    } while (0)

/* Prints the fits of the element at an index of a run. */
static void print_fits(const char *node, const char *element, const QraceTunerRun *run, size_t index) {
    QraceTunerFits *fits = NULL;
    size_t count = 0;
    qrace_tuner_run_get_fits(run, index, &fits);
    qrace_tuner_fits_get_count(fits, &count);
    for (size_t fit_index = 0; fit_index < count; fit_index++) {
        QraceTunerFit fit;
        qrace_tuner_fits_get(fits, fit_index, &fit);
        printf("%s %s %s = %g\n", node, element, fit.name, fit.value);
    }
    qrace_tuner_fits_free(fits);
}

/* Prints what a node found of each of its elements. */
static void print_run(const char *node, const QraceTunerRun *run) {
    size_t count = 0;
    qrace_tuner_run_get_count(run, &count);
    for (size_t index = 0; index < count; index++) {
        QraceTunerOutcome outcome;
        qrace_tuner_run_get(run, index, &outcome);
        if (outcome.status == QRACE_TUNER_OK) {
            print_fits(node, outcome.element, run, index);
        } else {
            printf("%s %s not calibrated: %s\n", node, outcome.element, outcome.message);
        }
    }
}

/* Prints the event a tune is at. */
static void print_event(const QraceTunerTune *tune) {
    QraceTunerEvent event;
    qrace_tuner_tune_get_event(tune, &event);
    if (event.kind == QRACE_TUNER_STARTED) {
        printf("started %s for %zu elements\n", event.node, event.element_count);
        return;
    }
    QraceTunerRun *run = NULL;
    qrace_tuner_tune_get_run(tune, &run);
    print_run(event.node, run);
    qrace_tuner_run_free(run);
}

/* Tunes to a node, printing each event as it comes, and counts them. */
static QraceTunerStatus tune_to(const QraceTunerSession *session, const char *target, int *events) {
    QraceTunerTune *tune = NULL;
    bool has_event = false;
    QraceTunerStatus status = qrace_tuner_start_tune(session, target, &tune);
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_tune_advance(tune, &has_event);
    }
    while (status == QRACE_TUNER_OK && has_event) {
        *events += 1;
        print_event(tune);
        status = qrace_tuner_tune_advance(tune, &has_event);
    }
    qrace_tuner_tune_free(tune);
    return status;
}

/* Opens a session for one qubit on one cluster with the chip folder's documents, or gives the code to exit
 * with. */
static int open_session(const char *folder, const char *qubit, const char *cluster_name,
                        const char *address, QraceTunerSession **session) {
    QraceTunerDeviceConfig *device = NULL;
    QraceTunerNodeConfig *nodes = NULL;
    QraceTunerHardwareConfig *hardware = NULL;
    READ_DOCUMENT(qrace_tuner_device_config_read, folder, "device_config.toml", QRACE_CONTROL_FORMAT_TOML, device);
    READ_DOCUMENT(qrace_tuner_node_config_read, folder, "node_config.toml", QRACE_CONTROL_FORMAT_TOML, nodes);
    READ_DOCUMENT(qrace_tuner_hardware_config_read, folder, "hardware.json", QRACE_CONTROL_FORMAT_JSON, hardware);

    const char *qubits[] = {qubit};
    QraceTunerSessionConfig *config = NULL;
    QraceTunerStatus status = qrace_tuner_session_config_new(qubits, 1, device, hardware, &config);
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_session_config_set_node_config(config, nodes);
    }
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_session_config_add_cluster(config, cluster_name, address);
    }
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_open(config, session);
    }
    /* The configuration holds copies of the documents, and the session one of the configuration. */
    qrace_tuner_session_config_free(config);
    qrace_tuner_device_config_free(device);
    qrace_tuner_node_config_free(nodes);
    qrace_tuner_hardware_config_free(hardware);
    if (status != QRACE_TUNER_OK) {
        fprintf(stderr, "open: %s\n", qrace_tuner_last_error_message());
        return 1;
    }
    return 0;
}

/* Prints how many events the tune sent, what the session knows and its device file. */
static void print_outcome(int events, const char *results, const char *device_file) {
    printf("events %d\n", events);
    printf("results %s\n", results);
    printf("device file\n%s", device_file);
}

/* What the session knows of the device, as JSON, for the caller to free. */
static QraceTunerStatus read_results(const QraceTunerSession *session, char **results) {
    QraceTunerDeviceState *state = NULL;
    QraceTunerStatus status = qrace_tuner_get_device_state(session, &state);
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_device_state_to_json(state, results);
    }
    qrace_tuner_device_state_free(state);
    return status;
}

/* Tunes to a node, then prints what the session knows and its device file, or gives the code to exit with. */
static int tune_and_print(QraceTunerSession *session, const char *target) {
    int events = 0;
    char *results = NULL;
    char *device_file = NULL;
    int failure = 0;
    if (tune_to(session, target, &events) != QRACE_TUNER_OK ||
        read_results(session, &results) != QRACE_TUNER_OK ||
        qrace_tuner_get_device_file(session, &device_file) != QRACE_TUNER_OK) {
        fprintf(stderr, "tune: %s\n", qrace_tuner_last_error_message());
        failure = 1;
    } else {
        print_outcome(events, results, device_file);
    }
    qrace_tuner_free_string(results);
    qrace_tuner_free_string(device_file);
    return failure;
}

int main(int argc, char **argv) {
    if (argc != 5) {
        fprintf(stderr, "usage: %s CHIP_FOLDER QUBIT CLUSTER=ADDRESS TARGET\n", argv[0]);
        return 2;
    }
    const char *folder = argv[1];
    char *cluster_name = argv[3];
    char *address = strchr(cluster_name, '=');
    if (address == NULL) {
        fprintf(stderr, "the cluster is NAME=ADDRESS\n");
        return 2;
    }
    *address++ = '\0';

    QraceTunerSession *session = NULL;
    int failure = open_session(folder, argv[2], cluster_name, address, &session);
    if (failure != 0) {
        return failure;
    }
    failure = tune_and_print(session, argv[4]);
    qrace_tuner_close(session);
    return failure;
}
