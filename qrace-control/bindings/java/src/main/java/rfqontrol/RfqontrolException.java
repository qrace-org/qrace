// This code is part of rfqontrol.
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

package rfqontrol;

import rfqontrol.generated.RfqStatus;
import rfqontrol.twin.generated.RfqTwinStatus;

/** The library refused what it was asked, or an instrument failed. */
public final class RfqontrolException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;
    private final int line;
    private final int column;
    private final String detail;

    /** An exception as the library throws one, for a test of the code that catches it. */
    public RfqontrolException(String message, ErrorKind kind, int line, int column, String detail) {
        super(message);
        this.kind = kind;
        this.line = line;
        this.column = column;
        this.detail = detail;
    }

    /**
     * The exception of a status of the C ABI, which the generated layer makes.
     *
     * @hidden
     */
    @SuppressWarnings("exports")
    public RfqontrolException(RfqStatus status, String message, long line, long column, String detail) {
        this(message, getKind(status), Math.toIntExact(line), Math.toIntExact(column), detail);
    }

    /**
     * The exception of a status of the twin's C ABI.
     *
     * @hidden
     */
    @SuppressWarnings("exports")
    public RfqontrolException(RfqTwinStatus status, String message, long line, long column, String detail) {
        this(message, getKind(status), Math.toIntExact(line), Math.toIntExact(column), detail);
    }

    /** What went wrong. */
    public ErrorKind getKind() {
        return kind;
    }

    /** The line of a program the mistake is at, from 1, or 0 if it is in none. */
    public int getLine() {
        return line;
    }

    /** The column of a program the mistake is at, from 1, or 0 if it is in none. */
    public int getColumn() {
        return column;
    }

    /** What a program was refused for, as JSON, or null if the library says no more of it. */
    public String getDetail() {
        return detail;
    }

    private static ErrorKind getKind(RfqStatus status) {
        return switch (status) {
            case CONNECTION_ERROR -> ErrorKind.CONNECTION;
            case TIMEOUT -> ErrorKind.TIMEOUT;
            case PROTOCOL_ERROR -> ErrorKind.PROTOCOL;
            case INSTRUMENT_ERROR -> ErrorKind.INSTRUMENT;
            case UNSUPPORTED -> ErrorKind.UNSUPPORTED;
            case INVALID_INPUT -> ErrorKind.INVALID_INPUT;
            case STOPPED -> ErrorKind.STOPPED;
            default -> ErrorKind.INTERNAL_ERROR;
        };
    }

    private static ErrorKind getKind(RfqTwinStatus status) {
        return switch (status) {
            case INVALID_INPUT -> ErrorKind.INVALID_INPUT;
            case LISTEN_ERROR -> ErrorKind.CONNECTION;
            default -> ErrorKind.INTERNAL_ERROR;
        };
    }
}
