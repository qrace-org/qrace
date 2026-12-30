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

import qrace.generated.QraceComplex;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/**
 * A complex number, as an amplitude of a state or a point in the IQ plane is.
 *
 * @param real Its real part.
 * @param imaginary Its imaginary part.
 */
public record Complex(double real, double imaginary) {
    /** Copies a number out of the library. */
    static Complex read(QraceComplex number) {
        return new Complex(number.re(), number.im());
    }

    /** Copies numbers out of the library, as a list that cannot be changed. */
    static List<Complex> read(QraceComplex[] numbers) {
        List<Complex> listed = new ArrayList<>(numbers.length);
        for (QraceComplex number : numbers) {
            listed.add(read(number));
        }
        return Collections.unmodifiableList(listed);
    }
}
