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
  new_object("device_config", qrace_tuner_device_config_read(text, format))
}

read_node_config <- function(file) {
  document <- read_document(file)
  parse_node_config(document$text, document$format)
}

parse_node_config <- function(text, format = "json") {
  new_object("node_config", qrace_tuner_node_config_read(text, format))
}

read_hardware_config <- function(file) {
  document <- read_document(file)
  parse_hardware_config(document$text, document$format)
}

parse_hardware_config <- function(text, format = "json") {
  new_object("hardware_config", qrace_tuner_hardware_config_read(text, format))
}

read_spi_config <- function(file) {
  document <- read_document(file)
  parse_spi_config(document$text, document$format)
}

parse_spi_config <- function(text, format = "json") {
  new_object("spi_config", qrace_tuner_spi_config_read(text, format))
}

read_limits <- function(file) {
  document <- read_document(file)
  parse_limits(document$text, document$format)
}

parse_limits <- function(text, format = "json") {
  new_object("limits", qrace_tuner_limits_read(text, format))
}

read_device_state <- function(file) {
  document <- read_document(file)
  parse_device_state(document$text, document$format)
}

parse_device_state <- function(text, format = "json") {
  new_object("device_state", qrace_tuner_device_state_read(text, format))
}

to_json <- function(x) {
  UseMethod("to_json")
}

to_json.tuner_device_config <- function(x) {
  qrace_tuner_device_config_to_json(x$handle)
}

to_json.tuner_node_config <- function(x) {
  qrace_tuner_node_config_to_json(x$handle)
}

to_json.tuner_hardware_config <- function(x) {
  qrace_tuner_hardware_config_to_json(x$handle)
}

to_json.tuner_spi_config <- function(x) {
  qrace_tuner_spi_config_to_json(x$handle)
}

to_json.tuner_limits <- function(x) {
  qrace_tuner_limits_to_json(x$handle)
}

to_json.tuner_device_state <- function(x) {
  qrace_tuner_device_state_to_json(x$handle)
}

to_calibration_seed <- function(state) {
  qrace_tuner_device_state_to_calibration_seed(get_handle(state, "device_state"))
}

print.tuner_object <- function(x, ...) {
  name <- sub("tuner_", "", class(x)[[1]], fixed = TRUE)
  cat("<qrace.tuner ", gsub("_", " ", name, fixed = TRUE), ">\n", sep = "")
  invisible(x)
}

# An object around a handle of the library.
new_object <- function(name, handle) {
  structure(list(handle = handle), class = c(paste0("tuner_", name), "tuner_object"))
}

# The handle of an object, which must be of the class a function takes.
get_handle <- function(x, name) {
  if (!inherits(x, paste0("tuner_", name))) {
    stop(
      "it must be a ", gsub("_", " ", name, fixed = TRUE), " of qrace.tuner, not ", class(x)[[1]],
      call. = FALSE
    )
  }
  x$handle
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
