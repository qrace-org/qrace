// This code is part of alqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

package alqontrol;

import alqontrol.generated.AlqApi;
import alqontrol.generated.AlqBackends;
import alqontrol.generated.AlqProvider;
import java.util.ArrayList;
import java.util.List;
import java.util.Objects;

/** A server that knows some quantum computers. A call that asks it returns once it has answered. */
public final class Provider implements AutoCloseable {
    static {
        NativeLibrary.load();
    }

    private final AlqProvider handle;

    /** Makes a provider of a server that has no accounts. Nothing is sent yet. */
    public Provider(String url) {
        this(url, null);
    }

    /**
     * Makes a provider of the server at an address. Nothing is sent yet.
     *
     * @param url Where the server is, on the internet, on a network or on this computer.
     * @param token The app token of an account on it, or null for a server without accounts.
     */
    public Provider(String url, String token) {
        String checkedUrl = Arguments.checkText(url, "url");
        String checkedToken = token == null ? null : Arguments.checkText(token, "token");
        handle = AlqApi.providerNew(checkedUrl, checkedToken);
    }

    /** Asks the server for the quantum computers it knows, those that are offline too. */
    public List<Backend> backends() {
        try (AlqBackends list = AlqApi.providerGetBackends(getHandle())) {
            List<Backend> backends = new ArrayList<>();
            long count = AlqApi.backendsGetCount(list);
            for (long index = 0; index < count; index++) {
                backends.add(new Backend(AlqApi.backendsGetBackend(list, index)));
            }
            return List.copyOf(backends);
        }
    }

    /** Asks the server for the quantum computer of a name. */
    public Backend getBackend(String name) {
        Objects.requireNonNull(name, "name");
        return new Backend(AlqApi.providerGetBackend(getHandle(), Arguments.checkText(name, "name")));
    }

    /** Asks the server for a job that was sent before, from this program or another. */
    public Job job(String jobId) {
        Objects.requireNonNull(jobId, "jobId");
        return new Job(AlqApi.providerGetJob(getHandle(), Arguments.checkText(jobId, "jobId")));
    }

    /** Gives the memory of the provider back now. */
    @Override
    public void close() {
        handle.close();
    }

    private AlqProvider getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the provider is closed");
        }
        return handle;
    }
}
