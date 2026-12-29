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

/// <summary>A module in a slot of a cluster.</summary>
/// <param name="Slot">The slot, from 1.</param>
/// <param name="Model">What it is, as the cluster names it: <c>cluster_qcm</c>.</param>
/// <param name="IsRf">Whether it mixes its signals to radio frequencies itself.</param>
public sealed record ClusterModule(int Slot, string Model, bool IsRf);
