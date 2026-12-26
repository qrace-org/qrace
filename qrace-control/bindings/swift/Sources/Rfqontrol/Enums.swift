// This code is part of rfqontrol.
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


/// How an acquisition was made, by qblox-scheduler's names.
public enum AcquisitionProtocol: Int, Sendable {
    /// Points of the IQ plane, demodulated and integrated with a square weight.
    case ssbIntegrationComplex = 0
    /// Points of the IQ plane, integrated with weights of their own.
    case numericalSeparatedWeightedIntegration = 1
    /// A 0 or a 1, by the side of a threshold the point is on.
    case thresholdedIqIntegration = 2
    /// The signal itself, sample by sample.
    case trace = 3
    /// How many triggers there were.
    case triggerCount = 4
    /// A 0 or a 1, by whether there were as many triggers as a threshold.
    case thresholdedTriggerCount = 5
    /// When a trigger came.
    case timetag = 6
    /// When each trigger of a window came.
    case timetagTrace = 7
}

/// What repeating a program did to an acquisition.
public enum BinMode: Int, Sendable {
    /// The repetitions were averaged into one.
    case average = 0
    /// Each repetition has values of its own.
    case append = 1
    /// The repetitions were counted by what they measured.
    case distribution = 2
}

/// The type of a module of a twin's cluster.
public enum ModuleType: Int, Sendable {
    /// A control module.
    case qcm = 0
    /// A control module that mixes to radio frequencies.
    case qcmRf = 1
    /// A readout module.
    case qrm = 2
    /// A readout module that mixes to radio frequencies.
    case qrmRf = 3
    /// A module of digital channels, which times triggers.
    case qtm = 4
}
