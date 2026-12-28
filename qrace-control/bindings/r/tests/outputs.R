# This code is part of rfqontrol.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.

# The outputs of a program and the bits of a register, as the tests of the Python package.

library(rfqontrol)
source("utils/checks.R")
source("utils/two_qubits.R")

program <- '
  include "stdgates.inc";
  qubit q;
  reset q;
  x q;
  bit c;
  c = measure q;
  output int[8] sign; sign = 1 - 2 * int(c);
  output float half; half = 0.5 * float(int(c));
  output array[uint, 2] pair; pair[0] = int(c); pair[1] = 2;
  output bit copy; copy = c;
'

make_bits <- function(bits) {
  acquisition_result("thresholded_iq_integration", "append", length(bits), "thresholded", bits)
}

test("the outputs are worked out from the bits of each shot", {
  results <- run_on_twin(program, 5)
  bits <- results$c$values

  outputs <- compute_outputs(program, results, 5)

  stopifnot(outputs$sign$kind == "int", outputs$sign$width == 8, length(outputs$sign$shape) == 0)
  stopifnot(all(outputs$sign$values == 1 - 2 * bits), all(outputs$half$values == 0.5 * bits))
  stopifnot(outputs$pair$shape == 2, all(outputs$pair$values == as.vector(rbind(bits, 2))))
  stopifnot(identical(outputs$copy$values, bits == 1))
  stopifnot(is_rfqontrol_error(get_error(compute_outputs(program, list(), 5)), "invalid_input"))
})

test("the bits of a register are joined into a number a shot", {
  results <- list("c[0]" = make_bits(c(1, 0, 1)), "c[1]" = make_bits(c(0, 0, 1)))

  stopifnot(all(join_bits(results, "c") == c(1, 0, 3)))
  stopifnot(inherits(get_error(join_bits(results, "d")), "rfqontrol_error"))
  get_error(join_bits(list(c = list()), "c"))
})
