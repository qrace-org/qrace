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

/**
 * What a cluster says it is.
 *
 * @param manufacturer Who made it.
 * @param model What it is.
 * @param serial Its serial number, or null if it does not say.
 * @param firmwareVersion The version of its firmware, or null if it does not say.
 */
public record Identity(String manufacturer, String model, String serial, String firmwareVersion) {
}
