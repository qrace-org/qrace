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

namespace Qrace.Control;

/// <summary>The type of a module of a twin's cluster.</summary>
public enum ModuleType
{
    /// <summary>A control module.</summary>
    Qcm = 0,

    /// <summary>A control module that mixes to radio frequencies.</summary>
    QcmRf = 1,

    /// <summary>A readout module.</summary>
    Qrm = 2,

    /// <summary>A readout module that mixes to radio frequencies.</summary>
    QrmRf = 3,

    /// <summary>A module of digital channels, which times triggers.</summary>
    Qtm = 4,
}
