# C ABI

`alqontrol-c` builds a shared and a static library, `libalqontrol_c`, with the header
`crates/interface/c/include/alqontrol.h`. Any language that can call C can use it, and the wrappers for other
languages are generated from it.

```sh
cargo build --release -p alqontrol-c   # target/release/libalqontrol_c.{a,so,dylib}
```

```c
#include <stdio.h>
#include "alqontrol.h"

int main(void) {
    char *formatted = NULL;
    if (alq_format_qasm("qubit[2] q; h q[0]; cx q[0], q[1];", &formatted) != ALQ_OK) {
        fprintf(stderr, "%s\n", alq_last_error_message());
        return 1;
    }
    printf("%s", formatted);
    alq_free_string(formatted);
    return 0;
}
```

It is compiled against the header and linked with the library. `-rpath` tells the program where the shared
library is when it runs:

```sh
cc example.c -I crates/interface/c/include -L target/release -lalqontrol_c -Wl,-rpath,target/release -o example
```

## Rules

The rules are [rfqontrol's](https://github.com/chalmersnextlabs/rfqontrol), so that one generator of wrappers
reads both libraries.

- **Every function returns an `AlqStatus`.** `ALQ_OK` is 0. On anything else, `alq_last_error_message()` is the
  reason: the kind of the failure, its line and column if it is in a program, and what is wrong.
  `alq_last_error_kind()` is the status again, and `alq_last_error_line()` and `alq_last_error_column()` are
  where in the text of a program the failure is, from 1, or 0 if it is at no place in one.
- **The last error is the calling thread's.** Read it on the thread that made the failing call. The library
  owns the message, which is valid until that thread's next call that fails.
- **The result is the last argument**: a pointer to where it is written.
- **A circuit is a handle**: a pointer to a value the library keeps. `alq_quantum_circuit_new` and
  `alq_quantum_circuit_from_qasm` give one, and `alq_quantum_circuit_free` frees it.
- **Options are a handle too, with a function an option.** `alq_draw_options_new` gives the options a drawing
  has unless told otherwise, and `alq_draw_options_set_fold` changes one of them. A function that takes options
  takes null for the ones it has unless told otherwise. An option added later is one more function, so a
  program written before it goes on working.
- **Free what the library gives.** A handle is yours to free with the `_free` of its type, and a `char **`
  output with `alq_free_string`. Both accept null. On a failure, the output is set to null, so there is
  nothing to free.
- **An array comes with its count**: `qubits` with `qubit_count`. An array of none may be null.
- **A struct points into its handle.** The name of an `AlqRegister` is the circuit's, and valid until the
  circuit is freed.
- **Null is an error, not a crash**, and so is text that is not UTF-8: both give `ALQ_INVALID_INPUT`. Text ends
  with a zero byte.
- **One thread at a time per handle.** Different handles may be used from different threads.
- **No panic leaves the library.** A fault of its own is `ALQ_INTERNAL_ERROR`.

## Functions

| Function | Does |
| --- | --- |
| `alq_quantum_circuit_new(num_qubits, num_clbits, &circuit)` | A [circuit](./circuit.md) of qubits in a register `q` and bits in a register `c`. |
| `alq_quantum_circuit_from_qasm(qasm, &circuit)` | The circuit an OpenQASM 3 program is. All of the program is kept. |
| `alq_quantum_circuit_add_quantum_register`, `_add_classical_register` `(circuit, size, name)` | Adds qubits, or bits, under a name, numbered after the ones there are. |
| `alq_quantum_circuit_append(circuit, name, params, param_count, qubits, qubit_count)` | Applies a gate by its name, `U`, a gate of `stdgates.inc` or one the program defines, with its angles in radians, on qubits in Qiskit's order. It is what the `h`, `cx` and `rz` of a wrapper call. |
| `alq_quantum_circuit_measure(circuit, qubit, clbit)` | Measures a qubit into a bit. |
| `alq_quantum_circuit_measure_all(circuit)` | Measures every qubit into a new register of bits, `meas`, after a barrier. |
| `alq_quantum_circuit_reset(circuit, qubit)` | Puts a qubit back to 0. |
| `alq_quantum_circuit_barrier(circuit, qubits, qubit_count)` | A barrier on qubits, or on all of them if there are none. |
| `alq_quantum_circuit_num_qubits(circuit, &num_qubits)`, `alq_quantum_circuit_num_clbits(circuit, &num_clbits)` | How many qubits, and bits, the circuit has. |
| `alq_quantum_circuit_get_qreg_count(circuit, &count)`, `alq_quantum_circuit_get_qreg(circuit, index, &qreg)` | The quantum registers, in the order of their qubits, as `AlqRegister`s: a `name`, a `size`, and `is_indexed`, which is false for one declared without a size, as `qubit q;`. |
| `alq_quantum_circuit_get_creg_count(circuit, &count)`, `alq_quantum_circuit_get_creg(circuit, index, &creg)` | The classical registers, in the order of their bits. |
| `alq_quantum_circuit_to_qasm(circuit, &qasm)` | The circuit as the text of an OpenQASM 3 program. |
| `alq_quantum_circuit_free(circuit)` | Frees a circuit. |
| `alq_draw(circuit, options, &drawing)` | The circuit [drawn](./drawing.md) as text for a terminal. `options` may be null. |
| `alq_draw_options_new(&options)`, `alq_draw_options_free(options)` | The options of a drawing: lines of at most 80 characters. |
| `alq_draw_options_set_fold(options, fold)` | The most characters a line has, or -1 for lines as long as the circuit, as in Qiskit. |
| `alq_format_qasm(qasm, &formatted)` | A program written the one way the library writes OpenQASM 3. Comments are not kept. |
| `alq_version()` | The version of the library, as `2026.12.0`. The library owns the text. |
| `alq_last_error_message()` | The message of the calling thread's last failure, or an empty text. Never null. |
| `alq_last_error_kind()` | The status of that failure, or `ALQ_OK`. |
| `alq_last_error_line()`, `alq_last_error_column()` | Where in a program that failure is, or 0. |
| `alq_free_string(text)` | Frees a text the library gave. |

| Status | Value | Means |
| --- | --- | --- |
| `ALQ_OK` | 0 | The call did what it was asked. |
| `ALQ_UNSUPPORTED` | 5 | What is asked is not supported. |
| `ALQ_INVALID_INPUT` | 6 | A value cannot be used: a program that is not OpenQASM 3, a qubit the circuit lacks, or a null pointer. |
| `ALQ_INTERNAL_ERROR` | 7 | A fault in alqontrol itself. |

The values are those of rfqontrol's `RfqStatus`, which has more of them: alqontrol has no instrument to fail.
