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
import qrace.generated.QraceBackends;
import qrace.generated.QraceProvider;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/** A server that knows some quantum computers. A call that asks it returns once it has answered. */
public final class Provider implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final QraceProvider handle;

    /**
     * Makes a provider of the cloud at an address. Nothing is sent yet.
     *
     * @param url Where the cloud is, on the internet, on a network or on this computer.
     * @param token One that its page Tokens gave.
     */
    public Provider(String url, String token) {
        String checkedUrl = Arguments.checkText(url, "url");
        String checkedToken = Arguments.checkText(token, "token");
        handle = QraceApi.providerNew(checkedUrl, checkedToken);
    }

    private Provider(QraceProvider handle) {
        this.handle = handle;
    }

    /**
     * Makes a provider of a runner itself, with no cloud in between. Nothing is sent yet.
     *
     * @param url Where the runner is.
     * @param client The name that its admin registered this program's public key under.
     * @param keyFile The PEM file of its private key, which signs each request and is never sent.
     */
    public static Provider withKey(String url, String client, Path keyFile) {
        String checkedUrl = Arguments.checkText(url, "url");
        String checkedClient = Arguments.checkText(client, "client");
        return new Provider(QraceApi.providerNewWithKey(checkedUrl, checkedClient, keyFile.toString()));
    }

    /** Gives the same runner for one of the client's own users, whose jobs no other user sees. */
    public Provider forUser(String user) {
        return new Provider(QraceApi.providerGetForUser(getHandle(), Arguments.checkText(user, "user")));
    }

    /** Asks the server for the quantum computers it knows, those that are offline too. */
    public List<Backend> backends() {
        try (QraceBackends list = QraceApi.providerGetBackends(getHandle())) {
            List<Backend> backends = new ArrayList<>();
            long count = QraceApi.backendsGetCount(list);
            for (long index = 0; index < count; index++) {
                backends.add(new Backend(QraceApi.backendsGetBackend(list, index)));
            }
            return List.copyOf(backends);
        }
    }

    /** Asks the server for the quantum computer of a name. */
    public Backend getBackend(String name) {
        Objects.requireNonNull(name, "name");
        return new Backend(QraceApi.providerGetBackend(getHandle(), Arguments.checkText(name, "name")));
    }

    /** Asks the server for a job that was sent before, from this program or another. */
    public Job job(String jobId) {
        Objects.requireNonNull(jobId, "jobId");
        return new Job(QraceApi.providerGetJob(getHandle(), Arguments.checkText(jobId, "jobId")));
    }

    /** Asks the cloud for the projects of the token's user, by name. The token must be for no project. */
    public List<Project> projects() {
        return Project.readAll(QraceApi.providerGetProjects(getHandle()));
    }

    /**
     * Asks the cloud for what the token's user asked for, the newest first, with the answers. The token must be for no
     * project.
     */
    public List<Request> requests() {
        return Request.readAll(QraceApi.providerGetRequests(getHandle()));
    }

    /**
     * Asks the administrators of the cloud for more time for a project, and gives the id of the request. Their answer is
     * in {@link #requests}, once they have decided. The token must be for no project.
     *
     * @param projectId The id of one of the {@link #projects}.
     * @param qpuSeconds How many seconds more.
     * @param reason Why, for the administrators to read.
     */
    public String createTimeRequest(String projectId, double qpuSeconds, String reason) {
        return QraceApi.providerCreateTimeRequest(
            getHandle(),
            Arguments.checkText(projectId, "projectId"),
            qpuSeconds,
            Arguments.checkText(reason, "reason"));
    }

    /** Gives the memory of the provider back now. */
    @Override
    public void close() {
        handle.close();
    }

    private QraceProvider getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the provider is closed");
        }
        return handle;
    }
}
