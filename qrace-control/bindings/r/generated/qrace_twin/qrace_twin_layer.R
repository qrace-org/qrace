# This code is part of qrace.
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
#
# Generated from the abi.json of qrace_twin by qrace-control-bindgen. Do not edit.

# The version of the library this was generated from.
QRACE_TWIN_VERSION <- "2027.1.0-rc.6"

# Gives back what a call gave, or stops if it failed.
qrace_twin_check <- function(result) {
  if (inherits(result, "qrace_twin_failure")) {
    stop(twin_library_failure(result$status, result$message, result$line, result$column, result$detail))
  }
  result
}

# A coupler's DC bias: an output of a module of an SPI rack.
# component: The name of the rack.
# module: The module's address in the rack, from 1 to 15.
# dac: The output's index on the module.
# resistance: The resistance, in ohms, that turns the voltage of a D5a into a current; null on an S4g.
QraceTwinBiasLine <- function(
  coupler = NULL,
  component = NULL,
  module = NULL,
  dac = NULL,
  resistance = NULL
) {
  list(coupler = coupler, component = component, module = module, dac = dac, resistance = resistance)
}

# A chip: each array holds its count of values, and is null if that is 0. A number that may be
# left out is null if it is.
# static_zz: Whether two driven transmons pick up the static ZZ of the parked coupler between them; true if null.
# noise_seed: What seeds the noise; fresh for each twin if null.
# flux_phase_bins: How many bins a turn of a flux pulse's carrier phase is rounded to; exact if null.
QraceTwinChipValues <- function(
  transmons = NULL,
  resonators = NULL,
  couplers = NULL,
  static_zz = NULL,
  noise_seed = NULL,
  flux_phase_bins = NULL
) {
  list(
    transmons = transmons,
    resonators = resonators,
    couplers = couplers,
    static_zz = static_zz,
    noise_seed = noise_seed,
    flux_phase_bins = flux_phase_bins
  )
}

# A further cluster of a twin of several. Zeros and nulls but for `name` are the defaults.
# name: The name the wiring gives it.
# port: Its local port; 0 picks a free one.
# modules: `module_count` modules, as those of `QraceTwinOptions`.
QraceTwinCluster <- function(name = NULL, port = NULL, modules = NULL) {
  list(name = name, port = port, modules = modules)
}

# An RF output or input of a module of a cluster, and the gain of the cable on it.
# component: The name of the cluster.
# slot: The module's slot, from 1.
# gain: In dB, attenuators and amplifiers together.
QraceTwinConnector <- function(component = NULL, slot = NULL, index = NULL, gain = NULL) {
  list(component = component, slot = slot, index = index, gain = gain)
}

# A flux-tunable coupler, by its name. A number that may be left out is null if it is.
# transmons: The names of the transmons it couples.
# max_frequency: Of its transition from |0> to |1> at zero flux, in Hz.
# asymmetry: The part of its Josephson energy left at half a flux quantum, from 0 to 1.
# anharmonicity: In Hz; below 0.
# couplings: Its exchange coupling to each of its transmons, in their order, in Hz.
# direct_coupling: The exchange coupling between its transmons themselves, in Hz.
# t1: Its relaxation time, in seconds; null if it does not decay.
# t2: Its dephasing time, in seconds; given with `t1`.
# flux_offset: Its flux, in flux quanta, without a current or a pulse.
# flux_per_current: The flux, in flux quanta, of an ampere of DC current.
# flux_per_amplitude: The flux, in flux quanta, of an amplitude of 1 on its flux line at the chip; not 0.
QraceTwinCoupler <- function(
  name = NULL,
  transmons = NULL,
  max_frequency = NULL,
  asymmetry = NULL,
  anharmonicity = NULL,
  couplings = NULL,
  direct_coupling = NULL,
  t1 = NULL,
  t2 = NULL,
  flux_offset = NULL,
  flux_per_current = NULL,
  flux_per_amplitude = NULL
) {
  list(
    name = name,
    transmons = transmons,
    max_frequency = max_frequency,
    asymmetry = asymmetry,
    anharmonicity = anharmonicity,
    couplings = couplings,
    direct_coupling = direct_coupling,
    t1 = t1,
    t2 = t2,
    flux_offset = flux_offset,
    flux_per_current = flux_per_current,
    flux_per_amplitude = flux_per_amplitude
  )
}

# What a transmon's drive line plays that also reaches another transmon.
# line: The transmon whose drive line it is.
# transmon: The transmon it also reaches.
# gain: Its amplitude at that transmon, against the line's at its own.
# phase: How far its carrier is ahead there of the line's at its own, in degrees.
QraceTwinCrosstalk <- function(line = NULL, transmon = NULL, gain = NULL, phase = NULL) {
  list(line = line, transmon = transmon, gain = gain, phase = phase)
}

# The drive line of a transmon.
QraceTwinDrive <- function(transmon = NULL, connector = NULL) {
  list(transmon = transmon, connector = connector)
}

# A readout feedline: the resonators hanging on it, and where it meets the cluster.
# transmons: The names of the `transmon_count` transmons whose resonators hang on it.
# source: The output that drives it.
# sink: The input it reaches.
# noise: The standard deviation of the I, and of the Q, averaged over a microsecond, in full-scale units.
# delay: The time of flight from its output to its input, in ns.
QraceTwinFeedline <- function(transmons = NULL, source = NULL, sink = NULL, noise = NULL, delay = NULL) {
  list(transmons = transmons, source = source, sink = sink, noise = noise, delay = delay)
}

# A coupler's flux line.
# mixer_frequency: The frequency of the local oscillator that mixes an RF output down, in Hz; null for a baseband output.
QraceTwinFluxLine <- function(coupler = NULL, port = NULL, mixer_frequency = NULL) {
  list(coupler = coupler, port = port, mixer_frequency = mixer_frequency)
}

# A module of a twin's cluster, in a slot.
QraceTwinModule <- function(slot = NULL, module_type = NULL) {
  list(slot = slot, module_type = module_type)
}

# How a twin is started. Zeros and nulls are the defaults.
# cluster: The name the wiring gives the cluster; `cluster` if null.
# port: The cluster's local port; 0 picks a free one.
# seed: What the noise starts from, in place of the chip's `noise_seed`; the chip's if null.
# modules: `module_count` modules, each in a slot the wiring would give another module. Each other slot the wiring names gets the module it needs.
# idn: The answer to `*IDN?`; that of a cluster if null.
# other_clusters: `other_cluster_count` further clusters, besides `cluster`; none if 0.
QraceTwinOptions <- function(
  cluster = NULL,
  port = NULL,
  seed = NULL,
  modules = NULL,
  idn = NULL,
  other_clusters = NULL
) {
  list(
    cluster = cluster,
    port = port,
    seed = seed,
    modules = modules,
    idn = idn,
    other_clusters = other_clusters
  )
}

# A transmon's readout resonator, by the name of its transmon.
# frequency: Of its dip with its transmon in |0>, at a weak readout, in Hz.
# dispersive_shift: The shift of its dip, in Hz, with its transmon in |1>; not 0.
# bare_frequency: Of its dip at a readout too strong for the transmon to shift it, in Hz.
# critical_amplitude: The amplitude at the chip at which its dip is half way to its bare frequency.
QraceTwinResonator <- function(
  name = NULL,
  frequency = NULL,
  dispersive_shift = NULL,
  bare_frequency = NULL,
  critical_amplitude = NULL,
  internal_quality = NULL,
  coupling_quality = NULL
) {
  list(
    name = name,
    frequency = frequency,
    dispersive_shift = dispersive_shift,
    bare_frequency = bare_frequency,
    critical_amplitude = critical_amplitude,
    internal_quality = internal_quality,
    coupling_quality = coupling_quality
  )
}

# A fixed-frequency transmon of a chip, by its name.
# frequency: Of the transition from |0> to |1>, in Hz.
# anharmonicity: The frequency of |1> to |2> less that of |0> to |1>, in Hz; below 0.
# rabi_frequency: The Rabi frequency, in Hz, of a resonant drive of amplitude 1 at the chip.
# t1: The relaxation time, in seconds.
# t2: The dephasing time, in seconds: at most twice `t1`.
# residual_population: The population of |1> that it relaxes to, as its bath excites it, from 0 up to 0.5.
# frequency_drift: How far its frequency wanders, in Hz over the square root of a second the chip plays.
QraceTwinTransmon <- function(
  name = NULL,
  frequency = NULL,
  anharmonicity = NULL,
  rabi_frequency = NULL,
  t1 = NULL,
  t2 = NULL,
  phase_direction = NULL,
  residual_population = NULL,
  frequency_drift = NULL
) {
  list(
    name = name,
    frequency = frequency,
    anharmonicity = anharmonicity,
    rabi_frequency = rabi_frequency,
    t1 = t1,
    t2 = t2,
    phase_direction = phase_direction,
    residual_population = residual_population,
    frequency_drift = frequency_drift
  )
}

# A wiring: each array holds its count of values, and is null if that is 0.
# synq: The names of the clusters that SYNQ joins, which share their reference.
QraceTwinWiringValues <- function(
  drives = NULL,
  feedlines = NULL,
  fluxes = NULL,
  biases = NULL,
  crosstalk = NULL,
  synq = NULL
) {
  list(
    drives = drives,
    feedlines = feedlines,
    fluxes = fluxes,
    biases = biases,
    crosstalk = crosstalk,
    synq = synq
  )
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_twin_stop <- function(handle) {
  invisible(.Call(C_qrace_twin_stop, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_twin_chip_free <- function(handle) {
  invisible(.Call(C_qrace_twin_chip_free, handle))
}

# Frees it now, and not once R finds that nothing holds it. A second time does nothing.
qrace_twin_wiring_free <- function(handle) {
  invisible(.Call(C_qrace_twin_wiring_free, handle))
}

# Writes the values of a chip to `*values`, every one of them set that it has. Its pointers are
# valid until the chip is freed.
qrace_twin_chip_get_values <- function(chip) {
  qrace_twin_check(.Call(C_qrace_twin_chip_get_values, chip))
}

# Makes a chip of values, and checks it as `qrace_twin_chip_read` checks one it reads. A name given
# twice is refused. The values are copied: they may be freed once it returns.
#
# On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
qrace_twin_chip_new <- function(values) {
  qrace_twin_check(.Call(C_qrace_twin_chip_new, values))
}

# Reads a chip from text of a format, and checks it: that it has the attributes of a chip and no
# others, each of its type and in its range, and that its names match.
#
# On success `*chip` is a handle to free with `qrace_twin_chip_free`; on failure it is null.
qrace_twin_chip_read <- function(text, format) {
  qrace_twin_check(.Call(C_qrace_twin_chip_read, text, format))
}

# Writes a chip to `*json`, every attribute of it set. Free it with `qrace_twin_free_string`.
qrace_twin_chip_to_json <- function(chip) {
  qrace_twin_check(.Call(C_qrace_twin_chip_to_json, chip))
}

# Writes the twin's addresses to `*addresses`. Its pointers are valid until the twin is stopped.
qrace_twin_get_addresses <- function(twin) {
  qrace_twin_check(.Call(C_qrace_twin_get_addresses, twin))
}

# Writes the version of the library that is loaded to `*version`, as `2027.1.0-rc.6`. It may be
# another than the one a program was compiled with. Free it with `qrace_twin_free_string`.
qrace_twin_get_version <- function() {
  qrace_twin_check(.Call(C_qrace_twin_get_version))
}

# Starts the digital twin of a chip, its wiring and its instruments, on free local ports, and
# writes its handle to `*twin`, or null if it fails. The chip and the wiring are copied: they may
# be freed once it returns.
#
# `options` is null for the defaults. A chip and a wiring that do not fit each other, or a module
# that does not fit the wiring, are `QRACE_TWIN_INVALID_INPUT`.
qrace_twin_start <- function(chip, wiring, options) {
  qrace_twin_check(.Call(C_qrace_twin_start, chip, wiring, options))
}

# Writes the values of a wiring to `*values`. Its pointers are valid until the wiring is freed.
qrace_twin_wiring_get_values <- function(wiring) {
  qrace_twin_check(.Call(C_qrace_twin_wiring_get_values, wiring))
}

# Makes a wiring of values, and checks it as `qrace_twin_wiring_read` checks one it reads, as
# `qrace_twin_chip_new` makes a chip. Free it with `qrace_twin_wiring_free`.
qrace_twin_wiring_new <- function(values) {
  qrace_twin_check(.Call(C_qrace_twin_wiring_new, values))
}

# Reads a wiring from text of a format, as `qrace_twin_chip_read` reads a chip. Its values are
# checked as far as they can be without the chip and the cluster, which starting a twin checks.
# Free it with `qrace_twin_wiring_free`.
qrace_twin_wiring_read <- function(text, format) {
  qrace_twin_check(.Call(C_qrace_twin_wiring_read, text, format))
}

# Writes a wiring to `*json`. Free it with `qrace_twin_free_string`.
qrace_twin_wiring_to_json <- function(wiring) {
  qrace_twin_check(.Call(C_qrace_twin_wiring_to_json, wiring))
}

