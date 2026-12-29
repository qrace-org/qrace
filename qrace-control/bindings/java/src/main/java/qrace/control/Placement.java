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

import java.util.List;
import qrace.control.QraceControlLayer.QraceControlPlacement;
import qrace.control.QraceControlLayer.QraceControlTimingConstraint;

/**
 * Where an operation goes in a schedule: {@code new Placement().withLabel("first")}.
 *
 * @param label The name other operations refer to it by, or null.
 * @param relTime The seconds from the point of the other operation to the point of this one.
 * @param refOp The label of the operation it is placed against: the one before it if null.
 * @param refPt The point of the other operation: its end if null.
 * @param refPtNew The point of this operation: its start if null.
 * @param timingConstraints More places it may go.
 */
public record Placement(
        String label,
        double relTime,
        String refOp,
        ReferencePoint refPt,
        ReferencePoint refPtNew,
        List<TimingConstraint> timingConstraints) {
    /** Starts when the operation before it ends. */
    public Placement() {
        this(null, 0, null, null, null, List.of());
    }

    /** Checks the names, and copies the constraints. */
    public Placement {
        Arguments.checkOptionalText(label, "label");
        Arguments.checkOptionalText(refOp, "refOp");
        timingConstraints = List.copyOf(timingConstraints);
    }

    /** The same placement with another {@link #label}. */
    public Placement withLabel(String label) {
        return new Placement(label, relTime, refOp, refPt, refPtNew, timingConstraints);
    }

    /** The same placement with another {@link #relTime}. */
    public Placement withRelTime(double relTime) {
        return new Placement(label, relTime, refOp, refPt, refPtNew, timingConstraints);
    }

    /** The same placement against another {@link #refOp}. */
    public Placement withRefOp(String refOp) {
        return new Placement(label, relTime, refOp, refPt, refPtNew, timingConstraints);
    }

    /** The same placement with another {@link #refPt}. */
    public Placement withRefPt(ReferencePoint refPt) {
        return new Placement(label, relTime, refOp, refPt, refPtNew, timingConstraints);
    }

    /** The same placement with another {@link #refPtNew}. */
    public Placement withRefPtNew(ReferencePoint refPtNew) {
        return new Placement(label, relTime, refOp, refPt, refPtNew, timingConstraints);
    }

    /** The same placement with other {@link #timingConstraints}. */
    public Placement withTimingConstraints(List<TimingConstraint> timingConstraints) {
        return new Placement(label, relTime, refOp, refPt, refPtNew, timingConstraints);
    }

    QraceControlPlacement toLayer() {
        return new QraceControlPlacement(
            label, relTime, refOp, ReferencePoint.toLayer(refPt), ReferencePoint.toLayer(refPtNew));
    }

    QraceControlTimingConstraint[] getLayerConstraints() {
        return timingConstraints.stream().map(TimingConstraint::toLayer).toArray(QraceControlTimingConstraint[]::new);
    }
}
