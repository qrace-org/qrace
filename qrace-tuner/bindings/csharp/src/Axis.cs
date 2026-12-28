// This code is part of rfqontrol-tuner.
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

using System.Text.Json;

namespace RfqontrolTuner;

/// <summary>What a sweep steps through.</summary>
/// <param name="Values">Each value, in order.</param>
/// <param name="Attributes">What more is known of it, such as its unit, by name.</param>
public sealed record Axis(IReadOnlyList<double> Values, IReadOnlyDictionary<string, JsonElement> Attributes);
