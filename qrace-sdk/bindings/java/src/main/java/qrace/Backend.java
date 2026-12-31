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
import qrace.generated.QraceBackend;
import qrace.generated.QraceBackendInfo;
import qrace.generated.QraceCircuits;
import qrace.generated.QraceMeasLevel;
import qrace.generated.QraceMeasReturnType;
import qrace.generated.QraceRunOptions;
import java.time.Instant;
import java.util.List;
import java.util.Objects;

/** A quantum computer, or a simulator of one, as the server said it was when it was asked for it. */
public final class Backend implements AutoCloseable {
    private final QraceBackend handle;
    private final QraceBackendInfo info;

    Backend(QraceBackend handle) {
        this.handle = handle;
        info = QraceApi.backendGetInfo(handle);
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
        return new Target(QraceApi.backendGetTarget(getHandle()));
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
        try (QraceCircuits copies = QraceApi.circuitsNew();
            QraceRunOptions handleOfOptions = QraceApi.runOptionsNew()) {
            for (QuantumCircuit circuit : circuits) {
                Objects.requireNonNull(circuit, "circuits");
                QraceApi.circuitsAdd(copies, circuit.getHandle());
            }
            writeOptions(options, handleOfOptions);
            return new Job(QraceApi.backendRun(getHandle(), copies, handleOfOptions));
        }
    }

    /** Asks the cloud what the backend allows in a booking. */
    public BookingRules bookingRules() {
        return BookingRules.read(QraceApi.backendGetBookingRules(getHandle()));
    }

    /** Asks the cloud for the bookings of the backend that have not ended, by when they start. */
    public List<Booking> bookings() {
        return Booking.readAll(QraceApi.backendGetBookings(getHandle()));
    }

    /** Asks the cloud for those of the {@link #bookings} that are the token's user's own. */
    public List<Booking> myBookings() {
        return Booking.readAll(QraceApi.backendGetMyBookings(getHandle()));
    }

    /**
     * Books the backend, and gives the id of the booking. Meanwhile it runs only the jobs of the token's user. The token
     * must be for no project.
     */
    public String createBooking(Instant startsAt, Instant endsAt) {
        return QraceApi.backendCreateBooking(
            getHandle(), Times.getSeconds(startsAt, "startsAt"), Times.getSeconds(endsAt, "endsAt"));
    }

    /**
     * Moves a booking that has not started to other times. One that cannot be moved there stays as it is. The token must
     * be for no project.
     */
    public void changeBooking(String bookingId, Instant startsAt, Instant endsAt) {
        QraceApi.backendChangeBooking(
            getHandle(),
            Arguments.checkText(bookingId, "bookingId"),
            Times.getSeconds(startsAt, "startsAt"),
            Times.getSeconds(endsAt, "endsAt"));
    }

    /** Cancels a booking that has not started. The token must be for no project. */
    public void cancelBooking(String bookingId) {
        QraceApi.backendCancelBooking(getHandle(), Arguments.checkText(bookingId, "bookingId"));
    }

    /** Gives the memory of the backend back now. */
    @Override
    public void close() {
        handle.close();
    }

    private QraceBackend getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the backend is closed");
        }
        return handle;
    }

    private static void writeOptions(RunOptions options, QraceRunOptions handle) {
        if (options.shots() != null) {
            if (options.shots() < 0) {
                throw new IllegalArgumentException("shots is a number from 0, and not " + options.shots());
            }
            QraceApi.runOptionsSetShots(handle, options.shots());
        }
        if (options.measLevel() != null) {
            QraceApi.runOptionsSetMeasLevel(handle, QraceMeasLevel.valueOf(options.measLevel().name()));
        }
        if (options.measReturn() != null) {
            QraceApi.runOptionsSetMeasReturn(handle, QraceMeasReturnType.valueOf(options.measReturn().name()));
        }
        if (options.projectId() != null) {
            QraceApi.runOptionsSetProjectId(handle, Arguments.checkText(options.projectId(), "projectId"));
        }
    }
}
