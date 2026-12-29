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

twin_start <- function(
  chip,
  wiring,
  cluster = NULL,
  port = NULL,
  seed = NULL,
  modules = NULL,
  idn = NULL,
  other_clusters = list()
) {
  others <- lapply(get_names(other_clusters, "other_clusters"), function(name) {
    other <- other_clusters[[name]]
    QraceTwinCluster(name = name, port = other$port, modules = make_modules(other$modules))
  })
  handle <- qrace_twin_start(
    check_object(chip, "chip")$handle,
    check_object(wiring, "wiring")$handle,
    QraceTwinOptions(
      cluster = cluster,
      port = port,
      seed = seed,
      modules = make_modules(modules),
      idn = idn,
      other_clusters = others
    )
  )
  addresses <- qrace_twin_get_addresses(handle)
  new_object(
    "twin",
    handle,
    cluster_address = addresses$cluster,
    rack_addresses = read_addresses(addresses$racks),
    other_cluster_addresses = read_addresses(addresses$other_clusters)
  )
}

close.qrace_control_twin <- function(con, ...) {
  qrace_twin_stop(con$handle)
}

# The address of each instrument, by its name.
make_modules <- function(modules) {
  unname(Map(
    function(slot, type) QraceTwinModule(slot = as.numeric(slot), module_type = type),
    get_names(modules, "modules"),
    modules
  ))
}

read_addresses <- function(found) {
  addresses <- vapply(found, function(one) one$address, character(1))
  names(addresses) <- vapply(found, function(one) one$name, character(1))
  addresses
}
