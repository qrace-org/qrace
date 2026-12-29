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

package qrace.control;

import qrace.control.QraceControlLayer.QraceControlTimingConstraint;

/**
 * When an operation starts relative to another: {@code new TimingConstraint().withRefSchedulable("first")}.
 *
 * @param relTime The seconds from the point of the other operation to the point of this one.
 * @param refSchedulable The label of the other operation: the one before it if null.
 * @param refPt The point of the other operation: its end if null.
 * @param refPtNew The point of this operation: its start if null.
 */
public record TimingConstraint(double relTime, String refSchedulable, ReferencePoint refPt, ReferencePoint refPtNew) {
    /** Checks the name. */
    public TimingConstraint {
        Arguments.checkOptionalText(refSchedulable, "refSchedulable");
    }

    /** Starts when the operation before it ends. */
    public TimingConstraint() {
        this(0, null, null, null);
    }

    /** The same constraint with another {@link #relTime}. */
    public TimingConstraint withRelTime(double relTime) {
        return new TimingConstraint(relTime, refSchedulable, refPt, refPtNew);
    }

    /** The same constraint against another {@link #refSchedulable}. */
    public TimingConstraint withRefSchedulable(String refSchedulable) {
        return new TimingConstraint(relTime, refSchedulable, refPt, refPtNew);
    }

    /** The same constraint with another {@link #refPt}. */
    public TimingConstraint withRefPt(ReferencePoint refPt) {
        return new TimingConstraint(relTime, refSchedulable, refPt, refPtNew);
    }

    /** The same constraint with another {@link #refPtNew}. */
    public TimingConstraint withRefPtNew(ReferencePoint refPtNew) {
        return new TimingConstraint(relTime, refSchedulable, refPt, refPtNew);
    }

    QraceControlTimingConstraint toLayer() {
        return new QraceControlTimingConstraint(
            relTime, refSchedulable, ReferencePoint.toLayer(refPt), ReferencePoint.toLayer(refPtNew));
    }
}
