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

# The cases every wrapper passes: what each gives is what Rust gives.

library(qrace)
source("utils/checks.R")
source("utils/json.R")

# `$` takes the start of a name for the name, as `qasm` for `qasm_file`: where it does, a test stops.
options(warnPartialMatchDollar = TRUE, warn = 2)

FOLDER <- "../../cases"

# The fields each part of a case may have, by where it is, so that nothing of a case is left out: see
# crates/interface/c/tests/cases/case.rs.
CALL_FIELDS <- c("method", "params", "qubits", "clbits", "unit", "size", "name")
KNOWN_FIELDS <- list(
  case = c(
    "name", "circuit", "qasm", "qasm_file", "algorithm", "search", "is_formatted", "is_converted", "calls",
    "calls_on_copy", "combinations", "values", "drawings", "run", "fit", "measured", "counts", "histogram",
    "has_state", "has_expectation_value", "has_gradient", "observable"
  ),
  circuit = c("qubits", "clbits"),
  algorithm = c(
    "name", "num_qubits", "unitary", "marked_states", "oracle", "state_preparation", "entanglement", "reps",
    "cost_operator", "amplitudes"
  ),
  search = c("num_solutions", "num_qubits"),
  calls = CALL_FIELDS,
  calls_on_copy = CALL_FIELDS,
  combinations = c("method", "qasm", "qubits", "clbits", "num_ctrl_qubits", "exponent"),
  drawings = c("output", "fold", "width", "scale", "theme"),
  run = c("shots", "seed", "max_qubits", "noise"),
  noise = c(
    "bit_flip", "phase_flip", "depolarizing", "depolarizing_two_qubit", "readout_0_as_1", "readout_1_as_0",
    "relaxation"
  ),
  relaxation = c("t1", "t2", "gate_seconds"),
  fit = c(
    "num_qubits", "coupling_map", "basis_gates", "device_config", "optimization_level", "initial_layout",
    "should_reset_qubits"
  ),
  histogram = c("scale", "theme", "should_show_probabilities")
)

find_unknown_fields <- function(value, part = "case") {
  if (!is.list(value) || part %in% c("values", "measured")) {
    return(character())
  }
  if (is.null(names(value))) {
    return(unlist(lapply(value, find_unknown_fields, part)))
  }
  unknown <- setdiff(names(value), KNOWN_FIELDS[[part]])
  c(unknown, unlist(Map(find_unknown_fields, value, names(value))))
}

# The numbers of an array of JSON.
get_numbers <- function(array) {
  as.numeric(unlist(array))
}

get_texts <- function(array) {
  as.character(unlist(array))
}

# Numbers as JSON has them, and those with names as an array of pairs, in the order of the names.
describe_numbers <- function(numbers) {
  as.list(unname(numbers))
}

describe_pairs <- function(numbers) {
  names <- names(numbers)
  lapply(order(names, method = "radix"), function(place) list(names[[place]], numbers[[place]]))
}

describe_in_order <- function(numbers) {
  unname(Map(list, names(numbers), numbers, USE.NAMES = FALSE))
}

get_outcome_or_error <- function(case) {
  tryCatch(get_outcome(case), qrace_error = function(error) list(error = describe_error(error)))
}

describe_error <- function(error) {
  or_zero <- function(number) if (is.null(number)) 0 else number
  list(
    kind = gsub("_", " ", error$kind),
    message = conditionMessage(error),
    line = or_zero(error$line),
    column = or_zero(error$column)
  )
}

# All that is known of a case, by name.
get_outcome <- function(case) {
  if (!is.null(case$counts)) {
    counts <- vapply(case$counts, function(pair) pair[[2]], numeric(1))
    names(counts) <- vapply(case$counts, function(pair) pair[[1]], character(1))
    return(describe_counts(counts, case))
  }
  outcome <- list()
  if (isTRUE(case$is_formatted)) {
    outcome$formatted <- format_qasm(case$qasm)
  }
  if (isTRUE(case$is_converted)) {
    outcome$converted <- convert_qasm2(case$qasm)
  }
  if (!is.null(case$search)) {
    outcome$optimal_num_iterations <- optimal_num_iterations(case$search$num_solutions, case$search$num_qubits)
  }
  unassigned <- start_circuit(case)
  make_calls(unassigned, case[["calls"]])
  outcome <- c(outcome, describe_unassigned(unassigned, case))
  if (isTRUE(case$has_gradient)) {
    gradient <- get_gradient(unassigned, case$values, get_observable(case$observable))
    outcome$gradient <- describe_numbers(gradient)
  }
  c(outcome, describe_assigned(unassigned$assign_parameters(case$values), case))
}

# What is asked of the circuit before its parameters have values.
describe_unassigned <- function(circuit, case) {
  outcome <- list(
    num_qubits = circuit$num_qubits,
    num_clbits = circuit$num_clbits,
    qregs = describe_in_order(circuit$qregs),
    cregs = describe_in_order(circuit$cregs),
    parameters = as.list(circuit$parameters)
  )
  if (!is.null(case$calls_on_copy)) {
    copy <- circuit$copy()
    make_calls(copy, case$calls_on_copy)
    outcome$qasm_of_copy <- copy$to_qasm()
  }
  if (!is.null(case$combinations)) {
    outcome$combinations <- lapply(case$combinations, function(step) combine(circuit, step)$to_qasm())
  }
  # After the calls on the copy, which leave the circuit as it is.
  outcome$qasm <- circuit$to_qasm()
  outcome
}

# What is asked of the circuit once its parameters have values.
describe_assigned <- function(circuit, case) {
  outcome <- c(
    list(
      text = circuit$draw(),
      svg = circuit$draw("svg"),
      latex = circuit$draw("latex"),
      drawings = lapply(case$drawings, function(drawing) do.call(circuit$draw, drawing))
    ),
    describe_size(circuit)
  )
  if (!is.null(case$run)) {
    outcome <- c(outcome, describe_run(circuit, case))
  }
  if (isTRUE(case$has_state)) {
    outcome <- c(outcome, describe_state(circuit, case))
  }
  if (isTRUE(case$has_expectation_value)) {
    outcome$expectation_value <- get_expectation_value(circuit, get_observable(case$observable))
  }
  if (!is.null(case$measured)) {
    outcome$counts_of_shots <- describe_pairs(get_counts_of_shots(circuit, lapply(case$measured, get_numbers)))
  }
  if (!is.null(case$fit)) {
    outcome$fitted <- describe_fit(circuit, case)
  }
  outcome
}

describe_size <- function(circuit) {
  list(depth = circuit$depth(), size = circuit$size(), count_ops = describe_pairs(circuit$count_ops()))
}

describe_run <- function(circuit, case) {
  options <- case$run
  if (!is.null(options$noise)) {
    options$noise <- do.call(noise_model, options$noise)
  }
  result <- do.call(simulate, c(list(circuit), options))
  c(describe_counts(result$counts, case), list(shots = result$shots, seed = result$seed))
}

describe_counts <- function(counts, case) {
  outcome <- list(
    counts = describe_pairs(counts),
    histogram = do.call(draw_histogram_svg, c(list(counts), case$histogram))
  )
  if (!is.null(case$observable)) {
    observable <- get_observable(case$observable)
    outcome <- c(outcome, describe_observable(observable))
    outcome$expectation_value_of_counts <- get_expectation_value_of_counts(counts, observable)
  }
  outcome
}

describe_state <- function(circuit, case) {
  state <- get_statevector(circuit)
  outcome <- list(
    amplitudes = lapply(state$amplitudes(), function(amplitude) list(Re(amplitude), Im(amplitude))),
    probabilities = describe_numbers(state$probabilities()),
    probabilities_dict = describe_pairs(state$probabilities_dict())
  )
  if (!is.null(case$observable)) {
    observable <- get_observable(case$observable)
    outcome <- c(outcome, describe_observable(observable))
    outcome$expectation_value_of_state <- state$expectation_value(observable)
  }
  outcome
}

describe_observable <- function(observable) {
  list(observable = describe_in_order(observable$to_list()), num_qubits_of_observable = observable$num_qubits)
}

# What a circuit is once it is fitted. Its program is not in it: the last digits of its angles differ between
# processors.
describe_fit <- function(circuit, case) {
  device <- get_target(case$fit)
  options <- case$fit[names(case$fit) %in% c("optimization_level", "should_reset_qubits")]
  if (!is.null(case$fit$initial_layout)) {
    options$initial_layout <- get_numbers(case$fit$initial_layout)
  }
  fitted <- do.call(transpile, c(list(circuit, device), options))
  outcome <- c(
    list(
      qubits = describe_numbers(device$qubits),
      coupling_map = lapply(device$coupling_map, describe_numbers),
      initial_layout = describe_numbers(fitted$initial_layout),
      final_layout = describe_numbers(fitted$final_layout)
    ),
    describe_size(fitted$circuit)
  )
  if (is.null(case$run)) outcome else c(outcome, describe_run(fitted$circuit, case))
}

start_circuit <- function(case) {
  if (!is.null(case[["qasm"]])) {
    quantum_circuit_from_qasm(case[["qasm"]])
  } else if (!is.null(case$qasm_file)) {
    quantum_circuit_from_qasm_file(file.path(FOLDER, case$qasm_file))
  } else if (!is.null(case$algorithm)) {
    make_algorithm(case$algorithm)
  } else {
    do.call(quantum_circuit, unname(case$circuit[c("qubits", "clbits")]))
  }
}

make_algorithm <- function(algorithm) {
  size <- algorithm$num_qubits
  ansatz <- algorithm[names(algorithm) %in% c("entanglement", "reps")]
  switch(
    algorithm$name,
    qft = qft(size),
    phase_estimation = phase_estimation(size, quantum_circuit_from_qasm(algorithm$unitary)),
    grover_oracle = grover_oracle(get_texts(algorithm$marked_states)),
    grover_operator = make_search_step(algorithm),
    real_amplitudes = do.call(real_amplitudes, c(list(size), ansatz)),
    efficient_su2 = do.call(efficient_su2, c(list(size), ansatz)),
    qaoa_ansatz = do.call(qaoa_ansatz, c(list(get_observable(algorithm$cost_operator)), ansatz)),
    adder = adder(size),
    multiplier = multiplier(size),
    prepare_state = prepare_state(get_amplitudes(algorithm$amplitudes)),
    stop("there is no algorithm ", algorithm$name)
  )
}

make_search_step <- function(algorithm) {
  oracle <- quantum_circuit_from_qasm(algorithm$oracle)
  if (is.null(algorithm$state_preparation)) {
    return(grover_operator(oracle))
  }
  grover_operator(oracle, quantum_circuit_from_qasm(algorithm$state_preparation))
}

get_amplitudes <- function(pairs) {
  parts <- get_numbers(pairs)
  complex(real = parts[c(TRUE, FALSE)], imaginary = parts[c(FALSE, TRUE)])
}

make_calls <- function(circuit, calls) {
  for (call in calls) {
    make_call(circuit, call)
  }
}

make_call <- function(circuit, call) {
  qubits <- get_numbers(call$qubits)
  params <- get_numbers(call$params)
  switch(
    call$method,
    add_quantum_register = circuit$add_quantum_register(call$size, call$name),
    add_classical_register = circuit$add_classical_register(call$size, call$name),
    append = circuit$append(call$name, params, qubits),
    barrier = circuit$barrier(qubits),
    delay = circuit$delay(params, qubits, call$unit),
    measure = circuit$measure(qubits, get_numbers(call$clbits)),
    measure_all = circuit$measure_all(),
    # A gate, whose method takes its angles and then its qubits.
    do.call(do.call(`$`, list(circuit, call$method)), as.list(c(params, qubits)))
  )
}

combine <- function(circuit, step) {
  switch(
    step$method,
    compose = circuit$compose(
      quantum_circuit_from_qasm(step$qasm), get_numbers(step$qubits), get_numbers(step$clbits)
    ),
    inverse = circuit$inverse(),
    control = circuit$control(step$num_ctrl_qubits),
    power = circuit$power(step$exponent),
    stop("there is no combination ", step$method)
  )
}

get_observable <- function(terms) {
  coefficients <- vapply(terms, function(term) term[[2]], numeric(1))
  names(coefficients) <- vapply(terms, function(term) term[[1]], character(1))
  sparse_pauli_op(coefficients)
}

get_target <- function(fit) {
  if (!is.null(fit$device_config)) {
    file <- file.path(FOLDER, fit$device_config)
    return(target_from_device_config(paste(readLines(file), collapse = "\n")))
  }
  target(fit$num_qubits, lapply(fit$coupling_map, get_numbers), get_texts(fit$basis_gates))
}

cases <- read_json(file.path(FOLDER, "cases.json"))
expected <- read_json(file.path(FOLDER, "expected.json"))

test("Every expectation belongs to a case", {
  case_names <- vapply(cases, function(case) case$name, character(1))
  stopifnot(identical(sort(names(expected)), sort(case_names)))
})

for (case in cases) {
  test(case$name, {
    stopifnot(length(find_unknown_fields(case)) == 0)
    difference <- find_difference(expected[[case$name]], get_outcome_or_error(case))
    if (!is.null(difference)) {
      stop(difference)
    }
  })
}
