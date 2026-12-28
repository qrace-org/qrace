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
import alqontrol.generated.AlqBackend;
import alqontrol.generated.AlqBackendInfo;
import alqontrol.generated.AlqCircuits;
import alqontrol.generated.AlqRunOptions;
import java.util.List;
import java.util.Objects;

/** A quantum computer, or a simulator of one, as the server said it was when it was asked for it. */
public final class Backend implements AutoCloseable {
    private final AlqBackend handle;
    private final AlqBackendInfo info;

    Backend(AlqBackend handle) {
        this.handle = handle;
        info = AlqApi.backendGetInfo(handle);
    }

    /** What the server knows it by. */
    public String name() {
        return Objects.requireNonNullElse(info.name(), "");
    }

    /** The version of what runs it. */
    public String version() {
        return Objects.requireNonNullElse(info.version(), "");
    }

    /** What its owners say of it, or an empty text. */
    public String description() {
        return Objects.requireNonNullElse(info.description(), "");
    }

    /** How many qubits it has. */
    public int numQubits() {
        return Math.toIntExact(info.numQubits());
    }

    /** Whether it takes jobs. */
    public boolean isOnline() {
        return info.isOnline();
    }

    /** Whether it simulates a quantum computer. */
    public boolean isSimulator() {
        return info.isSimulator();
    }

    /** Asks the server for its gates and which qubits it couples, to transpile a circuit to before it is run. */
    public Target target() {
        return new Target(AlqApi.backendGetTarget(getHandle()));
    }

    /** Sends a circuit to be run 1024 times, and gives the job without waiting for it. */
    public Job run(QuantumCircuit circuit) {
        return run(circuit, new RunOptions());
    }

    /** Sends a circuit to be run, and gives the job without waiting for it. */
    public Job run(QuantumCircuit circuit, RunOptions options) {
        Objects.requireNonNull(circuit, "circuit");
        return run(List.of(circuit), options);
    }

    /** Sends circuits to be run 1024 times each, as one job, and gives the job without waiting for it. */
    public Job run(List<QuantumCircuit> circuits) {
        return run(circuits, new RunOptions());
    }

    /**
     * Sends circuits to be run, as one job, and gives the job without waiting for it.
     *
     * @param circuits What is run. Qubit 0 of a circuit is qubit 0 of the backend, which refuses a gate on two
     *     qubits that it does not couple: a circuit of several qubits is best transpiled to {@link #target} first.
     * @param options How they are run.
     */
    public Job run(List<QuantumCircuit> circuits, RunOptions options) {
        Objects.requireNonNull(circuits, "circuits");
        Objects.requireNonNull(options, "options");
        try (AlqCircuits copies = AlqApi.circuitsNew();
            AlqRunOptions handleOfOptions = AlqApi.runOptionsNew()) {
            for (QuantumCircuit circuit : circuits) {
                Objects.requireNonNull(circuit, "circuits");
                AlqApi.circuitsAdd(copies, circuit.getHandle());
            }
            writeOptions(options, handleOfOptions);
            return new Job(AlqApi.backendRun(getHandle(), copies, handleOfOptions));
        }
    }

    /** Gives the memory of the backend back now. */
    @Override
    public void close() {
        handle.close();
    }

    private AlqBackend getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the backend is closed");
        }
        return handle;
    }

    private static void writeOptions(RunOptions options, AlqRunOptions handle) {
        if (options.shots() != null) {
            if (options.shots() < 0) {
                throw new IllegalArgumentException("shots is a number from 0, and not " + options.shots());
            }
            AlqApi.runOptionsSetShots(handle, options.shots());
        }
    }
}
