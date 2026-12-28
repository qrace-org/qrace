% This code is part of rfqontrol.
%
% (C) Copyright Chalmers Next Labs 2026
%
% This code is licensed under the Apache License, Version 2.0. You may
% obtain a copy of this license in the LICENSE file in the root directory
% of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
%
% Any modifications or derivative works of this code must retain this
% copyright notice, and modified files need to carry a notice indicating
% that they have been altered from the originals.

\name{sequencers}
\alias{sequencers}
\alias{waveform}
\alias{acquisition_spec}
\alias{q1_sequence}
\alias{read_sequence}
\alias{parse_sequence}
\alias{cluster_check_error_queue}
\alias{cluster_upload_sequence}
\alias{cluster_arm_sequencer}
\alias{cluster_start_sequencer}
\alias{cluster_stop_sequencer}
\alias{cluster_start_all_sequencers}
\alias{cluster_stop_all_sequencers}
\alias{cluster_arm}
\alias{cluster_sequencer_status}
\alias{cluster_wait_for_sequencer}
\alias{cluster_acquisitions}
\alias{cluster_delete_acquisition_data}
\alias{cluster_store_scope_acquisition}
\alias{cluster_set_reference_source}
\alias{cluster_set_module_parameter}
\alias{cluster_module_parameter}
\alias{cluster_sequencer_config}
\alias{cluster_update_sequencer_config}
\alias{cluster_scope_config}
\alias{cluster_update_scope_config}
\alias{cluster_io_channel_config}
\alias{cluster_update_io_channel_config}
\alias{cluster_io_channel_scope_data}
\alias{cluster_channel_map}
\alias{cluster_set_channel_map}
\alias{cluster_acquisition_channel_map}
\alias{cluster_set_acquisition_channel_map}
\title{Run the sequencers of a cluster one by one}
\description{
  Uploads a sequence of Q1ASM to a sequencer, runs it, reads what it acquired, and reads and changes the settings of
  a cluster.
}
\usage{
waveform(data, index = NULL)
acquisition_spec(num_bins, index = NULL)
q1_sequence(program, waveforms = list(), weights = list(), acquisitions = list())
read_sequence(file)
parse_sequence(text, format = "json")
cluster_check_error_queue(cluster)
cluster_upload_sequence(cluster, slot, sequencer, sequence)
cluster_arm_sequencer(cluster, slot, sequencer)
cluster_start_sequencer(cluster, slot, sequencer)
cluster_stop_sequencer(cluster, slot, sequencer)
cluster_start_all_sequencers(cluster)
cluster_stop_all_sequencers(cluster)
cluster_arm(cluster, instructions)
cluster_sequencer_status(cluster, slot, sequencer)
cluster_wait_for_sequencer(cluster, slot, sequencer, timeout = 10)
cluster_acquisitions(cluster, slot, sequencer)
cluster_delete_acquisition_data(cluster, slot, sequencer)
cluster_store_scope_acquisition(cluster, slot, sequencer, name)
cluster_set_reference_source(cluster, is_internal)
cluster_set_module_parameter(cluster, slot, parameter, index, value)
cluster_module_parameter(cluster, slot, parameter, index)
cluster_sequencer_config(cluster, slot, sequencer)
cluster_update_sequencer_config(cluster, slot, sequencer, changes)
cluster_scope_config(cluster, slot)
cluster_update_scope_config(cluster, slot, changes)
cluster_io_channel_config(cluster, slot, channel)
cluster_update_io_channel_config(cluster, slot, channel, changes)
cluster_io_channel_scope_data(cluster, slot, channel)
cluster_channel_map(cluster, slot, sequencer)
cluster_set_channel_map(cluster, slot, sequencer, path0, path1)
cluster_acquisition_channel_map(cluster, slot, sequencer)
cluster_set_acquisition_channel_map(cluster, slot, sequencer, path0, path1)
}
\arguments{
  \item{file}{A sequence file of \code{qblox-instruments}, ending in \code{.json}.}
  \item{text}{The text of such a file.}
  \item{format}{The format of the text: \code{"json"}.}
  \item{data}{The samples, each between -1 and 1.}
  \item{index}{The number the program refers to it by: the cluster picks one if left out.}
  \item{num_bins}{How many bins the acquisition has.}
  \item{program}{The Q1ASM of the sequence.}
  \item{waveforms}{A list by name of \code{waveform}s.}
  \item{weights}{A list by name of \code{waveform}s.}
  \item{acquisitions}{A list by name of \code{acquisition_spec}s.}
  \item{cluster}{What \code{\link{cluster_connect}} gave.}
  \item{slot}{The slot of the module.}
  \item{sequencer}{The number of the sequencer, from 0.}
  \item{sequence}{What \code{q1_sequence}, \code{read_sequence} or \code{parse_sequence} gave.}
  \item{instructions}{The instructions of a cluster.}
  \item{timeout}{In seconds.}
  \item{name}{The name of the acquisition.}
  \item{is_internal}{Whether the reference clock is the internal one.}
  \item{parameter}{\code{"dac_offset"} or another setting of a module.}
  \item{value}{What it is set to.}
  \item{changes}{A list of the new values by the JSON pointer of each, as \code{list("/seq_proc/sync_en" = TRUE)}.}
  \item{channel}{The number of the channel, from 0.}
  \item{path0}{The outputs or inputs of path I.}
  \item{path1}{The outputs or inputs of path Q.}
}
\value{
  A sequence, a waveform or an acquisition; a status, a list of acquisitions by name, a channel map as \code{path0}
  and \code{path1}, the text of JSON of a configuration or of scope data, or the cluster, invisibly.
}
