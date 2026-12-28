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

/// Compiles OpenQASM 3 programs for Qblox clusters and runs them there.
library;

export 'src/chip.dart' show Chip, Wiring;
export 'src/cluster.dart'
    show
        Acquisition,
        Bins,
        ChannelMap,
        Cluster,
        ClusterModule,
        Identity,
        Scope,
        ScopePath,
        SequencerStatus,
        Sequencers;
export 'src/compiler.dart' show CompiledInstructions, compile, compileTimedSchedule;
export 'src/configuration.dart' show ClusterInstructions, DeviceConfig, HardwareConfig;
export 'src/errors.dart' show ErrorKind, RfqontrolException;
export 'src/generated/rfqontrol/enums.dart'
    show
        AcquisitionProtocol,
        BinMode,
        Interpolation,
        LoopStrategy,
        ModuleParameter,
        OutputType,
        ReferencePoint,
        SequencerStates,
        SequencerStatuses,
        SpiModuleType,
        TimeRef,
        TimeSource,
        TriggerCondition,
        TriggerOperator;
export 'src/generated/rfqontrol_twin/enums.dart' show ModuleType, PhaseDirection;
export 'src/inspect.dart';
export 'src/operations.dart' show Operation;
export 'src/outputs.dart' show OutputResult, computeOutputs, joinBits;
export 'src/results.dart' hide readResult, readResults, writeResults;
export 'src/schedule.dart'
    show Schedule, ScheduleBuilder, TimedSchedule, TimingConstraint, compileToDevice, convertToSchedule;
export 'src/sequence.dart' show AcquisitionSpec, Sequence, Waveform;
export 'src/spi_rack.dart' show Ramp, Span, SpiRack;
export 'src/twin.dart' show Twin;
export 'src/twin_values.dart'
    show BiasLine, Connector, Coupler, Crosstalk, Feedline, FluxLine, OtherCluster, Resonator, Transmon;
