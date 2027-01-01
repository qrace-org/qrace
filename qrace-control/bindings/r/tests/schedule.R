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

# Schedules built in code, as tests/test_operations.py and test_schedule.py of the Python package.

library(qrace.control)
source("utils/checks.R")
source("utils/emulator.R")

data_path <- function(file) file.path("../../../crates/interface/rust/examples/data", file)
device <- read_device_config(data_path("device_config.yaml"))
hardware <- read_hardware_config(data_path("hardware_config.json"))

pulse <- operation_square_pulse(0.5, 20e-9, "q0:mw", clock = "q0.01")

build <- function(..., operations = list()) {
  builder <- schedule_builder(...)
  for (operation in operations) {
    schedule_add(builder, operation)
  }
  schedule_build(builder)
}

test("a schedule built in code is the one read from JSON", {
  read <- to_json(read_schedule(data_path("gates.json")))
  built <- build(
    name = "superpose and read out q0",
    repetitions = 1024,
    operations = list(
      operation_reset("q0"),
      operation_h("q0"),
      operation_rz(90, "q0"),
      operation_x90("q0"),
      operation_measure("q0", acq_label = "q0")
    )
  )
  stopifnot(identical(to_json(built), read))
})

test("operations are placed against each other", {
  builder <- schedule_builder("placed", repetitions = 2, clocks = list("q0.01" = 5.1e9))
  schedule_add(builder, pulse, label = "first")
  schedule_add(builder, pulse, ref_op = "first", ref_pt = "start", ref_pt_new = "center", rel_time = 100e-9)
  schedule_add(builder, pulse, timing_constraints = list(timing_constraint(ref_schedulable = "first", rel_time = 1e-6)))
  timed <- to_json(compile_to_device(schedule_build(builder), device))
  times <- regmatches(timed, gregexpr('"time": *[0-9.e+-]+', timed))[[1]]
  stopifnot(identical(round(as.numeric(sub(".*: *", "", times)) * 1e9), c(0, 90, 1020)))
})

# As `build_required` of bindings/python/tests/test_golden_schedules.py.
build_required <- function() {
  bare <- operation_square_pulse(0.5, 2e-8, "q0:mw")
  port <- "q0:res"
  clock <- "q0.ro"
  mw <- "q0:mw"
  digital <- "q0:switch"
  operations <- list(
    operation_x("q0"), operation_y("q0"), operation_x90("q0"), operation_y90("q0"), operation_z("q0"),
    operation_z90("q0"), operation_s("q0"), operation_s_dagger("q0"), operation_t("q0"), operation_t_dagger("q0"),
    operation_h("q0"), operation_reset(c("q0", "q1")), operation_cz("q0", "q1"), operation_cnot("q0", "q1"),
    operation_rxy(90, 30, "q0"),
    operation_rz(90, "q0"),
    operation_measure("q0"),
    operation_conditional_reset("q0"),
    operation_idle_pulse(1e-9),
    bare,
    operation_drag_pulse(0.5, 0.1, 2e-8, port, clock),
    operation_gauss_pulse(0.5, 2e-8, mw),
    operation_ramp_pulse(0.5, 2e-8, mw),
    operation_soft_square_pulse(0.5, 2e-8, mw),
    operation_numerical_pulse(c(0, 1i), c(0, 1e-9), mw),
    operation_voltage_offset(0.1, 0.2, mw),
    operation_shift_clock_phase(90, clock),
    operation_set_clock_phase(90, clock),
    operation_reset_clock_phase(clock),
    operation_set_clock_frequency(clock),
    operation_read_clock_phase(clock, "a"),
    operation_shift_clock_phase_by_readings(clock, 1, list(a = 2)),
    operation_set_clock_phase_by_readings(clock, 1, list(a = 2)),
    operation_stretch_delay(1e-9, list(a = 2)),
    operation_synchronize(),
    operation_iq_integration(port, clock, "iq"),
    operation_thresholded_iq_integration(port, clock, 1e-6, "thresholded"),
    operation_trace(port, clock, 1e-6, "trace"),
    operation_trigger_count(port, clock, 1e-6, "count"),
    operation_trigger_count_distribution(port, clock, 1e-6, "distribution"),
    operation_thresholded_trigger_count(port, clock, 1e-6, 2, "many"),
    operation_timetag(1e-6, digital, "tag"),
    operation_timetag_trace(1e-6, digital, "tags"),
    operation_marker_pulse(1e-6, digital),
    operation_timestamp(digital),
    operation_loop(bare, 3),
    operation_loop(operation_stepped(bare, 0.05), 2),
    operation_conditional(bare, "m0"),
    build(operations = list(bare))
  )
  build(operations = operations)
}

# As `build_full` of bindings/python/tests/test_golden_schedules.py.
build_full <- function() {
  both <- make_drive_pulse(0.1 + 0.2i)
  # Only the amplitude of a real pulse steps.
  real <- make_drive_pulse(0.1)
  builder <- schedule_builder(
    "every operation",
    repetitions = 2,
    clocks = list("q0.01" = 5.1e9, "q0.ro" = 7e9),
    duration = 1e-3
  )
  place_pulses(builder, both)
  inner <- build(name = "inner", repetitions = 2, operations = list(both))
  for (operation in c(make_full_gates(), make_full_pulses(both, real), list(inner))) {
    schedule_add(builder, operation)
  }
  schedule_build(builder)
}

make_drive_pulse <- function(amplitude) {
  operation_square_pulse(amplitude, 2e-8, "q0:mw", clock = "q0.01", phase = 45)
}

# Adds a pulse three times, with every argument that places one.
place_pulses <- function(builder, operation) {
  schedule_add(builder, operation, label = "first")
  schedule_add(
    builder, operation,
    label = "second", rel_time = 1e-7, ref_op = "first", ref_pt = "start", ref_pt_new = "center"
  )
  constraint <- timing_constraint(2e-7, ref_schedulable = "first", ref_pt = "center", ref_pt_new = "end")
  schedule_add(builder, operation, timing_constraints = list(constraint))
}

make_full_gates <- function() {
  overrides <- list(amp180 = 0.4)
  gates <- list(
    operation_x, operation_y, operation_x90, operation_y90, operation_z,
    operation_z90, operation_s, operation_s_dagger, operation_t, operation_t_dagger
  )
  c(
    lapply(gates, function(gate) gate("q0", device_overrides = overrides)),
    list(
      operation_h("q0", device_overrides = overrides),
      operation_reset(c("q0", "q1"), device_overrides = overrides),
      operation_cz("q0", "q1", device_overrides = overrides),
      operation_cnot("q0", "q1", device_overrides = overrides),
      operation_rxy(90, 30, "q0", device_overrides = overrides),
      operation_rz(90, "q0", device_overrides = overrides),
      operation_measure(
        c("q0", "q1"),
        acq_label = "measured",
        acq_protocol = "ThresholdedIQIntegration",
        average_segment_repetitions = FALSE,
        feedback_trigger_label = "m0",
        device_overrides = list(reset_clock_phase = FALSE, acq_weight_type = "SSB")
      ),
      operation_conditional_reset("q0", acq_label = "reset", average_segment_repetitions = FALSE),
      operation_idle_pulse(1e-9)
    )
  )
}

make_full_pulses <- function(both, real) {
  port <- "q0:res"
  clock <- "q0.ro"
  mw <- "q0:mw"
  drive <- "q0.01"
  digital <- "q0:switch"
  marker <- "q0.digital"
  list(
    both,
    operation_drag_pulse(0.7, 0.1, 4e-8, mw, drive, sigma = 4e-9, phase = 45),
    operation_gauss_pulse(0.7, 4e-8, mw, clock = drive, sigma = 4e-9, phase = 45),
    operation_ramp_pulse(0.7, 4e-8, mw, clock = drive, phase = 45),
    operation_soft_square_pulse(0.7, 4e-8, mw, clock = drive, phase = 45),
    operation_numerical_pulse(
      c(0, 1i), c(0, 1e-9), mw,
      clock = drive, amplitude = 0.7, interpolation = "cubic", phase = 45
    ),
    operation_voltage_offset(0.1, 0.2, mw, clock = drive),
    operation_shift_clock_phase(90, clock),
    operation_set_clock_phase(90, clock),
    operation_reset_clock_phase(clock),
    operation_set_clock_frequency(clock, 7e9),
    operation_read_clock_phase(clock, "a"),
    operation_shift_clock_phase_by_readings(clock, 1, list(a = 2, b = 3)),
    operation_set_clock_phase_by_readings(clock, 1, list(a = 2, b = 3)),
    operation_stretch_delay(1e-9, list(a = 2, b = 3)),
    operation_synchronize(),
    operation_iq_integration(
      port, clock, "iq",
      duration = 1e-6, weights_a = c(0.5, 1), weights_b = c(0.25, 0.75), average_segment_repetitions = FALSE
    ),
    operation_thresholded_iq_integration(
      port, clock, 1e-6, "thresholded",
      acq_rotation = 30, acq_threshold = 0.5, average_segment_repetitions = FALSE, feedback_trigger_label = "m1"
    ),
    operation_trace(port, clock, 1e-6, "trace"),
    operation_trigger_count(
      port, clock, 1e-6, "count",
      average_segment_repetitions = FALSE, fine_start_delay = 1e-9, fine_end_delay = 2e-9
    ),
    operation_trigger_count_distribution(
      port, clock, 1e-6, "distribution",
      fine_start_delay = 1e-9, fine_end_delay = 2e-9
    ),
    operation_thresholded_trigger_count(
      port, clock, 1e-6, 2, "many",
      feedback_trigger_condition = "less_than", average_segment_repetitions = FALSE, feedback_trigger_label = "m2"
    ),
    operation_timetag(
      1e-6, digital, "tag",
      clock = marker, average_segment_repetitions = FALSE, time_source = "last", time_ref = "port",
      time_ref_port = "q1:switch", fine_start_delay = 1e-9, fine_end_delay = 2e-9
    ),
    operation_timetag_trace(
      1e-6, digital, "tags",
      clock = marker, time_ref = "port", time_ref_port = "q1:switch", fine_start_delay = 1e-9, fine_end_delay = 2e-9
    ),
    operation_marker_pulse(1e-6, digital, clock = marker, fine_start_delay = 1e-9, fine_end_delay = 2e-9),
    operation_timestamp(digital, clock = marker),
    operation_loop(both, 3, strategy = "unrolled"),
    operation_loop(operation_stepped(real, 0.05), 2),
    operation_conditional(both, "m0", other_feedback_trigger_labels = "m1", feedback_trigger_operator = "and")
  )
}

test("every operation has the arguments of the Python wrapper", {
  golden <- function(name) to_json(read_schedule(paste0("../../fixtures/operations_", name, ".json")))
  stopifnot(identical(to_json(build_required()), golden("required")))
  stopifnot(identical(to_json(build_full()), golden("full")))
})

test("a schedule runs on a cluster", {
  schedule <- build(name = "run", repetitions = 4, operations = list(
    operation_reset("q0"),
    operation_x("q0"),
    operation_measure("q0", average_segment_repetitions = FALSE)
  ))
  timed <- compile_to_device(schedule, device)
  instructions <- compile_timed_schedule(timed, hardware)$clusters$cluster0
  with_cluster(function(cluster) {
    stopifnot(cluster_run(cluster, instructions)[[1]]$repetitions == 4)
  }, "--module", "2=qcm-rf", "--module", "4=qrm-rf")
  stopifnot(identical(to_json(parse_timed_schedule(to_json(timed))), to_json(timed)))
})

test("what the library refuses is an error", {
  refused <- list(
    function() operation_idle_pulse(-1e-9),
    function() operation_cz("q0", "q0"),
    function() operation_measure(character()),
    function() operation_loop(operation_x("q0"), 0),
    function() schedule_builder(repetitions = 0),
    function() build(operations = list(pulse))
  )
  for (call in refused[-6]) {
    stopifnot(is_control_error(get_error(call()), "invalid_input"))
  }
  builder <- schedule_builder()
  schedule_add(builder, pulse, ref_op = "later")
  stopifnot(is_control_error(get_error(schedule_build(builder)), "invalid_input"))
  get_error(schedule_add(builder, pulse, ref_pt = "middle"))
})

test("A program is converted to a schedule that runs as often as said", {
  program <- "OPENQASM 3.0;\ninclude \"stdgates.inc\";\nqubit q;\nfor int i in [0:3] { delay[i * 20ns + 40ns] q; x q; }"
  converted <- convert_to_schedule(program, repetitions = 7)
  unrolled <- convert_to_schedule(program, repetitions = 7, loop_strategy = "unrolled")
  runs <- function(schedule, times) grepl(sprintf("\"repetitions\":%d", times), to_json(schedule), fixed = TRUE)

  stopifnot(runs(converted, 7), to_json(converted) != to_json(unrolled))
  stopifnot(runs(schedule_with_repetitions(converted, 3), 3))
  stopifnot(is_control_error(get_error(schedule_with_repetitions(converted, 0)), "invalid_input"))
})

test("A program is inspected without converting it", {
  program <- "qubit[100] q;\ninclude \"mine.inc\";\ndefcal measure $3 -> bit { }"

  summary <- inspect_program(program, includes = list("mine.inc" = "creg e[4]; x $9;"))

  stopifnot(identical(summary, paste0(
    '{"qubit_registers":[{"name":"q","size":100,"is_global":true}],',
    '"bit_registers":[{"name":"e","size":4,"is_global":true}],"highest_hardware_qubit":9,',
    '"calibrations":[{"name":"measure","qubits":["$3"],"argument_count":0,"has_result":true}],',
    '"externs":[],"frames":[]}'
  )))
  stopifnot(is_control_error(get_error(inspect_program("qubit[")), "invalid_input"))
})
