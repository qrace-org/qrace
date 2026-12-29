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

/** The type of a module of a twin's cluster. */
public enum ModuleType {
    /** A control module. */
    QCM,

    /** A control module that mixes to radio frequencies. */
    QCM_RF,

    /** A readout module. */
    QRM,

    /** A readout module that mixes to radio frequencies. */
    QRM_RF,

    /** A module of digital channels, which times triggers. */
    QTM
}
