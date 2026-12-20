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

/* Tunes the qubits of a session to a node, and prints how it goes and what it found.
 *
 *     tune session.json ramsey_correction
 *
 * session.json is the session's JSON: see rfq_tuner_open. */

#include <stdio.h>
#include <stdlib.h>

#include "rfqontrol_tuner.h"

static char *read_file(const char *path) {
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

static void on_progress(const char *event, void *context) {
    int *nodes = context;
    *nodes += 1;
    printf("progress %s\n", event);
}

int main(int argc, char **argv) {
    if (argc != 3) {
        fprintf(stderr, "usage: %s session.json target\n", argv[0]);
        return 2;
    }
    char *session_json = read_file(argv[1]);
    if (session_json == NULL) {
        fprintf(stderr, "cannot read %s\n", argv[1]);
        return 2;
    }

    RfqTunerSession *session = NULL;
    RfqTunerStatus status = rfq_tuner_open(session_json, &session);
    free(session_json);
    if (status != RFQ_TUNER_OK) {
        fprintf(stderr, "open: %s\n", rfq_tuner_last_error_message());
        return 1;
    }

    int events = 0;
    char *results = NULL;
    char *device_file = NULL;
    if (rfq_tuner_tune(session, argv[2], on_progress, &events) != RFQ_TUNER_OK ||
        rfq_tuner_get_results(session, &results) != RFQ_TUNER_OK ||
        rfq_tuner_get_device_file(session, &device_file) != RFQ_TUNER_OK) {
        fprintf(stderr, "tune: %s\n", rfq_tuner_last_error_message());
        rfq_tuner_close(session);
        return 1;
    }
    printf("events %d\n", events);
    printf("results %s\n", results);
    printf("device file\n%s", device_file);
    rfq_tuner_free_string(results);
    rfq_tuner_free_string(device_file);
    rfq_tuner_close(session);
    return 0;
}
