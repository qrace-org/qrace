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

/** A setting of a module of a cluster, of one of its outputs, inputs or oscillators. */
public enum ModuleParameter {
    /** The attenuation of an output of an RF module, in dB. */
    OUTPUT_ATTENUATION,

    /** The attenuation of an input of an RF module, in dB. */
    INPUT_ATTENUATION,

    /** The gain of an input of a baseband readout module, in dB. */
    INPUT_GAIN,

    /** The offset of an output, in volts. */
    DAC_OFFSET,

    /** The offset of the amplifier of an output path of an RF module, in millivolts. */
    OUTPUT_AMPLIFIER_OFFSET,

    /** The offset of an input, in volts. */
    INPUT_OFFSET,

    /** The frequency of a local oscillator of an RF module, in hertz. */
    LO_FREQUENCY,

    /** Whether a local oscillator of an RF module is on: 1 or 0. */
    LO_ENABLED
}
