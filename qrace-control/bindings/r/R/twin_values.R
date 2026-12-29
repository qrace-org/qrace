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

transmon <- function(
  frequency,
  anharmonicity,
  rabi_frequency,
  t1,
  t2,
  phase_direction = "behind",
  residual_population = 0,
  frequency_drift = 0
) {
  list(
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

resonator <- function(
  frequency,
  dispersive_shift,
  bare_frequency,
  critical_amplitude,
  internal_quality,
  coupling_quality
) {
  list(
    frequency = frequency,
    dispersive_shift = dispersive_shift,
    bare_frequency = bare_frequency,
    critical_amplitude = critical_amplitude,
    internal_quality = internal_quality,
    coupling_quality = coupling_quality
  )
}

coupler <- function(
  transmons,
  max_frequency,
  anharmonicity,
  couplings,
  flux_per_amplitude,
  asymmetry = 0,
  direct_coupling = 0,
  t1 = NULL,
  t2 = NULL,
  flux_offset = 0,
  flux_per_current = 0
) {
  list(
    transmons = transmons,
    max_frequency = max_frequency,
    anharmonicity = anharmonicity,
    couplings = couplings,
    flux_per_amplitude = flux_per_amplitude,
    asymmetry = asymmetry,
    direct_coupling = direct_coupling,
    t1 = t1,
    t2 = t2,
    flux_offset = flux_offset,
    flux_per_current = flux_per_current
  )
}

connector <- function(component, slot, index, gain = 0) {
  QraceTwinConnector(component = component, slot = slot, index = index, gain = gain)
}

feedline <- function(transmons, source, sink, noise = 0, delay = 0) {
  QraceTwinFeedline(transmons = transmons, source = source, sink = sink, noise = noise, delay = delay)
}

flux_line <- function(port, mixer_frequency = NULL) {
  list(port = port, mixer_frequency = mixer_frequency)
}

bias_line <- function(component, module, dac, resistance = NULL) {
  list(component = component, module = module, dac = dac, resistance = resistance)
}

crosstalk <- function(line, transmon, gain, phase = 0) {
  QraceTwinCrosstalk(line = line, transmon = transmon, gain = gain, phase = phase)
}

other_cluster <- function(port = 0, modules = list()) {
  list(port = port, modules = modules)
}

chip <- function(
  transmons,
  resonators,
  couplers = list(),
  static_zz = TRUE,
  noise_seed = NULL,
  flux_phase_bins = NULL
) {
  values <- QraceTwinChipValues(
    transmons = make_named(QraceTwinTransmon, transmons, "transmons"),
    resonators = make_named(QraceTwinResonator, resonators, "resonators"),
    couplers = make_named(QraceTwinCoupler, couplers, "couplers"),
    static_zz = static_zz,
    noise_seed = noise_seed,
    flux_phase_bins = flux_phase_bins
  )
  new_object("chip", qrace_twin_chip_new(values))
}

wiring <- function(drives, feedlines, fluxes = list(), biases = list(), crosstalk = list(), synq = character()) {
  values <- QraceTwinWiringValues(
    drives = lapply(get_names(drives, "drives"), function(name) {
      QraceTwinDrive(transmon = name, connector = drives[[name]])
    }),
    feedlines = unname(feedlines),
    fluxes = lapply(get_names(fluxes, "fluxes"), function(name) {
      do.call(QraceTwinFluxLine, c(list(coupler = name), fluxes[[name]]))
    }),
    biases = lapply(get_names(biases, "biases"), function(name) {
      do.call(QraceTwinBiasLine, c(list(coupler = name), biases[[name]]))
    }),
    crosstalk = unname(crosstalk),
    synq = synq
  )
  new_object("wiring", qrace_twin_wiring_new(values))
}

# Each of a list by name, with the name in it.
make_named <- function(struct, values, argument) {
  lapply(get_names(values, argument), function(name) do.call(struct, c(list(name = name), values[[name]])))
}
