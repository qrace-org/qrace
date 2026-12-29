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
//
// Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

#pragma once

#include <algorithm>
#include <array>
#include <cstddef>
#include <cstdint>
#include <optional>
#include <string>
#include <vector>

#include <qrace_twin.h>

#include "enums.hpp"
#include "runtime.hpp"

namespace qrace_twin::generated {

/// A coupler's DC bias: an output of a module of an SPI rack.
struct BiasLine {
    std::optional<std::string> coupler{};
    /// The name of the rack.
    std::optional<std::string> component{};
    /// The module's address in the rack, from 1 to 15.
    std::uint8_t module{};
    /// The output's index on the module.
    std::uint8_t dac{};
    /// The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
    std::optional<double> resistance{};
};

template <>
struct Convert<BiasLine> {
    using Native = ::QraceTwinBiasLine;

    static Native to_native(const BiasLine& value, Arena& arena) {
        Native native{};
        native.coupler = generated::to_native(value.coupler, arena);
        native.component = generated::to_native(value.component, arena);
        native.module = generated::to_native(value.module, arena);
        native.dac = generated::to_native(value.dac, arena);
        native.resistance = copy_optional(value.resistance, arena);
        return native;
    }

    static BiasLine from_native(const Native& native) {
        BiasLine value;
        value.coupler = generated::from_native<std::optional<std::string>>(native.coupler);
        value.component = generated::from_native<std::optional<std::string>>(native.component);
        value.module = generated::from_native<std::uint8_t>(native.module);
        value.dac = generated::from_native<std::uint8_t>(native.dac);
        value.resistance = read_optional<double>(native.resistance);
        return value;
    }
};

/// Where a further cluster of a twin of several listens.
struct ClusterAddress {
    std::optional<std::string> name{};
    /// `HOST:PORT`.
    std::optional<std::string> address{};
};

template <>
struct Convert<ClusterAddress> {
    using Native = ::QraceTwinClusterAddress;

    static ClusterAddress from_native(const Native& native) {
        ClusterAddress value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.address = generated::from_native<std::optional<std::string>>(native.address);
        return value;
    }
};

/// An RF output or input of a module of a cluster, and the gain of the cable on it.
struct Connector {
    /// The name of the cluster.
    std::optional<std::string> component{};
    /// The module's slot, from 1.
    std::uint32_t slot{};
    std::uint32_t index{};
    /// In dB, attenuators and amplifiers together.
    double gain{};
};

template <>
struct Convert<Connector> {
    using Native = ::QraceTwinConnector;

    static Native to_native(const Connector& value, Arena& arena) {
        Native native{};
        native.component = generated::to_native(value.component, arena);
        native.slot = generated::to_native(value.slot, arena);
        native.index = generated::to_native(value.index, arena);
        native.gain = generated::to_native(value.gain, arena);
        return native;
    }

    static Connector from_native(const Native& native) {
        Connector value;
        value.component = generated::from_native<std::optional<std::string>>(native.component);
        value.slot = generated::from_native<std::uint32_t>(native.slot);
        value.index = generated::from_native<std::uint32_t>(native.index);
        value.gain = generated::from_native<double>(native.gain);
        return value;
    }
};

/// A flux-tunable coupler, by its name. A number that may be left out is null if it is.
struct Coupler {
    std::optional<std::string> name{};
    /// The names of the transmons it couples.
    std::array<std::optional<std::string>, 2> transmons{};
    /// Of its transition from |0> to |1> at zero flux, in Hz.
    double max_frequency{};
    /// The part of its Josephson energy left at half a flux quantum, from 0 to 1.
    double asymmetry{};
    /// In Hz; below 0.
    double anharmonicity{};
    /// Its exchange coupling to each of its transmons, in their order, in Hz.
    std::array<double, 2> couplings{};
    /// The exchange coupling between its transmons themselves, in Hz.
    double direct_coupling{};
    /// Its relaxation time, in seconds; null if it does not decay.
    std::optional<double> t1{};
    /// Its dephasing time, in seconds; given with `t1`.
    std::optional<double> t2{};
    /// Its flux, in flux quanta, without a current or a pulse.
    double flux_offset{};
    /// The flux, in flux quanta, of an ampere of DC current.
    double flux_per_current{};
    /// The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
    double flux_per_amplitude{};
};

template <>
struct Convert<Coupler> {
    using Native = ::QraceTwinCoupler;

    static Native to_native(const Coupler& value, Arena& arena) {
        Native native{};
        native.name = generated::to_native(value.name, arena);
        copy_in_place(value.transmons, native.transmons, arena);
        native.max_frequency = generated::to_native(value.max_frequency, arena);
        native.asymmetry = generated::to_native(value.asymmetry, arena);
        native.anharmonicity = generated::to_native(value.anharmonicity, arena);
        copy_in_place(value.couplings, native.couplings, arena);
        native.direct_coupling = generated::to_native(value.direct_coupling, arena);
        native.t1 = copy_optional(value.t1, arena);
        native.t2 = copy_optional(value.t2, arena);
        native.flux_offset = generated::to_native(value.flux_offset, arena);
        native.flux_per_current = generated::to_native(value.flux_per_current, arena);
        native.flux_per_amplitude = generated::to_native(value.flux_per_amplitude, arena);
        return native;
    }

    static Coupler from_native(const Native& native) {
        Coupler value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.transmons = read_in_place<std::optional<std::string>>(native.transmons);
        value.max_frequency = generated::from_native<double>(native.max_frequency);
        value.asymmetry = generated::from_native<double>(native.asymmetry);
        value.anharmonicity = generated::from_native<double>(native.anharmonicity);
        value.couplings = read_in_place<double>(native.couplings);
        value.direct_coupling = generated::from_native<double>(native.direct_coupling);
        value.t1 = read_optional<double>(native.t1);
        value.t2 = read_optional<double>(native.t2);
        value.flux_offset = generated::from_native<double>(native.flux_offset);
        value.flux_per_current = generated::from_native<double>(native.flux_per_current);
        value.flux_per_amplitude = generated::from_native<double>(native.flux_per_amplitude);
        return value;
    }
};

/// What a transmon's drive line plays that also reaches another transmon.
struct Crosstalk {
    /// The transmon whose drive line it is.
    std::optional<std::string> line{};
    /// The transmon it also reaches.
    std::optional<std::string> transmon{};
    /// Its amplitude at that transmon, against the line's at its own.
    double gain{};
    /// How far its carrier is ahead there of the line's at its own, in degrees.
    double phase{};
};

template <>
struct Convert<Crosstalk> {
    using Native = ::QraceTwinCrosstalk;

    static Native to_native(const Crosstalk& value, Arena& arena) {
        Native native{};
        native.line = generated::to_native(value.line, arena);
        native.transmon = generated::to_native(value.transmon, arena);
        native.gain = generated::to_native(value.gain, arena);
        native.phase = generated::to_native(value.phase, arena);
        return native;
    }

    static Crosstalk from_native(const Native& native) {
        Crosstalk value;
        value.line = generated::from_native<std::optional<std::string>>(native.line);
        value.transmon = generated::from_native<std::optional<std::string>>(native.transmon);
        value.gain = generated::from_native<double>(native.gain);
        value.phase = generated::from_native<double>(native.phase);
        return value;
    }
};

/// The drive line of a transmon.
struct Drive {
    std::optional<std::string> transmon{};
    Connector connector{};
};

template <>
struct Convert<Drive> {
    using Native = ::QraceTwinDrive;

    static Native to_native(const Drive& value, Arena& arena) {
        Native native{};
        native.transmon = generated::to_native(value.transmon, arena);
        native.connector = generated::to_native(value.connector, arena);
        return native;
    }

    static Drive from_native(const Native& native) {
        Drive value;
        value.transmon = generated::from_native<std::optional<std::string>>(native.transmon);
        value.connector = generated::from_native<Connector>(native.connector);
        return value;
    }
};

/// A readout feedline: the resonators hanging on it, and where it meets the cluster.
struct Feedline {
    /// The names of the `transmon_count` transmons whose resonators hang on it.
    std::vector<std::optional<std::string>> transmons{};
    /// The output that drives it.
    Connector source{};
    /// The input it reaches.
    Connector sink{};
    /// The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale
    /// units.
    double noise{};
    /// The time of flight from its output to its input, in ns.
    std::int64_t delay{};
};

template <>
struct Convert<Feedline> {
    using Native = ::QraceTwinFeedline;

    static Native to_native(const Feedline& value, Arena& arena) {
        Native native{};
        native.transmons = copy_array(value.transmons, arena);
        native.transmon_count = get_length("transmon_count", {value.transmons.size()});
        native.source = generated::to_native(value.source, arena);
        native.sink = generated::to_native(value.sink, arena);
        native.noise = generated::to_native(value.noise, arena);
        native.delay = generated::to_native(value.delay, arena);
        return native;
    }

    static Feedline from_native(const Native& native) {
        Feedline value;
        value.transmons = read_array<std::optional<std::string>>(native.transmons, native.transmon_count);
        value.source = generated::from_native<Connector>(native.source);
        value.sink = generated::from_native<Connector>(native.sink);
        value.noise = generated::from_native<double>(native.noise);
        value.delay = generated::from_native<std::int64_t>(native.delay);
        return value;
    }
};

/// A coupler's flux line.
struct FluxLine {
    std::optional<std::string> coupler{};
    Connector port{};
    /// The frequency of the local oscillator that mixes an RF output down, in Hz; null for a
    /// baseband output.
    std::optional<double> mixer_frequency{};
};

template <>
struct Convert<FluxLine> {
    using Native = ::QraceTwinFluxLine;

    static Native to_native(const FluxLine& value, Arena& arena) {
        Native native{};
        native.coupler = generated::to_native(value.coupler, arena);
        native.port = generated::to_native(value.port, arena);
        native.mixer_frequency = copy_optional(value.mixer_frequency, arena);
        return native;
    }

    static FluxLine from_native(const Native& native) {
        FluxLine value;
        value.coupler = generated::from_native<std::optional<std::string>>(native.coupler);
        value.port = generated::from_native<Connector>(native.port);
        value.mixer_frequency = read_optional<double>(native.mixer_frequency);
        return value;
    }
};

/// A module of a twin's cluster, in a slot.
struct Module {
    std::uint32_t slot{};
    ModuleType module_type{};
};

template <>
struct Convert<Module> {
    using Native = ::QraceTwinModule;

    static Native to_native(const Module& value, Arena& arena) {
        Native native{};
        native.slot = generated::to_native(value.slot, arena);
        native.module_type = generated::to_native(value.module_type, arena);
        return native;
    }
};

/// A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
struct Cluster {
    /// The name the wiring gives it.
    std::optional<std::string> name{};
    /// Its local port; 0 picks a free one.
    std::uint16_t port{};
    /// `module_count` modules, as those of `QraceTwinOptions`.
    std::vector<Module> modules{};
};

template <>
struct Convert<Cluster> {
    using Native = ::QraceTwinCluster;

    static Native to_native(const Cluster& value, Arena& arena) {
        Native native{};
        native.name = generated::to_native(value.name, arena);
        native.port = generated::to_native(value.port, arena);
        native.modules = copy_array(value.modules, arena);
        native.module_count = get_length("module_count", {value.modules.size()});
        return native;
    }
};

/// How a twin is started. Zeros and nulls are the defaults.
struct Options {
    /// The name the wiring gives the cluster; `cluster` if null.
    std::optional<std::string> cluster{};
    /// The cluster's local port; 0 picks a free one.
    std::uint16_t port{};
    /// What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
    std::optional<std::uint64_t> seed{};
    /// `module_count` modules, each in a slot the wiring would give another module. Each other
    /// slot the wiring names gets the module it needs.
    std::vector<Module> modules{};
    /// The answer to `*IDN?`; that of a cluster if null.
    std::optional<std::string> idn{};
    /// `other_cluster_count` further clusters, besides `cluster`; none if 0.
    std::vector<Cluster> other_clusters{};
};

template <>
struct Convert<Options> {
    using Native = ::QraceTwinOptions;

    static Native to_native(const Options& value, Arena& arena) {
        Native native{};
        native.cluster = generated::to_native(value.cluster, arena);
        native.port = generated::to_native(value.port, arena);
        native.seed = copy_optional(value.seed, arena);
        native.modules = copy_array(value.modules, arena);
        native.module_count = get_length("module_count", {value.modules.size()});
        native.idn = generated::to_native(value.idn, arena);
        native.other_clusters = copy_array(value.other_clusters, arena);
        native.other_cluster_count = get_length("other_cluster_count", {value.other_clusters.size()});
        return native;
    }
};

/// Where an SPI rack of a twin listens.
struct Rack {
    std::optional<std::string> name{};
    /// `socket://HOST:PORT`.
    std::optional<std::string> address{};
};

template <>
struct Convert<Rack> {
    using Native = ::QraceTwinRack;

    static Rack from_native(const Native& native) {
        Rack value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.address = generated::from_native<std::optional<std::string>>(native.address);
        return value;
    }
};

/// Where a twin's instruments listen, which a program connects to as to real instruments.
struct Addresses {
    /// The cluster's, as `HOST:PORT`.
    std::optional<std::string> cluster{};
    /// `rack_count` racks, in the order of their names.
    std::vector<Rack> racks{};
    /// `other_cluster_count` further clusters, in the order of their names.
    std::vector<ClusterAddress> other_clusters{};
};

template <>
struct Convert<Addresses> {
    using Native = ::QraceTwinAddresses;

    static Addresses from_native(const Native& native) {
        Addresses value;
        value.cluster = generated::from_native<std::optional<std::string>>(native.cluster);
        value.racks = read_array<Rack>(native.racks, native.rack_count);
        value.other_clusters = read_array<ClusterAddress>(native.other_clusters, native.other_cluster_count);
        return value;
    }
};

/// A transmon's readout resonator, by the name of its transmon.
struct Resonator {
    std::optional<std::string> name{};
    /// Of its dip with its transmon in |0>, at a weak readout, in Hz.
    double frequency{};
    /// The shift of its dip, in Hz, with its transmon in |1>; not 0.
    double dispersive_shift{};
    /// Of its dip at a readout too strong for the transmon to shift it, in Hz.
    double bare_frequency{};
    /// The amplitude at the chip at which its dip is half way to its bare frequency.
    double critical_amplitude{};
    double internal_quality{};
    double coupling_quality{};
};

template <>
struct Convert<Resonator> {
    using Native = ::QraceTwinResonator;

    static Native to_native(const Resonator& value, Arena& arena) {
        Native native{};
        native.name = generated::to_native(value.name, arena);
        native.frequency = generated::to_native(value.frequency, arena);
        native.dispersive_shift = generated::to_native(value.dispersive_shift, arena);
        native.bare_frequency = generated::to_native(value.bare_frequency, arena);
        native.critical_amplitude = generated::to_native(value.critical_amplitude, arena);
        native.internal_quality = generated::to_native(value.internal_quality, arena);
        native.coupling_quality = generated::to_native(value.coupling_quality, arena);
        return native;
    }

    static Resonator from_native(const Native& native) {
        Resonator value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.frequency = generated::from_native<double>(native.frequency);
        value.dispersive_shift = generated::from_native<double>(native.dispersive_shift);
        value.bare_frequency = generated::from_native<double>(native.bare_frequency);
        value.critical_amplitude = generated::from_native<double>(native.critical_amplitude);
        value.internal_quality = generated::from_native<double>(native.internal_quality);
        value.coupling_quality = generated::from_native<double>(native.coupling_quality);
        return value;
    }
};

/// A fixed-frequency transmon of a chip, by its name.
struct Transmon {
    std::optional<std::string> name{};
    /// Of the transition from |0> to |1>, in Hz.
    double frequency{};
    /// The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
    double anharmonicity{};
    /// The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
    double rabi_frequency{};
    /// The relaxation time, in seconds.
    double t1{};
    /// The dephasing time, in seconds: at most twice `t1`.
    double t2{};
    PhaseDirection phase_direction{};
    /// The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5.
    double residual_population{};
    /// How far its frequency wanders, in Hz over the square root of a second the chip plays.
    double frequency_drift{};
};

template <>
struct Convert<Transmon> {
    using Native = ::QraceTwinTransmon;

    static Native to_native(const Transmon& value, Arena& arena) {
        Native native{};
        native.name = generated::to_native(value.name, arena);
        native.frequency = generated::to_native(value.frequency, arena);
        native.anharmonicity = generated::to_native(value.anharmonicity, arena);
        native.rabi_frequency = generated::to_native(value.rabi_frequency, arena);
        native.t1 = generated::to_native(value.t1, arena);
        native.t2 = generated::to_native(value.t2, arena);
        native.phase_direction = generated::to_native(value.phase_direction, arena);
        native.residual_population = generated::to_native(value.residual_population, arena);
        native.frequency_drift = generated::to_native(value.frequency_drift, arena);
        return native;
    }

    static Transmon from_native(const Native& native) {
        Transmon value;
        value.name = generated::from_native<std::optional<std::string>>(native.name);
        value.frequency = generated::from_native<double>(native.frequency);
        value.anharmonicity = generated::from_native<double>(native.anharmonicity);
        value.rabi_frequency = generated::from_native<double>(native.rabi_frequency);
        value.t1 = generated::from_native<double>(native.t1);
        value.t2 = generated::from_native<double>(native.t2);
        value.phase_direction = generated::from_native<PhaseDirection>(native.phase_direction);
        value.residual_population = generated::from_native<double>(native.residual_population);
        value.frequency_drift = generated::from_native<double>(native.frequency_drift);
        return value;
    }
};

/// A chip: each array holds its count of values, and is null if that is 0. A number that may be
/// left out is null if it is.
struct ChipValues {
    std::vector<Transmon> transmons{};
    std::vector<Resonator> resonators{};
    std::vector<Coupler> couplers{};
    /// Whether two driven transmons pick up the static ZZ of the parked coupler between them;
    /// true if null.
    std::optional<bool> static_zz{};
    /// What seeds the noise; fresh for each twin if null.
    std::optional<std::uint64_t> noise_seed{};
    /// How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
    std::optional<std::uint32_t> flux_phase_bins{};
};

template <>
struct Convert<ChipValues> {
    using Native = ::QraceTwinChipValues;

    static Native to_native(const ChipValues& value, Arena& arena) {
        Native native{};
        native.transmons = copy_array(value.transmons, arena);
        native.transmon_count = get_length("transmon_count", {value.transmons.size()});
        native.resonators = copy_array(value.resonators, arena);
        native.resonator_count = get_length("resonator_count", {value.resonators.size()});
        native.couplers = copy_array(value.couplers, arena);
        native.coupler_count = get_length("coupler_count", {value.couplers.size()});
        native.static_zz = copy_optional(value.static_zz, arena);
        native.noise_seed = copy_optional(value.noise_seed, arena);
        native.flux_phase_bins = copy_optional(value.flux_phase_bins, arena);
        return native;
    }

    static ChipValues from_native(const Native& native) {
        ChipValues value;
        value.transmons = read_array<Transmon>(native.transmons, native.transmon_count);
        value.resonators = read_array<Resonator>(native.resonators, native.resonator_count);
        value.couplers = read_array<Coupler>(native.couplers, native.coupler_count);
        value.static_zz = read_optional<bool>(native.static_zz);
        value.noise_seed = read_optional<std::uint64_t>(native.noise_seed);
        value.flux_phase_bins = read_optional<std::uint32_t>(native.flux_phase_bins);
        return value;
    }
};

/// A wiring: each array holds its count of values, and is null if that is 0.
struct WiringValues {
    std::vector<Drive> drives{};
    std::vector<Feedline> feedlines{};
    std::vector<FluxLine> fluxes{};
    std::vector<BiasLine> biases{};
    std::vector<Crosstalk> crosstalk{};
    /// The names of the clusters that SYNQ joins, which share their reference.
    std::vector<std::optional<std::string>> synq{};
};

template <>
struct Convert<WiringValues> {
    using Native = ::QraceTwinWiringValues;

    static Native to_native(const WiringValues& value, Arena& arena) {
        Native native{};
        native.drives = copy_array(value.drives, arena);
        native.drive_count = get_length("drive_count", {value.drives.size()});
        native.feedlines = copy_array(value.feedlines, arena);
        native.feedline_count = get_length("feedline_count", {value.feedlines.size()});
        native.fluxes = copy_array(value.fluxes, arena);
        native.flux_count = get_length("flux_count", {value.fluxes.size()});
        native.biases = copy_array(value.biases, arena);
        native.bias_count = get_length("bias_count", {value.biases.size()});
        native.crosstalk = copy_array(value.crosstalk, arena);
        native.crosstalk_count = get_length("crosstalk_count", {value.crosstalk.size()});
        native.synq = copy_array(value.synq, arena);
        native.synq_count = get_length("synq_count", {value.synq.size()});
        return native;
    }

    static WiringValues from_native(const Native& native) {
        WiringValues value;
        value.drives = read_array<Drive>(native.drives, native.drive_count);
        value.feedlines = read_array<Feedline>(native.feedlines, native.feedline_count);
        value.fluxes = read_array<FluxLine>(native.fluxes, native.flux_count);
        value.biases = read_array<BiasLine>(native.biases, native.bias_count);
        value.crosstalk = read_array<Crosstalk>(native.crosstalk, native.crosstalk_count);
        value.synq = read_array<std::optional<std::string>>(native.synq, native.synq_count);
        return value;
    }
};

}  // namespace qrace_twin::generated
