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

package __PACKAGE__;

/** A call the library refused or failed. */
public final class __PREFIX__Exception extends RuntimeException {
    private static final long serialVersionUID = 1L;

    private final __STATUS__ kind;
    private final long line;
    private final long column;
    private final String detail;

    __PREFIX__Exception(__STATUS__ kind, String message, long line, long column, String detail) {
        super(message);
        this.kind = kind;
        this.line = line;
        this.column = column;
        this.detail = detail;
    }

    /** What kind of failure it is. */
    public __STATUS__ kind() {
        return kind;
    }

    /** The line of the program's text the failure is at, from 1, or 0 if it is at none. */
    public long line() {
        return line;
    }

    /** The column of that line, from 1, or 0. */
    public long column() {
        return column;
    }

    /** What a program was refused for, as JSON text, or null. */
    public String detail() {
        return detail;
    }
}
