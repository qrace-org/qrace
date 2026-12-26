# Wrapper generator

`rfqontrol-bindgen` writes the low layer of a wrapper in another language from the Rust source of a
C ABI. A C ABI here has some 180 functions, and each language needs every one declared, called,
checked and freed after. Written by hand, that is the same code a dozen times; generated, it is
written once per language.

It works in two stages:

1. **From source to `abi.json`.** It reads a crate's `extern "C"` functions and the types they use,
   says what each parameter and field is, and writes that beside the crate's `Cargo.toml`.
2. **From `abi.json` to a language.** It writes the files of a language's low layer. This stage
   reads `abi.json` only, never Rust.

It is a tool of this repository, in `crates/tools/bindgen`, and no part of the library. Any library
whose C ABI keeps to the conventions [below](#what-it-infers) can use it: it takes the crate's
folder and the prefix of its functions, and knows nothing else of rfqontrol.

```sh
cargo run -p rfqontrol-bindgen -- abi crates/interface/c --prefix rfq_
cargo run -p rfqontrol-bindgen -- abi crates/twin/c --prefix rfq_twin_
```

## What it reads

- **Every `.rs` file under the crate's `src`**, in any folder and module, so that moving a function
  changes nothing. Modules under `#[cfg(test)]` are skipped.
- **Functions** that are `extern "C"` and `#[unsafe(no_mangle)]`.
- **Public structs.** One with `#[repr(C)]` is a struct C reads the fields of. Any other is only
  ever pointed to: a handle.
- **Public enums** with `#[repr(C)]`, `#[repr(i32)]` or `#[repr(u32)]`, and the value of each
  variant.
- **Public constants** that are whole numbers: the size of an array may be one.
- **Doc comments**, up to their `# Safety` section. That section is what a caller in C must keep
  to, which a wrapper does for its users.
- **`Cargo.toml`**: the package, the library's name and the version, from the workspace if the
  crate takes it from there.

## What it infers

The ABI is regular, so the type and the name of a parameter or a field say what it is:

| In C | Is |
| --- | --- |
| A number, a `bool`, an enum or a `#[repr(C)]` struct | That value |
| `const char *` | Text, or null |
| A pointer to a struct that is not `#[repr(C)]` | A handle, or null |
| `const T *values` beside a `size_t` named `values_count`, `values_length`, `value_count` or `value_length` | An array of `T`, and its length |
| Any other `const T *` | A value that may be left out: null for none |
| `T values[N]` in a struct | An array in place; `N` is a number or a constant |
| `T *` among the last parameters | A result the function writes |
| `Handle **` | A handle the function gives, which the caller frees |
| `char **` | Text the function gives away, which the caller frees with `<prefix>free_string` |
| `const char **` | Text the function gives and the library keeps |
| `const T **values` beside a `size_t *` named as above | An array the function gives and the library keeps |

And the names and shapes of functions say what the rest is:

- **The status** is the one enum that functions return. Its variant of value 0 is success.
- **What frees a handle** is the function that takes only that handle and returns nothing:
  `rfq_schedule_free`, `rfq_qblox_close`, `rfq_twin_stop`.
- **What describes a failure** is `<prefix>last_error_message`, and `<prefix>last_error_detail`,
  `_line` and `_column` if the ABI has them.
- **Which way a struct crosses**: to the library if a function takes it, from it if a function
  writes it, and the same for a struct inside it. A struct no function reaches is left out.

## What `bindings.toml` states

What the source does not show is stated in `bindings.toml`, beside the crate's `Cargo.toml`. It
is small, and a crate that needs none has none.

```toml
long = ["rfq_qblox_*", "rfq_compile"]

[arrays]
rfq_operation_stretch_delay = { names = "count", factors = "count" }
RfqScopePath = { data = "length" }
```

| Key | States |
| --- | --- |
| `name` | What wrappers are named after, if not the library's name without its `_ffi`. |
| `long` | The functions that may take long, by name: those that talk to an instrument, parse or compile. A `*` stands for any run of characters. A wrapper for a language with an event loop runs these off it. |
| `arrays` | By function or struct, then by array: the parameter or field that is its length, where the name of the length is not the array's own with `_count` or `_length`. Several arrays may share one length. |

An entry that names nothing is an error, so the file cannot keep saying what no longer holds.

## What it refuses

The generator stops with an error that names the file, the function and the parameter, rather
than write a wrapper that may be wrong:

- A function whose name does not start with the prefix.
- A type it does not carry: a callback, a reference, a `void *`, an `f32`, a struct returned by
  value, a pointer to a pointer that is none of the above.
- A `size_t` named `count`, `length`, `…_count` or `…_length` that no array names. Without this, an
  array whose length it did not find would be passed as one value that may be left out.
- An array of texts, or an array the function gives, with no length.
- A result with a parameter that is not a result after it.
- A handle nothing frees, or two functions that could.
- A text given away with no `<prefix>free_string`, or an ABI with no `<prefix>last_error_message`.
- Functions that return two different enums.

The fix is a name that follows the convention, or an entry in `bindings.toml`.

## `abi.json`

One object, with everything sorted by name:

| Key | Holds |
| --- | --- |
| `name`, `library`, `package`, `version`, `prefix` | What wrappers are named after; the shared library, without `lib` and its extension; the Cargo package; its version; the prefix of the functions. |
| `status` | The name of the status enum. |
| `errors` | The functions that give the `message`, `detail`, `line` and `column` of the last failure; null for one the ABI lacks. |
| `free_text` | The function that frees a text given away, or null. |
| `constants`, `enums` | Each with its `name`, `docs` and `value` or `variants`. |
| `handles` | Each with its `name`, `docs` and the function that frees it, `free`. |
| `structs` | Each with `is_input` and `is_output`, and its `fields`: `name`, `docs`, `type` and `pass`. |
| `functions` | Each with its `docs`, `is_long`, what it `returns` (`status`, `nothing` or a `value`) and its `parameters` in C's order: `name`, `type` and `pass`. |

A `type` is what one value is: `bool`, `u8`, `u16`, `u32`, `i32`, `i64`, `u64`, `usize`, `f64`,
`text`, `owned_text` (text the caller frees), or an `enum`, a `struct` or a `handle` by name. A
`pass` is how the values are carried:

| `pass` | Means |
| --- | --- |
| `value` | The value itself. |
| `optional` | A pointer to the value, or null for none. |
| `array` | A pointer to as many values as the parameter or field `length` says. |
| `fixed_array` | `size` values in place; if it has a `length`, that field says how many are used. |
| `length` | How many values the arrays that name it hold. A wrapper works it out. |
| `out` | A pointer the function writes the value to. |
| `out_array`, `out_length` | Pointers the function writes an array the library keeps, and its length, to. |

A function, with its `docs` and two of its parameters left out here:

```json
{
  "name": "rfq_operation_gate",
  "is_long": false,
  "returns": "status",
  "parameters": [
    { "name": "gate", "type": "u32", "pass": "value" },
    { "name": "qubits", "type": "text", "pass": { "array": { "length": "qubit_count" } } },
    { "name": "qubit_count", "type": "usize", "pass": "length" },
    { "name": "operation", "type": { "handle": "RfqOperation" }, "pass": "out" }
  ]
}
```

## Keeping it up to date

`crates/interface/c/abi.json` and `crates/twin/c/abi.json` are checked in, and `cargo test` fails if
one is not what the generator writes from the source now. After changing a C ABI, write them
again:

```sh
RFQONTROL_UPDATE_BINDINGS=1 cargo test -p rfqontrol-bindgen --test generated
```

`rfqontrol-bindgen abi <crate> --prefix <prefix> --check` does the same check for one crate, for a
library outside this repository.
