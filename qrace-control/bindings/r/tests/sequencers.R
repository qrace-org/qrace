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

# Sequencers run one by one, as tests/test_qblox_cluster.py of the Python package.

library(qrace.control)
source("utils/checks.R")
source("utils/emulator.R")
source("utils/two_qubits.R")

QCM_SLOT <- 2
QRM_SLOT <- 4
BIN_COUNT <- 10

acquiring <- q1_sequence(
  "
        move    0, R0     # bin
        move    10, R1    # bins left
        move    0, R2     # weight
  shot: play    0, 0, 4
        acquire_weighed 0, R0, R2, R2, 100
        add     R0, 1, R0
        wait    1000
        loop    R1, @shot
        stop
  ",
  waveforms = list(block = waveform(rep(0.5, 4), index = 0)),
  weights = list(flat = waveform(rep(1, 4), index = 0)),
  acquisitions = list(
    averaged = acquisition_spec(BIN_COUNT, index = 0),
    single = acquisition_spec(1, index = 1)
  )
)

test("a sequence runs and its acquisitions come back", with_cluster(function(cluster) {
  cluster_upload_sequence(cluster, QRM_SLOT, 0, acquiring)
  cluster_arm_sequencer(cluster, QRM_SLOT, 0)
  armed <- cluster_sequencer_status(cluster, QRM_SLOT, 0)
  cluster_start_sequencer(cluster, QRM_SLOT, 0)
  stopped <- cluster_wait_for_sequencer(cluster, QRM_SLOT, 0)
  acquisitions <- cluster_acquisitions(cluster, QRM_SLOT, 0)
  cluster_stop_sequencer(cluster, QRM_SLOT, 0)
  cluster_check_error_queue(cluster)

  stopifnot(armed$state == "armed", armed$status == "okay")
  stopifnot(stopped$state == "stopped", stopped$status == "okay", length(stopped$err_flags) == 0)
  stopifnot(identical(sort(names(acquisitions)), c("averaged", "single")))
  bins <- acquisitions$averaged$bins
  stopifnot(length(bins$path0) == BIN_COUNT, length(bins$threshold) == BIN_COUNT, all(bins$avg_cnt == 1))
  stopifnot(is.nan(acquisitions$single$bins$path0[[1]]), acquisitions$single$index == 1)
}))

make_constant <- function(value, length, index) waveform(rep(value, length), index = index)

# The numbers are those of the Python wrapper: a waveform, a weight or a path in the place of another changes them.
test("each path plays its waveform and is weighed by its weight", {
  sequence <- q1_sequence(
    "set_mrk 15\nplay 0, 1, 4\nacquire_weighed 0, 0, 0, 1, 1000\nstop",
    waveforms = list(i = make_constant(0.5, 1200, 0), q = make_constant(0.25, 1200, 1)),
    weights = list(first = make_constant(1, 600, 0), second = make_constant(0.5, 600, 1)),
    acquisitions = list(m = acquisition_spec(1, index = 0))
  )
  twin <- start_two_qubits(seed = 7)
  cluster <- cluster_connect(twin$cluster_address)

  cluster_upload_sequence(cluster, QRM_SLOT, 0, sequence)
  cluster_arm_sequencer(cluster, QRM_SLOT, 0)
  cluster_start_sequencer(cluster, QRM_SLOT, 0)
  cluster_wait_for_sequencer(cluster, QRM_SLOT, 0)
  bins <- cluster_acquisitions(cluster, QRM_SLOT, 0)$m$bins
  close(cluster)
  close(twin)

  stopifnot(abs(bins$path0[[1]] - 25.323410034179688) < 1e-4)
  stopifnot(abs(bins$path1[[1]] - 6.4148454666137695) < 1e-4)
})

test("a sequence file is read and run", with_cluster(function(cluster) {
  sequence <- read_sequence("../../../crates/interface/rust/examples/data/sequence.json")
  cluster_upload_sequence(cluster, QRM_SLOT, 0, sequence)
  cluster_arm_sequencer(cluster, QRM_SLOT, 0)
  cluster_start_sequencer(cluster, QRM_SLOT, 0)

  stopifnot(cluster_wait_for_sequencer(cluster, QRM_SLOT, 0)$state == "stopped")
  stopifnot(length(cluster_acquisitions(cluster, QRM_SLOT, 0)) > 0)
}))

test("a misspelled key of a sequence file is refused", {
  error <- get_error(parse_sequence('{"program": "stop", "weigths": {}}'))
  stopifnot(is_control_error(error, "invalid_input"), grepl("weigths", conditionMessage(error)))
})

test("a value of a configuration is written as JSON has it", {
  old <- options(OutDec = ",")
  written <- qrace.control:::write_json(list(0.5, NULL, TRUE))
  options(old)

  stopifnot(identical(written, "[0.5,null,true]"))
  get_error(qrace.control:::write_json(NA))
  get_error(qrace.control:::write_json(Inf))
})

test("every sequencer is started and stopped and a scope kept", with_cluster(function(cluster) {
  cluster_upload_sequence(cluster, QRM_SLOT, 0, acquiring)
  cluster_arm_sequencer(cluster, QRM_SLOT, 0)
  cluster_start_all_sequencers(cluster)
  cluster_wait_for_sequencer(cluster, QRM_SLOT, 0)
  cluster_store_scope_acquisition(cluster, QRM_SLOT, 0, "single")
  stored <- cluster_acquisitions(cluster, QRM_SLOT, 0)
  cluster_delete_acquisition_data(cluster, QRM_SLOT, 0)
  deleted <- cluster_acquisitions(cluster, QRM_SLOT, 0)
  cluster_arm_sequencer(cluster, QRM_SLOT, 0)
  cluster_stop_all_sequencers(cluster)

  stopifnot(length(stored$single$scope$path0$data) == 16384)
  stopifnot(all(deleted$averaged$bins$avg_cnt == 0))
  stopifnot(cluster_sequencer_status(cluster, QRM_SLOT, 0)$state == "stopped")
}))

test("a sequence needs only a program, which has to assemble", with_cluster(function(cluster) {
  cluster_upload_sequence(cluster, QCM_SLOT, 0, q1_sequence("wait 100\nstop"))
  error <- get_error(cluster_upload_sequence(cluster, QCM_SLOT, 0, q1_sequence("fly R0\nstop")))
  stopifnot(is_control_error(error, "instrument"))
}))

test("a sequencer configuration is updated in part", with_cluster(function(cluster) {
  cluster_update_sequencer_config(
    cluster, QCM_SLOT, 0,
    list("/seq_proc/sync_en" = TRUE, "/awg/0/nco/freq_hz" = 50e6)
  )
  after <- cluster_sequencer_config(cluster, QCM_SLOT, 0)

  stopifnot(grepl('"sync_en": *true', after), grepl('"freq_hz": *50000000', after))
  error <- get_error(cluster_update_sequencer_config(cluster, QCM_SLOT, 0, list("/awg/0/nco/x" = 1)))
  stopifnot(inherits(error, "control_error"))
  get_error(cluster_update_sequencer_config(cluster, QCM_SLOT, 0, list(1, 2)))
}))

test("channel maps are set and read back", with_cluster(function(cluster) {
  cluster_set_channel_map(cluster, QCM_SLOT, 0, 0, 1)
  map <- cluster_channel_map(cluster, QCM_SLOT, 0)
  stopifnot(map$path0 == 0, map$path1 == 1)
  cluster_set_channel_map(cluster, QCM_SLOT, 0, numeric(), numeric())
  stopifnot(length(cluster_channel_map(cluster, QCM_SLOT, 0)$path0) == 0)
  cluster_set_acquisition_channel_map(cluster, QRM_SLOT, 0, 0, 1)
  map <- cluster_acquisition_channel_map(cluster, QRM_SLOT, 0)
  stopifnot(map$path0 == 0, map$path1 == 1)
}))

test("settings of the modules are set and read back", with_cluster(function(cluster) {
  cluster_set_module_parameter(cluster, QCM_SLOT, "dac_offset", 1, 0.25)
  cluster_update_scope_config(cluster, QRM_SLOT, list())
  cluster_set_reference_source(cluster, FALSE)

  stopifnot(abs(cluster_module_parameter(cluster, QCM_SLOT, "dac_offset", 1) - 0.25) < 1e-3)
  stopifnot(startsWith(cluster_scope_config(cluster, QRM_SLOT), "{"))
  get_error(cluster_module_parameter(cluster, QCM_SLOT, "gain", 0))
}))

test("the channels of a timetag module are set and read", with_cluster(function(cluster) {
  cluster_update_io_channel_config(cluster, 6, 0, list(out_mode = "high"))

  stopifnot(grepl('"out_mode": *"high"', cluster_io_channel_config(cluster, 6, 0)))
  cluster_io_channel_scope_data(cluster, 6, 0)
}, "--module", "6=qtm"))
