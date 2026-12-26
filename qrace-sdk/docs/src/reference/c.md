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
- **The result is the last argument**: a pointer to where it is written. On a failure, a text is set to null.
- **Free what the library gives.** A `char **` output is yours to free with `alq_free_string`, which accepts
  null.
- **Null is an error, not a crash**, and so is text that is not UTF-8: both give `ALQ_INVALID_INPUT`. Text ends
  with a zero byte.
- **No panic leaves the library.** A fault of its own is `ALQ_INTERNAL_ERROR`.

## Functions

| Function | Does |
| --- | --- |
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
| `ALQ_INVALID_INPUT` | 6 | A value cannot be used: a program that is not OpenQASM 3, or a null pointer. |
| `ALQ_INTERNAL_ERROR` | 7 | A fault in alqontrol itself. |

The values are those of rfqontrol's `RfqStatus`, which has more of them: alqontrol has no instrument to fail.
