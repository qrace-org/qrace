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

# What a circuit has after `$` that is no method.
circuit_fields <- list(
  num_qubits = function(self) qrace_quantum_circuit_num_qubits(self[["handle"]]),
  num_clbits = function(self) qrace_quantum_circuit_num_clbits(self[["handle"]]),
  qregs = function(self) {
    handle <- self[["handle"]]
    count <- qrace_quantum_circuit_get_qreg_count(handle)
    read_registers(count, function(index) qrace_quantum_circuit_get_qreg(handle, index))
  },
  cregs = function(self) {
    handle <- self[["handle"]]
    count <- qrace_quantum_circuit_get_creg_count(handle)
    read_registers(count, function(index) qrace_quantum_circuit_get_creg(handle, index))
  },
  parameters = function(self) {
    handle <- self[["handle"]]
    count <- qrace_quantum_circuit_get_parameter_count(handle)
    as.character(read_each(count, function(index) qrace_quantum_circuit_get_parameter(handle, index)))
  }
)

# The methods of a circuit. One that adds to it gives it back, so that calls can follow one another.
circuit_methods <- list(
  h = function(self, qubit) add_gate(self, "h", numeric(), join(qubit)),
  x = function(self, qubit) add_gate(self, "x", numeric(), join(qubit)),
  y = function(self, qubit) add_gate(self, "y", numeric(), join(qubit)),
  z = function(self, qubit) add_gate(self, "z", numeric(), join(qubit)),
  s = function(self, qubit) add_gate(self, "s", numeric(), join(qubit)),
  sdg = function(self, qubit) add_gate(self, "sdg", numeric(), join(qubit)),
  t = function(self, qubit) add_gate(self, "t", numeric(), join(qubit)),
  tdg = function(self, qubit) add_gate(self, "tdg", numeric(), join(qubit)),
  sx = function(self, qubit) add_gate(self, "sx", numeric(), join(qubit)),
  id = function(self, qubit) add_gate(self, "id", numeric(), join(qubit)),
  p = function(self, theta, qubit) add_gate(self, "p", join_angles(theta), join(qubit)),
  rx = function(self, theta, qubit) add_gate(self, "rx", join_angles(theta), join(qubit)),
  ry = function(self, theta, qubit) add_gate(self, "ry", join_angles(theta), join(qubit)),
  rz = function(self, phi, qubit) add_gate(self, "rz", join_angles(phi), join(qubit)),
  u = function(self, theta, phi, lam, qubit) add_gate(self, "U", join_angles(theta, phi, lam), join(qubit)),
  cx = function(self, control, target) add_gate(self, "cx", numeric(), join(control, target)),
  cy = function(self, control, target) add_gate(self, "cy", numeric(), join(control, target)),
  cz = function(self, control, target) add_gate(self, "cz", numeric(), join(control, target)),
  ch = function(self, control, target) add_gate(self, "ch", numeric(), join(control, target)),
  cp = function(self, theta, control, target) add_gate(self, "cp", join_angles(theta), join(control, target)),
  crx = function(self, theta, control, target) add_gate(self, "crx", join_angles(theta), join(control, target)),
  cry = function(self, theta, control, target) add_gate(self, "cry", join_angles(theta), join(control, target)),
  crz = function(self, theta, control, target) add_gate(self, "crz", join_angles(theta), join(control, target)),
  cu = function(self, theta, phi, lam, gamma, control, target) {
    add_gate(self, "cu", join_angles(theta, phi, lam, gamma), join(control, target))
  },
  swap = function(self, qubit1, qubit2) add_gate(self, "swap", numeric(), join(qubit1, qubit2)),
  ccx = function(self, control1, control2, target) add_gate(self, "ccx", numeric(), join(control1, control2, target)),
  cswap = function(self, control, target1, target2) add_gate(self, "cswap", numeric(), join(control, target1, target2)),
  append = function(self, name, params, qubits) add_gate(self, name, params, qubits),
  measure = function(self, qubits, clbits) {
    measure_each(self, qubits, clbits)
    invisible(self)
  },
  measure_all = function(self) {
    qrace_quantum_circuit_measure_all(self[["handle"]])
    invisible(self)
  },
  reset = function(self, qubit) {
    qrace_quantum_circuit_reset(self[["handle"]], qubit)
    invisible(self)
  },
  barrier = function(self, ...) {
    qubits <- list(...)
    # `NULL` alone is an empty vector, which `c()` makes. Beside a qubit it is one that is missing.
    is_empty <- length(qubits) == 1 && is.null(qubits[[1]])
    if (!is_empty && !all(vapply(qubits, is_plain, logical(1)))) {
      stop("`qubits` must be numbers", call. = FALSE)
    }
    qrace_quantum_circuit_barrier(self[["handle"]], as.numeric(unlist(qubits)))
    invisible(self)
  },
  delay = function(self, duration, qubits, unit) {
    qrace_quantum_circuit_delay(self[["handle"]], duration, qubits, unit)
    invisible(self)
  },
  add_quantum_register = function(self, size, name) {
    qrace_quantum_circuit_add_quantum_register(self[["handle"]], size, name)
    invisible(self)
  },
  add_classical_register = function(self, size, name) {
    qrace_quantum_circuit_add_classical_register(self[["handle"]], size, name)
    invisible(self)
  },
  assign_parameters = function(self, values) {
    values <- split_values(values, "values")
    new_circuit(qrace_quantum_circuit_assign_parameters(self[["handle"]], values$names, values$values))
  },
  compose = function(self, other, qubits = numeric(), clbits = numeric()) {
    other <- get_handle(other, "quantum_circuit", "other")
    new_circuit(qrace_quantum_circuit_compose(self[["handle"]], other, qubits, clbits))
  },
  inverse = function(self) new_circuit(qrace_quantum_circuit_inverse(self[["handle"]])),
  control = function(self, num_ctrl_qubits = 1) {
    new_circuit(qrace_quantum_circuit_control(self[["handle"]], num_ctrl_qubits))
  },
  power = function(self, exponent) new_circuit(qrace_quantum_circuit_power(self[["handle"]], exponent)),
  copy = function(self) new_circuit(qrace_quantum_circuit_copy(self[["handle"]])),
  depth = function(self) qrace_quantum_circuit_depth(self[["handle"]]),
  size = function(self) qrace_quantum_circuit_size(self[["handle"]]),
  count_ops = function(self) read_counts(qrace_quantum_circuit_count_ops(self[["handle"]])),
  instructions = function(self) read_instructions(qrace_quantum_circuit_get_instructions(self[["handle"]])),
  to_qasm = function(self) qrace_quantum_circuit_to_qasm(self[["handle"]]),
  draw = function(self, output = "text", fold = NULL, width = NULL, scale = NULL, theme = NULL) {
    draw_circuit(self[["handle"]], output, fold, width, scale, theme)
  }
)

quantum_circuit <- function(num_qubits = 0, num_clbits = 0) {
  new_circuit(qrace_quantum_circuit_new(num_qubits, num_clbits))
}

quantum_circuit_from_qasm <- function(text) {
  new_circuit(qrace_quantum_circuit_from_qasm(text))
}

quantum_circuit_from_qasm_file <- function(file) {
  new_circuit(qrace_quantum_circuit_from_qasm_file(path.expand(file)))
}

print.qrace_quantum_circuit <- function(x, ...) {
  cat(x$draw(), "\n", sep = "")
  invisible(x)
}

# Draws a circuit for a Jupyter notebook. Its kernel for R shows what `repr_svg` of the package repr gives.
repr_svg.qrace_quantum_circuit <- function(obj, ...) {
  obj$draw("svg")
}

new_circuit <- function(handle) {
  new_object("quantum_circuit", handle, circuit_fields, circuit_methods)
}

# Applies a gate, and gives the circuit back.
add_gate <- function(circuit, name, params, qubits) {
  if (any(vapply(params, is.character, logical(1)))) {
    qrace_quantum_circuit_append_expressions(circuit[["handle"]], name, write_angles(params), qubits)
  } else {
    qrace_quantum_circuit_append(circuit[["handle"]], name, params, qubits)
  }
  invisible(circuit)
}

# Measures each qubit into the bit at its place. If one cannot be measured, none is.
measure_each <- function(circuit, qubits, clbits) {
  if (length(qubits) != length(clbits)) {
    message <- paste0("invalid input: ", length(qubits), " qubits cannot be measured into ", length(clbits), " bits")
    stop(qrace_error("invalid_input", message))
  }
  replaced <- circuit[["handle"]]
  if (length(qubits) == 1) {
    qrace_quantum_circuit_measure(replaced, qubits, clbits)
    return()
  }
  refuse_class(qubits, "qubits")
  refuse_class(clbits, "clbits")
  measured <- qrace_quantum_circuit_copy(replaced)
  for (place in seq_along(qubits)) {
    qrace_quantum_circuit_measure(measured, qubits[[place]], clbits[[place]])
  }
  circuit[["handle"]] <- measured
  # R does not see how much memory it holds, and might be long in freeing it.
  qrace_quantum_circuit_free(replaced)
}

# The size of each register, by its name.
read_registers <- function(count, get) {
  registers <- read_each(count, get)
  sizes <- vapply(registers, function(register) register$size, numeric(1))
  names(sizes) <- vapply(registers, function(register) register$name, character(1))
  sizes
}

# Copies instructions out of the library: a list for each, with what an `if_else` is decided by and does if it is one.
read_instructions <- function(handle) {
  # R makes an argument where it is first used. If it cannot be made, there is nothing to free.
  force(handle)
  on.exit(qrace_instructions_free(handle))
  read_each(qrace_instructions_get_count(handle), function(index) {
    instruction <- list(
      name = qrace_instructions_get_name(handle, index),
      params = qrace_instructions_get_params(handle, index),
      qubits = qrace_instructions_get_qubits(handle, index),
      clbits = qrace_instructions_get_clbits(handle, index)
    )
    clbits <- qrace_instructions_get_condition_clbits(handle, index)
    if (length(clbits) > 0) {
      instruction$condition <- list(clbits = clbits, values = qrace_instructions_get_condition_values(handle, index))
      instruction$if_block <- read_instructions(qrace_instructions_get_if_block(handle, index))
      instruction$else_block <- read_instructions(qrace_instructions_get_else_block(handle, index))
    }
    instruction
  })
}
