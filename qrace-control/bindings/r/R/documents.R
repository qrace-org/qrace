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

read_device_config <- function(file) {
  document <- read_document(file)
  parse_device_config(document$text, document$format)
}

parse_device_config <- function(text, format = "json") {
  new_object("device_config", qrace_control_device_config_read(text, format))
}

read_hardware_config <- function(file) {
  document <- read_document(file)
  parse_hardware_config(document$text, document$format)
}

parse_hardware_config <- function(text, format = "json") {
  new_object("hardware_config", qrace_control_hardware_config_read(text, format))
}

read_chip <- function(file) {
  document <- read_document(file)
  parse_chip(document$text, document$format)
}

parse_chip <- function(text, format = "toml") {
  new_object("chip", qrace_twin_chip_read(text, format))
}

read_wiring <- function(file) {
  document <- read_document(file)
  parse_wiring(document$text, document$format)
}

parse_wiring <- function(text, format = "toml") {
  new_object("wiring", qrace_twin_wiring_read(text, format))
}

parse_cluster_instructions <- function(json) {
  new_object("cluster_instructions", qrace_control_cluster_instructions_read(json, "json"))
}

to_json <- function(x) {
  UseMethod("to_json")
}

to_json.qrace_control_device_config <- function(x) {
  qrace_control_device_config_to_json(x$handle)
}

to_json.qrace_control_hardware_config <- function(x) {
  qrace_control_hardware_config_to_json(x$handle)
}

to_json.qrace_control_cluster_instructions <- function(x) {
  qrace_control_cluster_instructions_to_json(x$handle)
}

to_json.qrace_control_chip <- function(x) {
  qrace_twin_chip_to_json(x$handle)
}

to_json.qrace_control_wiring <- function(x) {
  qrace_twin_wiring_to_json(x$handle)
}

print.qrace_control_object <- function(x, ...) {
  name <- sub("qrace_control_", "", class(x)[[1]], fixed = TRUE)
  cat("<qrace-control ", gsub("_", " ", name, fixed = TRUE), ">\n", sep = "")
  invisible(x)
}

# An object around a handle of the library, with members of its own.
new_object <- function(name, handle, ...) {
  structure(list(handle = handle, ...), class = c(paste0("qrace_control_", name), "qrace_control_object"))
}

# Gives an object back if it is of the class a function takes.
check_object <- function(x, name) {
  if (!inherits(x, paste0("qrace_control_", name))) {
    stop("it must be a ", gsub("_", " ", name, fixed = TRUE), " of qrace-control, not ", class(x)[[1]], call. = FALSE)
  }
  x
}

# The text of a file, and the format that the end of its name says it is in.
read_document <- function(file) {
  format <- switch(
    tolower(tools::file_ext(file)),
    json = "json",
    toml = "toml",
    yaml = ,
    yml = "yaml",
    stop("the name of ", file, " ends in none of .json, .toml, .yaml and .yml", call. = FALSE)
  )
  if (!file.exists(file)) {
    stop("there is no file ", file, call. = FALSE)
  }
  bytes <- readBin(file, "raw", file.size(file))
  # Some editors start a file with a byte order mark, which is no part of its text.
  if (identical(bytes[1:3], as.raw(c(0xEF, 0xBB, 0xBF)))) {
    bytes <- bytes[-(1:3)]
  }
  text <- rawToChar(bytes)
  Encoding(text) <- "UTF-8"
  list(text = text, format = format)
}
