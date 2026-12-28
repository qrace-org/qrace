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

import alqontrol.generated.AlqStatus;

/** What the library refuses, such as a program with a mistake in it, and what fails on a server. */
public final class AlqontrolException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final ErrorKind kind;
    private final int line;
    private final int column;

    /** An exception as the library throws one, for a test of the code that catches it. */
    public AlqontrolException(String message, ErrorKind kind, int line, int column) {
        super(message);
        this.kind = kind;
        this.line = line;
        this.column = column;
    }

    /**
     * The exception of a status of the C ABI, which the generated layer makes.
     *
     * @hidden
     */
    @SuppressWarnings("exports")
    public AlqontrolException(AlqStatus status, String message, long line, long column, String detail) {
        // The C ABI of alqontrol gives no detail.
        this(message, getKind(status), Math.toIntExact(line), Math.toIntExact(column));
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

    private static ErrorKind getKind(AlqStatus status) {
        return switch (status) {
            case CONNECTION_ERROR -> ErrorKind.CONNECTION_ERROR;
            case TIMEOUT -> ErrorKind.TIMEOUT;
            case BACKEND_ERROR -> ErrorKind.BACKEND_ERROR;
            case INVALID_INPUT -> ErrorKind.INVALID_INPUT;
            case UNSUPPORTED -> ErrorKind.UNSUPPORTED;
            default -> ErrorKind.INTERNAL_ERROR;
        };
    }
}
