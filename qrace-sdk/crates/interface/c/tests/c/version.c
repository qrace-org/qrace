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

/* The library says its version. */

#include <stdio.h>

#include "check.h"

static void the_version_is_a_year_a_month_and_a_number(void) {
    char *version = NULL;

    QraceStatus status = qrace_get_version(&version);

    CHECK(status == QRACE_OK);
    int year = 0, month = 0, number = -1;
    CHECK(sscanf(version, "%d.%d.%d", &year, &month, &number) == 3);
    CHECK(year >= 2026 && month >= 1 && month <= 12 && number >= 0);
    qrace_free_string(version);
}

int main(void) {
    the_version_is_a_year_a_month_and_a_number();
    return 0;
}
