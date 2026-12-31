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
import qrace.generated.QraceProject;
import qrace.generated.QraceProjects;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/**
 * A group of users with time on the backends of a cloud.
 *
 * @param id What the cloud knows it by.
 * @param name What its users call it.
 * @param description What it is for, or an empty text.
 * @param isPersonal Whether it is the one that a user has to themselves.
 * @param isActive Whether it may run jobs.
 * @param isPulseAllowed Whether its jobs may have pulses of their own.
 * @param qpuSeconds The seconds left on the backends, which its last job may have made negative.
 */
public record Project(
    String id,
    String name,
    String description,
    boolean isPersonal,
    boolean isActive,
    boolean isPulseAllowed,
    double qpuSeconds) {
    /** Copies projects out of the library, and frees what it has for them. */
    static List<Project> readAll(QraceProjects handle) {
        try (handle) {
            List<Project> projects = new ArrayList<>();
            long count = QraceApi.projectsGetCount(handle);
            for (long index = 0; index < count; index++) {
                QraceProject found = QraceApi.projectsGetProject(handle, index);
                projects.add(new Project(
                    Objects.requireNonNullElse(found.id(), ""),
                    Objects.requireNonNullElse(found.name(), ""),
                    Objects.requireNonNullElse(found.description(), ""),
                    found.isPersonal(),
                    found.isActive(),
                    found.isPulseAllowed(),
                    found.qpuSeconds()));
            }
            return projects;
        }
    }
}
