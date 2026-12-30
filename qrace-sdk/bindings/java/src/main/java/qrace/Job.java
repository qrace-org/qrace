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
import qrace.generated.QraceJob;
import java.nio.file.Path;
import java.time.Duration;
import java.util.Objects;

/** Circuits that were sent to a backend. */
public final class Job implements AutoCloseable {
    /** How long the library waits at a time. An interrupt is heeded only in between. */
    private static final Duration SLICE = Duration.ofSeconds(1);

    private final QraceJob handle;
    private final String jobId;

    Job(QraceJob handle) {
        this.handle = handle;
        jobId = Objects.requireNonNullElse(QraceApi.jobGetId(handle), "");
    }

    /** The id that the server knows the job by, to find it again with {@link Provider#job}. */
    public String jobId() {
        return jobId;
    }

    /** Asks the server how far the job is. */
    public JobStatus status() {
        return JobStatus.valueOf(QraceApi.jobGetStatus(getHandle()).name());
    }

    /**
     * Waits until the job has ended, and gives how far it is then.
     *
     * @throws InterruptedException about a second after an interrupt, or once a slow server has answered. The job goes on.
     */
    public JobStatus waitFor() throws InterruptedException {
        // Therefore don't be anxious for tomorrow, for tomorrow will be anxious for itself.
        // (Matthew 6:34)
        JobStatus status = waitForSlice(SLICE);
        while (!status.isFinal()) {
            status = waitForSlice(SLICE);
        }
        return status;
    }

    /**
     * Waits until the job has ended, or for a time, and gives how far it is then.
     *
     * @param timeout The most time to wait, 0 or more.
     * @throws InterruptedException about a second after an interrupt, or once a slow server has answered. The job goes on.
     */
    public JobStatus waitFor(Duration timeout) throws InterruptedException {
        Objects.requireNonNull(timeout, "timeout");
        if (timeout.isNegative()) {
            throw new IllegalArgumentException("timeout is 0 or more, and not " + timeout);
        }
        long start = System.nanoTime();
        while (true) {
            Duration left = timeout.minusNanos(System.nanoTime() - start);
            JobStatus status = waitForSlice(left.compareTo(SLICE) < 0 ? left : SLICE);
            if (status.isFinal() || left.compareTo(SLICE) <= 0) {
                return status;
            }
        }
    }

    /**
     * Waits until the job has ended, and gives what its circuits measured. A job that failed or was cancelled
     * throws an {@link QraceException} that says why.
     *
     * @throws InterruptedException about a second after an interrupt, or once a slow server has answered. The job goes on.
     */
    public JobResult result() throws InterruptedException {
        waitFor();
        return new JobResult(QraceApi.jobGetResult(getHandle()));
    }

    /**
     * Waits until the job has ended, and gets all that it measured: also of bits, the points behind them. A job that
     * a frontend knows gives it only to the program that sent it.
     *
     * @throws InterruptedException about a second after an interrupt, or once a slow server has answered. The job goes on.
     */
    public JobData data() throws InterruptedException {
        waitFor();
        return new JobData(QraceApi.jobGetData(getHandle()));
    }

    /**
     * Waits until the job has ended, and saves all that it measured to a {@code .npz} file, over any file there.
     * {@link JobData#read} reads the file, and so does numpy.
     *
     * @throws InterruptedException about a second after an interrupt, or once a slow server has answered. The job goes on.
     */
    public void saveData(Path path) throws InterruptedException {
        Objects.requireNonNull(path, "path");
        waitFor();
        QraceApi.jobSaveData(getHandle(), path.toString());
    }

    /** Asks the backend to cancel the job. At a frontend, only the program that sent a job can. */
    public void cancel() {
        QraceApi.jobCancel(getHandle());
    }

    /** Gives the memory of the job back now. The job itself goes on. */
    @Override
    public void close() {
        handle.close();
    }

    private QraceJob getHandle() {
        if (handle.isClosed()) {
            throw new IllegalStateException("the job is closed");
        }
        return handle;
    }

    /** Waits in the library, for a time that is not below 0 once it gets there. */
    private JobStatus waitForSlice(Duration slice) throws InterruptedException {
        if (Thread.interrupted()) {
            throw new InterruptedException();
        }
        double seconds = Math.max(0, slice.toNanos()) / 1e9;
        return JobStatus.valueOf(QraceApi.jobWait(getHandle(), seconds).name());
    }
}
