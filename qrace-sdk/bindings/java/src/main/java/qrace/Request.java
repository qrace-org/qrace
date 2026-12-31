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

package qrace;

import qrace.generated.QraceApi;
import qrace.generated.QraceRequest;
import qrace.generated.QraceRequests;
import java.time.Instant;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/**
 * What a user asked a cloud for, and what became of it.
 *
 * @param id What the cloud knows it by.
 * @param kind What it asks for, as the cloud names it: {@code time}, {@code new-project}, {@code pulses} or
 *     {@code membership}.
 * @param projectName The name of the project it is about.
 * @param qpuSeconds The seconds that it asks for, or 0 if it is for something else.
 * @param reason Why, as its user said.
 * @param status Where it is.
 * @param answer What the one who decided had to say, or an empty text.
 * @param grantedQpuSeconds The seconds that it was granted, or 0.
 * @param createdAt When it was made.
 */
public record Request(
    String id,
    String kind,
    String projectName,
    double qpuSeconds,
    String reason,
    RequestStatus status,
    String answer,
    double grantedQpuSeconds,
    Instant createdAt) {
    /** Copies requests out of the library, and frees what it has for them. */
    static List<Request> readAll(QraceRequests handle) {
        try (handle) {
            List<Request> requests = new ArrayList<>();
            long count = QraceApi.requestsGetCount(handle);
            for (long index = 0; index < count; index++) {
                requests.add(read(QraceApi.requestsGetRequest(handle, index)));
            }
            return requests;
        }
    }

    private static Request read(QraceRequest found) {
        return new Request(
            Objects.requireNonNullElse(found.id(), ""),
            Objects.requireNonNullElse(found.kind(), ""),
            Objects.requireNonNullElse(found.projectName(), ""),
            found.qpuSeconds(),
            Objects.requireNonNullElse(found.reason(), ""),
            RequestStatus.valueOf(found.status().name()),
            Objects.requireNonNullElse(found.answer(), ""),
            found.grantedQpuSeconds(),
            Times.read(found.createdAt()));
    }
}
