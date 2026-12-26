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

/* What a call that fails leaves for the caller to read, and what is refused without a crash. */

#include <pthread.h>
#include <string.h>

#include "check.h"

static void a_thread_that_has_not_failed_has_no_error(void) {
    CHECK(strcmp(alq_last_error_message(), "") == 0);
    CHECK(alq_last_error_kind() == ALQ_OK);
    CHECK(alq_last_error_line() == 0);
    CHECK(alq_last_error_column() == 0);
}

static void a_syntax_error_gives_its_line_and_column(void) {
    char *formatted = NULL;

    AlqStatus status = alq_format_qasm("qubit q;\nh q", &formatted);

    CHECK(status == ALQ_INVALID_INPUT);
    CHECK(alq_last_error_kind() == ALQ_INVALID_INPUT);
    CHECK(alq_last_error_line() == 2);
    CHECK(alq_last_error_column() == 4);
    const char *expected =
        "invalid input: line 2, column 4: expected ';' after a gate, found the end of the program";
    CHECK(strcmp(alq_last_error_message(), expected) == 0);
}

static void a_null_pointer_is_refused_by_its_name(void) {
    char *formatted = NULL;

    CHECK(alq_format_qasm(NULL, &formatted) == ALQ_INVALID_INPUT);
    CHECK(strcmp(alq_last_error_message(), "invalid input: 'qasm' is null") == 0);
    CHECK(alq_format_qasm("qubit q;", NULL) == ALQ_INVALID_INPUT);
    CHECK(strcmp(alq_last_error_message(), "invalid input: 'formatted' is null") == 0);
    alq_free_string(NULL);
}

static void a_failure_that_is_at_no_place_has_no_line(void) {
    char *formatted = NULL;
    CHECK(alq_format_qasm("qubit q;\nh q", &formatted) == ALQ_INVALID_INPUT);

    CHECK(alq_format_qasm(NULL, &formatted) == ALQ_INVALID_INPUT);

    CHECK(alq_last_error_line() == 0);
    CHECK(alq_last_error_column() == 0);
}

static void text_that_is_not_utf8_is_refused(void) {
    char *formatted = NULL;

    AlqStatus status = alq_format_qasm("qubit \xff;", &formatted);

    CHECK(status == ALQ_INVALID_INPUT);
    CHECK(strcmp(alq_last_error_message(), "invalid input: 'qasm' is not UTF-8 text") == 0);
    CHECK(formatted == NULL);
}

static void *fail_on_another_thread(void *unused) {
    (void)unused;
    a_thread_that_has_not_failed_has_no_error();
    char *formatted = NULL;
    CHECK(alq_format_qasm("qubit q;\nh q", &formatted) == ALQ_INVALID_INPUT);
    CHECK(alq_last_error_line() == 2);
    return NULL;
}

static void a_failure_is_read_on_the_thread_that_failed(void) {
    char *formatted = NULL;
    CHECK(alq_format_qasm(NULL, &formatted) == ALQ_INVALID_INPUT);
    pthread_t thread;

    CHECK(pthread_create(&thread, NULL, fail_on_another_thread, NULL) == 0);
    CHECK(pthread_join(thread, NULL) == 0);

    CHECK(strcmp(alq_last_error_message(), "invalid input: 'qasm' is null") == 0);
    CHECK(alq_last_error_line() == 0);
}

int main(void) {
    a_thread_that_has_not_failed_has_no_error();
    a_syntax_error_gives_its_line_and_column();
    a_null_pointer_is_refused_by_its_name();
    a_failure_that_is_at_no_place_has_no_line();
    text_that_is_not_utf8_is_refused();
    a_failure_is_read_on_the_thread_that_failed();
    return 0;
}
