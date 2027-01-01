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

waveform <- function(data, index = NULL) {
  list(data = data, index = index)
}

acquisition_spec <- function(num_bins, index = NULL) {
  list(num_bins = num_bins, index = index)
}

q1_sequence <- function(program, waveforms = list(), weights = list(), acquisitions = list()) {
  sequence <- list(program = program, waveforms = waveforms, weights = weights, acquisitions = acquisitions)
  structure(sequence, class = "qrace_control_sequence")
}

read_sequence <- function(file) {
  document <- read_document(file)
  parse_sequence(document$text, document$format)
}

# The library reads it, as it does for every language: a misspelled key or a name given twice is an error.
parse_sequence <- function(text, format = "json") {
  new_object("sequence", qrace_control_sequence_read(text, format))
}

cluster_check_error_queue <- function(cluster) {
  qrace_control_qblox_check_error_queue(get_cluster_handle(cluster))
  invisible(cluster)
}

cluster_upload_sequence <- function(cluster, slot, sequencer, sequence) {
  # A sequence that was read has a handle of its own; one built in R is made into one for this call.
  if (inherits(sequence, "qrace_control_sequence") && !is.null(sequence$handle)) {
    handle <- sequence$handle
  } else {
    handle <- make_sequence_handle(sequence)
    on.exit(qrace_control_sequence_free(handle))
  }
  qrace_control_qblox_upload_sequence(get_cluster_handle(cluster), slot, sequencer, handle)
  invisible(cluster)
}

cluster_arm_sequencer <- function(cluster, slot, sequencer) {
  qrace_control_qblox_arm_sequencer(get_cluster_handle(cluster), slot, sequencer)
  invisible(cluster)
}

cluster_start_sequencer <- function(cluster, slot, sequencer) {
  qrace_control_qblox_start_sequencer(get_cluster_handle(cluster), slot, sequencer)
  invisible(cluster)
}

cluster_stop_sequencer <- function(cluster, slot, sequencer) {
  qrace_control_qblox_stop_sequencer(get_cluster_handle(cluster), slot, sequencer)
  invisible(cluster)
}

cluster_start_all_sequencers <- function(cluster) {
  qrace_control_qblox_start_all_sequencers(get_cluster_handle(cluster))
  invisible(cluster)
}

cluster_stop_all_sequencers <- function(cluster) {
  qrace_control_qblox_stop_all_sequencers(get_cluster_handle(cluster))
  invisible(cluster)
}

cluster_arm <- function(cluster, instructions) {
  qrace_control_qblox_arm(get_cluster_handle(cluster), get_instructions_handle(instructions))
  invisible(cluster)
}

cluster_sequencer_status <- function(cluster, slot, sequencer) {
  read_status(qrace_control_qblox_get_sequencer_status(get_cluster_handle(cluster), slot, sequencer))
}

cluster_wait_for_sequencer <- function(cluster, slot, sequencer, timeout = 10) {
  milliseconds <- get_milliseconds(timeout)
  handle <- get_cluster_handle(cluster)
  read_status(wait_for_run(cluster, qrace_control_qblox_wait_for_sequencer(handle, slot, sequencer, milliseconds)))
}

cluster_acquisitions <- function(cluster, slot, sequencer) {
  found <- qrace_control_qblox_get_acquisitions(get_cluster_handle(cluster), slot, sequencer)
  on.exit(qrace_control_acquisitions_free(found))
  acquisitions <- list()
  for (index in seq_len(qrace_control_acquisitions_get_count(found))) {
    item <- qrace_control_acquisitions_get(found, index - 1)
    acquisitions[[item$name]] <- read_acquisition(item)
  }
  acquisitions
}

cluster_delete_acquisition_data <- function(cluster, slot, sequencer) {
  qrace_control_qblox_delete_acquisition_data(get_cluster_handle(cluster), slot, sequencer)
  invisible(cluster)
}

cluster_store_scope_acquisition <- function(cluster, slot, sequencer, name) {
  qrace_control_qblox_store_scope_acquisition(get_cluster_handle(cluster), slot, sequencer, name)
  invisible(cluster)
}

cluster_set_reference_source <- function(cluster, is_internal) {
  qrace_control_qblox_set_reference_source(get_cluster_handle(cluster), is_internal)
  invisible(cluster)
}

cluster_set_module_parameter <- function(cluster, slot, parameter, index, value) {
  qrace_control_qblox_set_module_parameter(get_cluster_handle(cluster), slot, parameter, index, value)
  invisible(cluster)
}

cluster_module_parameter <- function(cluster, slot, parameter, index) {
  qrace_control_qblox_get_module_parameter(get_cluster_handle(cluster), slot, parameter, index)
}

cluster_sequencer_config <- function(cluster, slot, sequencer) {
  qrace_control_qblox_get_sequencer_config(get_cluster_handle(cluster), slot, sequencer)
}

cluster_update_sequencer_config <- function(cluster, slot, sequencer, changes) {
  qrace_control_qblox_update_sequencer_config(get_cluster_handle(cluster), slot, sequencer, write_changes(changes))
  invisible(cluster)
}

cluster_scope_config <- function(cluster, slot) {
  qrace_control_qblox_get_scope_config(get_cluster_handle(cluster), slot)
}

cluster_update_scope_config <- function(cluster, slot, changes) {
  qrace_control_qblox_update_scope_config(get_cluster_handle(cluster), slot, write_changes(changes))
  invisible(cluster)
}

cluster_io_channel_config <- function(cluster, slot, channel) {
  qrace_control_qblox_get_io_channel_config(get_cluster_handle(cluster), slot, channel)
}

cluster_update_io_channel_config <- function(cluster, slot, channel, changes) {
  qrace_control_qblox_update_io_channel_config(get_cluster_handle(cluster), slot, channel, write_changes(changes))
  invisible(cluster)
}

cluster_io_channel_scope_data <- function(cluster, slot, channel) {
  qrace_control_qblox_get_io_channel_scope_data(get_cluster_handle(cluster), slot, channel)
}

cluster_channel_map <- function(cluster, slot, sequencer) {
  read_channel_map(qrace_control_qblox_get_channel_map(get_cluster_handle(cluster), slot, sequencer))
}

cluster_set_channel_map <- function(cluster, slot, sequencer, path0, path1) {
  map <- QraceControlChannelMap(path0 = path0, path1 = path1)
  qrace_control_qblox_set_channel_map(get_cluster_handle(cluster), slot, sequencer, map)
  invisible(cluster)
}

cluster_acquisition_channel_map <- function(cluster, slot, sequencer) {
  read_channel_map(qrace_control_qblox_get_acquisition_channel_map(get_cluster_handle(cluster), slot, sequencer))
}

cluster_set_acquisition_channel_map <- function(cluster, slot, sequencer, path0, path1) {
  map <- QraceControlChannelMap(path0 = path0, path1 = path1)
  qrace_control_qblox_set_acquisition_channel_map(get_cluster_handle(cluster), slot, sequencer, map)
  invisible(cluster)
}

make_sequence_handle <- function(sequence) {
  if (!inherits(sequence, "qrace_control_sequence")) {
    stop("it must be a sequence of qrace-control, not ", class(sequence)[[1]], call. = FALSE)
  }
  make_waveforms <- function(waveforms) {
    lapply(get_names(waveforms, "waveforms"), function(name) {
      QraceControlWaveform(name = name, data = waveforms[[name]]$data, index = waveforms[[name]]$index)
    })
  }
  acquisitions <- lapply(get_names(sequence$acquisitions, "acquisitions"), function(name) {
    spec <- sequence$acquisitions[[name]]
    QraceControlAcquisitionSpec(name = name, num_bins = spec$num_bins, index = spec$index)
  })
  qrace_control_sequence_new(
    sequence$program,
    make_waveforms(sequence$waveforms),
    make_waveforms(sequence$weights),
    acquisitions
  )
}

read_status <- function(report) {
  on.exit(qrace_control_sequencer_report_free(report))
  qrace_control_sequencer_report_get(report)
}

read_acquisition <- function(item) {
  list(
    index = item$index,
    scope = list(path0 = item$scope_path0, path1 = item$scope_path1),
    bins = list(
      path0 = item$integration_path0,
      path1 = item$integration_path1,
      threshold = item$threshold,
      avg_cnt = item$avg_cnt
    )
  )
}

read_channel_map <- function(channels) {
  on.exit(qrace_control_channels_free(channels))
  qrace_control_channels_get(channels)
}

# Writes the changes of a configuration as the JSON object that the library takes.
write_changes <- function(changes) {
  if (!is.list(changes)) {
    stop("`changes` must be a list, by the JSON pointer of each value", call. = FALSE)
  }
  write_object(changes, get_names(changes, "changes"))
}

write_object <- function(values, names) {
  fields <- vapply(names, function(name) paste0(write_text(name), ":", write_json(values[[name]])), character(1))
  paste0("{", paste(fields, collapse = ","), "}")
}

write_json <- function(value) {
  if (is.null(value)) {
    return("null")
  }
  if (is.list(value) && !is.null(names(value))) {
    return(write_object(value, names(value)))
  }
  if (is.list(value) || length(value) != 1) {
    return(paste0("[", paste(vapply(value, write_json, character(1)), collapse = ","), "]"))
  }
  if (is.na(value) || is.numeric(value) && !is.finite(value)) {
    stop("a value of a configuration cannot be ", value, call. = FALSE)
  }
  if (is.character(value)) {
    write_text(value)
  } else if (is.logical(value)) {
    tolower(as.character(value))
  } else {
    format(value, digits = 17, scientific = 15, decimal.mark = ".")
  }
}

write_text <- function(text) {
  text <- gsub("\\", "\\\\", enc2utf8(text), fixed = TRUE)
  text <- gsub('"', '\\"', text, fixed = TRUE)
  paste0('"', text, '"')
}
