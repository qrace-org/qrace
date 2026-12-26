/*
 * This code is part of rfqontrol-tuner.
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

/* Tunes a qubit of a chip to a node, and prints how it goes and what it found.
 *
 *     tune CHIP_FOLDER q06 cluster0=127.0.0.1:5025 ramsey_correction
 *
 * The chip folder holds device_config.toml, node_config.toml and hardware.json, as the test chips do; the
 * cluster is the hardware configuration's, at the address given. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#include "rfqontrol_tuner.h"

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
        RfqTunerStatus read_status = reader(text, format, &handle);            \
        free(text);                                                            \
        if (read_status != RFQ_TUNER_OK) {                                     \
            fprintf(stderr, "%s: %s\n", name, rfq_tuner_last_error_message()); \
            return 1;                                                          \
        }                                                                      \
    } while (0)

static void print_fits(const char *node, const RfqTunerRun *run) {
    size_t count = 0;
    rfq_tuner_run_get_count(run, &count);
    for (size_t index = 0; index < count; index++) {
        RfqTunerOutcome outcome;
        rfq_tuner_run_get(run, index, &outcome);
        if (outcome.status != RFQ_TUNER_OK) {
            printf("%s %s not calibrated: %s\n", node, outcome.element, outcome.message);
            continue;
        }
        size_t fit_count = 0;
        rfq_tuner_fits_get_count(outcome.fits, &fit_count);
        for (size_t fit_index = 0; fit_index < fit_count; fit_index++) {
            RfqTunerFit fit;
            rfq_tuner_fits_get(outcome.fits, fit_index, &fit);
            printf("%s %s %s = %g\n", node, outcome.element, fit.name, fit.value);
        }
    }
}

static void on_progress(const RfqTunerEvent *event, void *context) {
    int *events = context;
    *events += 1;
    if (event->kind == RFQ_TUNER_STARTED) {
        printf("started %s for %zu elements\n", event->node, event->element_count);
    } else {
        print_fits(event->node, event->run);
    }
}

/* Opens a session for one qubit on one cluster with the chip folder's documents, or gives the code to exit
 * with. */
static int open_session(const char *folder, const char *qubit, const char *cluster_name,
                        const char *address, RfqTunerSession **session) {
    RfqTunerDeviceConfig *device = NULL;
    RfqTunerNodeConfig *nodes = NULL;
    RfqTunerHardwareConfig *hardware = NULL;
    READ_DOCUMENT(rfq_tuner_device_config_read, folder, "device_config.toml", RFQ_FORMAT_TOML, device);
    READ_DOCUMENT(rfq_tuner_node_config_read, folder, "node_config.toml", RFQ_FORMAT_TOML, nodes);
    READ_DOCUMENT(rfq_tuner_hardware_config_read, folder, "hardware.json", RFQ_FORMAT_JSON, hardware);

    const char *qubits[] = {qubit};
    RfqTunerCluster clusters[] = {{cluster_name, address}};
    RfqTunerSessionConfig config = {0};
    config.qubits = qubits;
    config.qubit_count = 1;
    config.device_config = device;
    config.node_config = nodes;
    config.hardware_config = hardware;
    config.clusters = clusters;
    config.cluster_count = 1;

    RfqTunerStatus status = rfq_tuner_open(&config, session);
    /* The session holds copies of the documents. */
    rfq_tuner_device_config_free(device);
    rfq_tuner_node_config_free(nodes);
    rfq_tuner_hardware_config_free(hardware);
    if (status != RFQ_TUNER_OK) {
        fprintf(stderr, "open: %s\n", rfq_tuner_last_error_message());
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
static RfqTunerStatus read_results(const RfqTunerSession *session, char **results) {
    RfqTunerDeviceState *state = NULL;
    RfqTunerStatus status = rfq_tuner_get_device_state(session, &state);
    if (status == RFQ_TUNER_OK) {
        status = rfq_tuner_device_state_to_json(state, results);
    }
    rfq_tuner_device_state_free(state);
    return status;
}

/* Tunes to a node, then prints what the session knows and its device file, or gives the code to exit with. */
static int tune_and_print(RfqTunerSession *session, const char *target) {
    int events = 0;
    char *results = NULL;
    char *device_file = NULL;
    int failure = 0;
    if (rfq_tuner_tune(session, target, on_progress, &events) != RFQ_TUNER_OK ||
        read_results(session, &results) != RFQ_TUNER_OK ||
        rfq_tuner_get_device_file(session, &device_file) != RFQ_TUNER_OK) {
        fprintf(stderr, "tune: %s\n", rfq_tuner_last_error_message());
        failure = 1;
    } else {
        print_outcome(events, results, device_file);
    }
    rfq_tuner_free_string(results);
    rfq_tuner_free_string(device_file);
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

    RfqTunerSession *session = NULL;
    int failure = open_session(folder, argv[2], cluster_name, address, &session);
    if (failure != 0) {
        return failure;
    }
    failure = tune_and_print(session, argv[4]);
    rfq_tuner_close(session);
    return failure;
}
