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

/// <summary>What a cluster says it is.</summary>
/// <param name="Manufacturer">Who made it.</param>
/// <param name="Model">What it is.</param>
/// <param name="Serial">Its serial number, or null if it does not say.</param>
/// <param name="FirmwareVersion">The version of its firmware, or null if it does not say.</param>
public sealed record Identity(string Manufacturer, string Model, string? Serial, string? FirmwareVersion);
