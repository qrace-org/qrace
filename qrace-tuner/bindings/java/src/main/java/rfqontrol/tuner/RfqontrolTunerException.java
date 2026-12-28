// This code is part of rfqontrol-tuner.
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

package rfqontrol.tuner;

import rfqontrol.tuner.generated.RfqTunerStatus;

/** The library refused what it was asked, an instrument failed, or a node did not calibrate a qubit or coupler. */
public final class RfqontrolTunerException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;

    /** An exception as the library throws one, for a test of the code that catches it. */
    public RfqontrolTunerException(String message, ErrorKind kind) {
        super(message);
        this.kind = kind;
    }

    /**
     * The exception of a status of the C ABI, which the generated layer makes.
     *
     * @hidden
     */
    @SuppressWarnings("exports")
    public RfqontrolTunerException(RfqTunerStatus status, String message, long line, long column, String detail) {
        this(message, getKind(status));
    }

    /** What went wrong. */
    public ErrorKind getKind() {
        return kind;
    }

    /** What a status other than {@code OK} says went wrong. */
    static ErrorKind getKind(RfqTunerStatus status) {
        return switch (status) {
            case CONNECTION_ERROR -> ErrorKind.CONNECTION;
            case TIMEOUT -> ErrorKind.TIMEOUT;
            case PROTOCOL_ERROR -> ErrorKind.PROTOCOL;
            case INSTRUMENT_ERROR -> ErrorKind.INSTRUMENT;
            case UNSUPPORTED -> ErrorKind.UNSUPPORTED;
            case INVALID_INPUT -> ErrorKind.INVALID_INPUT;
            case STOPPED -> ErrorKind.STOPPED;
            case IO_ERROR -> ErrorKind.IO;
            case ANALYSIS_FAILED -> ErrorKind.ANALYSIS_FAILED;
            default -> ErrorKind.INTERNAL_ERROR;
        };
    }
}
