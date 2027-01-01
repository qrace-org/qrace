# Wrapper generator

`qrace-control-bindgen` writes the low layer of a wrapper in another language from the Rust source of a
C ABI. A C ABI here has some 180 functions, and each language needs every one declared, called,
checked and freed after. Written by hand, that is the same code a dozen times; generated, it is
written once per language.

It works in two stages:

1. **From source to `abi.json`.** It reads a crate's `extern "C"` functions and the types they use,
   says what each parameter and field is, and writes that beside the crate's `Cargo.toml`.
2. **From `abi.json` to a language.** It writes the files of a language's
   [low layer](#what-it-writes-for-a-language). This stage reads `abi.json` only, never Rust.

It is a tool of this repository, in `crates/tools/bindgen`, and no part of the library. Any library
whose C ABI keeps to the conventions [below](#what-it-infers) can use it: it takes the crate's
folder and the prefix of its functions, and knows nothing else of qrace-control.

```sh
cargo run -p qrace-control-bindgen -- abi crates/interface/c --prefix qrace_control_
cargo run -p qrace-control-bindgen -- generate crates/interface/c/abi.json \
    --language csharp --output bindings/csharp/generated/qrace_control
```

The languages are `cpp`, `csharp`, `dart`, `go`, `java`, `javascript`, `python`, `r`, `ruby` and `swift`.

## What it reads

- **Every `.rs` file under the crate's `src`**, in any folder and module, so that moving a function
  changes nothing. Modules under `#[cfg(test)]` are skipped.
- **Functions** that are `extern "C"` and `#[unsafe(no_mangle)]`. One that a macro writes is not
  read: the generator reads the source as it is written.
- **The C header**, `include/<name>.h` in the crate, if it is there: only the names of the functions
  it declares, each of which must have been read. One that a macro writes is in the header, and
  would be left out of every wrapper.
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
- **What frees a handle** is the function that takes only that handle, returns nothing, and has a
  name that ends in `_free`, `_close` or `_stop`: `qrace_control_schedule_free`, `qrace_control_qblox_close`,
  `qrace_twin_stop`. The name is needed: a function that resets a handle has the same shape.
- **What describes a failure** is `<prefix>last_error_message`, and `<prefix>last_error_detail`,
  `_line` and `_column` if the ABI has them.
- **Which way a struct crosses**: to the library if a function takes it, from it if a function
  writes it, and the same for a struct inside it. A struct no function reaches is left out.

## What `bindings.toml` states

What the source does not show is stated in `bindings.toml`, beside the crate's `Cargo.toml`. It
is small, and a crate that needs none has none.

```toml
skip = ["qrace_twin_*"]
long = ["qrace_control_qblox_*", "qrace_control_compile"]

[arrays]
qrace_control_operation_stretch_delay = { names = "count", factors = "count" }
QraceControlScopePath = { data = "length" }

[values]
QraceControlAcquisitionSpec = ["index"]

[required]
qrace_control_qblox_set_channel_map = ["map"]

[free]
AbcThing = "abc_thing_release"

[memory]
AbcThing = "abc_thing_get_memory_size"

[errors]
cpp = "abc/error.hpp#abc::Error"
csharp = "Abc.AbcException"
dart = "../../errors.dart#AbcException"
go = "example.org/abc/internal/failure"
java = "abc.AbcException"
javascript = "../errors.js#AbcError"
python = "..errors#AbcError"
r = "abc_failure"
ruby = "Abc::Error"
swift = "AbcFailure"
```

| Key | States |
| --- | --- |
| `name` | What wrappers are named after, if not the library's name without its `_ffi`. |
| `header` | The notice every generated file starts with, as a comment: the licence. |
| `skip` | The functions, structs and enums that wrappers leave out, by name, where a `*` stands for any run of characters: those the library has only when built with a Cargo feature. A struct that holds one of them, and an enum that only they use, are named too; another struct that no function reaches is left out by itself. A constant is never left out. |
| `long` | The functions that may take long, by name: those that talk to an instrument, parse or compile. A `*` stands for any run of characters. A wrapper for a language with an event loop runs these off it. |
| `arrays` | By function or struct, then by array: the parameter or field that is its length, where the name of the length is not the array's own with `_count` or `_length`. Several arrays may share one length. |
| `values` | By function or struct: the parameters or fields that are one value each, though one is a pointer or a text and one beside it is named as its length. `index` above is one number that may be left out, beside `num_bins`. |
| `required` | By function: the parameters that point to one value which must be given, as the library refuses null. A layer then takes the value itself where its language has a type for one that may be left out, and not that type. `map` above is one struct, passed by a pointer as C passes a struct. |
| `free` | By handle: the function that frees it, where its name does not end in `_free`, `_close` or `_stop`. It takes only the handle and returns nothing. No ABI of ours needs it. |
| `shared` | The handles that several threads may read at the same time. A language whose layer makes the calls on a handle wait for each other does not make those on these wait. |
| `memory` | By handle: the function that says how many bytes one holds, for a handle that holds many. It takes only the handle and returns a `size_t`. The JavaScript layer tells them to the collector, which cannot see them and would let such handles pile up; no other layer uses it yet. No ABI of ours needs it. |
| `errors` | By language: the class of the wrapper that a failure is thrown as, in place of one of the layer's own. See [the error of a wrapper](#the-error-of-a-wrapper). |
| `internal` | The languages whose layer only the wrapper it is part of can use, so that nobody else builds on it: `csharp`, whose types are then `internal`, and `java`, whose classes are then [nested in one](#java) that only the wrapper's package sees. `errors` must name a class of the wrapper, as a program cannot catch an internal one. Other languages keep it in a folder or a package that says so. |

An entry that names nothing is an error, so the file cannot keep saying what no longer holds.

### The error of a wrapper

A failure is thrown as `<Prefix>Exception`, `<Prefix>Error` in JavaScript, `Error` in C++ and Go, `Failure` in Swift,
Python and Ruby or a condition of the class `<name>_failure` in R, unless `errors` names a class of the wrapper: one
that says what kind of failure it is in the wrapper's own words. The layer then has none of its own. The class
is made of five values, in this order:

| Language | Constructor |
| --- | --- |
| C++ | `(std::int32_t kind, const std::string& message, std::uint32_t line, std::uint32_t column, std::optional<std::string> detail)` |
| C# | `(<Status> kind, string message, uint line, uint column, string? detail)`, which may be `internal` |
| Dart | `(<Status> kind, String message, int line, int column, String? detail)` |
| Java | `(<Status> kind, String message, long line, long column, String detail)`, with a detail that may be null; `public`, unless the layer is `internal` |
| JavaScript | `(kind: number, message: string, line: number, column: number, detail: string \| null)` |
| Python | `(status: Status, message: str, line: int, column: int, detail: str \| None)` |

In C++, `errors` names the header, as `#include <…>` finds it, a `#` and the class. In Dart, it names the file, from
where `api.dart` is, a `#` and the class, or a function that makes what is thrown. In Python, it names the module, as
`api.py` imports from it, a `#` and the class, or a function that makes what is raised. In JavaScript, it names the
module, a `#` and the class. `index.js` loads the module with `require`, from where `index.js` is, and does not export the
class. In Swift, it names a type of the wrapper's module that makes what is thrown, which may be any `Error`, with two
static functions: `make(status: Status, message: String, line: UInt32, column: UInt32, detail: String?)`, and
`makeInvalidArgument(_ message: String)` for a value the library is not given. In R, it names a function of the
wrapper that makes the condition a call stops with, of `(status, message, line, column, detail)`. In Go, it names a
package of the wrapper with two functions that make an `error`:
`Make(status int32, message string, line, column uint32, detail *string)`, and `MakeInvalidArgument(message string)` for
a value the library is not given. The layer imports it, so it cannot import the layer.

## What it refuses

The generator stops with an error that names the file, the function and the parameter, rather
than write a wrapper that may be wrong:

- A function whose name does not start with the prefix, one exported under another name with
  `export_name`, or one that is `extern` with no `"C"`.
- A struct or an enum whose layout is not plain: `#[repr(C, packed)]`, an `align`, a field or a
  variant under a `cfg`. A wrapper has one layout, worked out for `#[repr(C)]`.
- A variant whose value does not fit an `int`, and two public types of one name.
- A type it does not carry: a callback, a reference, a `void *`, an `f32`, a struct returned by
  value, a pointer to a pointer that is none of the above, an array of handles, a handle in a
  struct.
- A pointer it would take for one value, beside an integer that counts no array and is named as
  if it did: `n`, `len`, `size`, `num`, `count`, `length`, or a name that ends in `_len`, `_size`,
  `_count` or `_length`, or starts with `num_` or `n_`. Without this, an array whose length it did
  not find would be passed as one value. `arrays` states the length, or `values` that it is one
  value.
- A pointer to `uint8_t` that nothing counts, which is a text or a buffer more often than one
  byte, until `values` lists it.
- An integer named for a text with `_length`, `_len`, `_count` or `_size`: `text_length` beside
  `text`. Text ends with a zero here and is passed with no length, so the function reads it some
  other way, until `values` lists the integer as counting something else.
- An array of texts, or an array the function gives, with no length.
- A result with a parameter that is not a result after it, and a function that both returns a
  value and writes a result: a layer returns the one or the others.
- A function named `<prefix>version`, which is what every layer names the version of the source
  it was generated from.
- A function that the C header declares and the source does not have as it is written.
- A handle nothing frees, or two functions that could. One that frees and returns a status is
  not one the layers can call when a handle is collected.
- A text given away with no `<prefix>free_string`, or an ABI with no `<prefix>last_error_message`.
- Functions that return two different enums.

Where the generator could not tell what a parameter is, the fix is a name that follows the
convention, or an entry in `bindings.toml`. Where it could, and no layer carries it, as a callback,
a packed struct or a handle in a struct, the fix is in the C ABI.

No name tells an array from one value for certain. When an ABI is first read, or a function is
added to it, read each `optional` and each `out` of a number or a struct in the new `abi.json`,
and see that the function does take, or write, one value there.

## `abi.json`

One object, with everything sorted by name:

| Key | Holds |
| --- | --- |
| `name`, `library`, `package`, `version`, `prefix` | What wrappers are named after; the shared library, without `lib` and its extension; the Cargo package; its version; the prefix of the functions. |
| `header` | The notice every generated file starts with. |
| `status` | The name of the status enum. |
| `errors` | The functions that give the `message`, `detail`, `line` and `column` of the last failure; null for one the ABI lacks. |
| `error_classes` | By language: the class of the wrapper that a failure is thrown as, or null. |
| `free_text` | The function that frees a text given away, or null. |
| `constants`, `enums` | Each with its `name`, `docs` and `value` or `variants`. |
| `handles` | Each with its `name`, `docs`, the function that frees it, `free`, and the one that says how many bytes it holds, `memory`, if it has one. |
| `structs` | Each with `is_input` and `is_output`, and its `fields`: `name`, `docs`, `type` and `pass`. |
| `functions` | Each with its `docs`, `is_long`, what it `returns` (`status`, `nothing` or a `value`) and its `parameters` in C's order: `name`, `type` and `pass`. |

A `type` is what one value is: `bool`, `u8`, `u16`, `u32`, `i32`, `i64`, `u64`, `usize`, `f64`,
`text`, `owned_text` (text the caller frees), or an `enum`, a `struct` or a `handle` by name. A
`pass` is how the values are carried:

| `pass` | Means |
| --- | --- |
| `value` | The value itself. |
| `optional` | A pointer to the value, or null for none. |
| `required` | A pointer to the value, which a parameter must be given. |
| `array` | A pointer to as many values as the parameter or field `length` says. |
| `fixed_array` | `size` values in place; if it has a `length`, that field says how many are used. |
| `length` | How many values the arrays that name it hold. A wrapper works it out. |
| `out` | A pointer the function writes the value to. |
| `out_array`, `out_length` | Pointers the function writes an array the library keeps, and its length, to. |

A function, with its `docs` and two of its parameters left out here:

```json
{
  "name": "qrace_control_operation_gate",
  "is_long": false,
  "returns": "status",
  "parameters": [
    { "name": "gate", "type": "u32", "pass": "value" },
    { "name": "qubits", "type": "text", "pass": { "array": { "length": "qubit_count" } } },
    { "name": "qubit_count", "type": "usize", "pass": "length" },
    { "name": "operation", "type": { "handle": "QraceControlOperation" }, "pass": "out" }
  ]
}
```

## What it writes for a language

A language's low layer is the whole C ABI in that language and nothing more: a function for each
function, a record for each struct, an enum for each enum, a class for each handle. It is what a
wrapper written by hand is built on, not what a user of the language is meant to call. It goes to
`bindings/<language>/generated/<name>`, a folder kept for generated files, each starting with the
`header` and a line that says it is generated.

Every language keeps the same rules:

- **A function** takes what the caller gives and returns what the function writes. Lengths are
  worked out from the arrays, so they are no parameters, and arrays that share a length must be
  as long as each other, or empty. A function with several results returns them in one record.
- **A handle** is an object that frees itself in the language's own way when nobody holds it, and can be closed early,
  in Swift by letting go of the last reference to it. Closing twice is safe, and using a closed one is the language's
  error, not a crash. A handle in use by a call is not freed under it, and is used by one call at a time: the library
  changes some through a pointer it takes for the only one. A call on another thread waits its turn, and one that
  takes several handles waits for them in an order that is the same for every call, not the one it is given them in,
  so two calls never each hold what the other waits for. In JavaScript, where the one thread must not wait, a call on
  a handle in use is refused. In C++ a handle is not to be used by two threads at once, as nothing of its standard
  library is: the program sees to that. In Swift the compiler sees to it, as a handle is not `Sendable`; a wrapper may
  share those that the C ABI says several threads may read. R makes one call at a time. In Dart, where the one thread
  must not wait either, a call that may take long takes its turn on all its handles at once, and any other is refused
  while one is not done. In no language do the calls on a handle that the C ABI says several threads may read wait for
  each other, or are they refused.
- **A failure** is the language's exception, or in Go the `error` that a function returns, with the message, the status
  as its kind, and the line, column and detail if the ABI has them. They are read on the thread that made the call,
  right after it, since the library keeps them by thread.
- **A struct** is copied, both ways. What the library keeps and points to is copied out before
  the function returns, so nothing the caller holds points into the library.
- **Text** is UTF-8 in the library and the language's own string outside; text the library gives
  away is freed once read.
- **The version** of the library the layer was generated from is a constant. That of the library that is
  loaded is a function of the C ABI, as `qrace_control_get_version`, which a layer has as any other: it compares
  the two nowhere.
- **An enum** is given to the library only as a value it has. Where the language lets a caller
  make another, as a cast does in C#, C++ and Go and a number in JavaScript, the layer refuses it: Rust may do
  anything with an enum whose value it does not know.
- **A function that may take long**, as `bindings.toml` says, does not hold up a language that
  has one thread for everything: in JavaScript it returns a promise and runs on another thread, and
  in Dart a `Future`, and runs in another isolate.

Names follow the language: `qrace_control_qasm_parse` is `QraceControlApi.QasmParse` in C#, `QraceControlApi.qasmParse` in Java, `qasmParse` in
JavaScript, Dart and Swift, `qasm_parse` in C++, Python and Ruby, `QasmParse` in Go, and `qrace_control_qasm_parse` in R;
`QRACE_CONTROL_INVALID_INPUT` is `QraceControlStatus.InvalidInput` in C#, `StatusInvalidInput` in Go, `Status::invalid_input` in C++,
`Status.invalidInput` in Dart and Swift, `"invalid_input"` in R, `:invalid_input` in Ruby and `QraceControlStatus.INVALID_INPUT`
in the others. The variants of an enum lose the words they all start with. A name that the language keeps for itself, or
that the layer has for something of its own, has a `_` after it: `abc_new` is `new_` in Java, JavaScript and C++. A
parameter in C# has C#'s own mark instead, `@operator`.

### C++

For C++17 or later, all of it headers over the header of the C ABI. The namespace is `<name>::generated`, and
stands for the prefix of the types: `QraceControlSchedule` is `qrace_control::generated::Schedule`. `api.hpp` has the functions
and includes the rest: `enums.hpp` an `enum class` for each enum, `structs.hpp` a struct for each struct, and
`handles.hpp` a `std::unique_ptr` for each handle, which frees it with the function the ABI has for that. A text or
a value that may be left out is a `std::optional`. A failure is thrown as `Error`, or
[the error of the wrapper](#the-error-of-a-wrapper), and a value the library must not be given as
`std::invalid_argument`.

```cpp
using namespace qrace_control::generated;

const Schedule schedule = convert_to_schedule(program, nullptr);
try {
    qasm_parse("qubit q;\n\n  ¤");
} catch (const qrace::control::Error& error) {
    std::cout << error.line() << ":" << error.column() << ": " << error.what() << "\n";
}
```

### C\#

For .NET 8 or later, with no package but the runtime's own. `Native.cs` declares the functions for
P/Invoke and the structs as C lays them out; over them, `Structs.cs` has a record for each struct,
`Handles.cs` a `SafeHandle` for each handle, `Enums.cs` the enums, and `<Prefix>Api.cs` a static
class of the functions, which throw `<Prefix>Exception`, or
[the error of the wrapper](#the-error-of-a-wrapper). A handle is closed with `Dispose`, so `using`
closes it. The layer needs `AllowUnsafeBlocks`, and the library where the system looks for one.

```csharp
using var schedule = QraceControlApi.ConvertToSchedule(program, null);
try
{
    QraceControlApi.QasmParse("qubit q;\n\n  ¤");
}
catch (ControlException error)
{
    Console.WriteLine($"{error.Kind} at {error.Line}:{error.Column}: {error.Message}");
}
```

Its test is `LayerTests.cs` among those of [the package](./csharp.md), run in the
[toolchain image](../../../CONTRIBUTING.md#checks):

```sh
../tools/toolchains/image.sh run csharp bindings/csharp/scripts/check.sh
```

### Java

For Java 22 or later, through its foreign function and memory API, with no library but Java's
own. The package is `<name>.generated`, in the folders of that name, with a `.` for each `_`:
`abc.twin.generated` for `abc_twin`. `Native` holds the library and a method for each function as C
declares it; over it there is a record for each struct, which reads and writes itself at the
offsets C has its fields at, an enum for each enum, a class for each handle, and `<Prefix>Api`
with a static method for each function, which throw `<Prefix>Exception`, or
[the error of the wrapper](#the-error-of-a-wrapper). A handle is `AutoCloseable`, so `try` closes it,
and a `Cleaner` frees one nobody closed.

A layer that is [`internal`](#what-bindingstoml-states) is one file: `<Name>Layer`, a class that is not `public`, in the
package of the class a failure is thrown as, with every other class nested in it, as `QraceControlLayer.QraceControlApi`. Java
keeps a class from a program only so, where the wrapper is not used as a module, and nested, the classes that two
layers of one wrapper both have, as `Native`, do not meet.

Java has no unsigned numbers, so a `uint8_t` or `uint16_t` is an `int` and a `uint32_t` a `long`,
and a value that does not fit is refused; a `uint64_t` or `size_t` is a `long`. A record holds its
arrays as arrays, so two records with equal arrays are not `equals`.

```java
try (QraceControlSchedule schedule = QraceControlApi.convertToSchedule(program, null)) {
    QraceControlApi.qasmParse("qubit q;\n\n  ¤");
} catch (ControlException error) {
    System.out.println(error.getKind() + " at " + error.getLine() + ":" + error.getColumn());
}
```

The library is the one of its name that the system finds, or the file the system property
`<name>.library` names: `-Dqrace.control.library=/opt/lib/libqrace_control_ffi.so`. Java asks that
native access be allowed, with `--enable-native-access`. Its test is `LayerTests.java`, in the package of the wrapper, among those of
[the package](./java.md), which compile the layer with every warning an error:

```sh
../tools/toolchains/image.sh run java bindings/java/scripts/check.sh
```

### JavaScript and TypeScript

For Node, and for Bun and Deno, which load a Node-API addon as Node does. JavaScript cannot call C by itself, so the
layer is three things:

- **`addon/`**, a crate in Rust that links the library and is built into the addon, with
  [napi-rs](https://napi.rs). It declares the functions as C has them, and has a function for each
  that takes JavaScript's values, copies them to where C reads them, and calls. It is a member of
  the workspace, which states the versions of `napi`, `napi-derive` and `napi-build` and the path
  of the C ABI's crate, so the manifest that is generated names no version and no path.
- **`index.js`**, which loads the addon and gives it the shape JavaScript expects: a class for
  each handle, `<Prefix>Error` thrown with its `kind`, `line`, `column` and `detail`, the enums
  as frozen objects.
- **`index.d.ts`**, which says the same to TypeScript, with the docs of the ABI.

A function that may take long is `async`: it runs on a thread of its own, where its failure
is read too, and the event loop goes on. As many run at once as there are processors, and no fewer than four; the
rest wait in the order they were made, and none of them holds a thread of Node's pool. A handle is closed with
`close`, or by `using`; it is used by one call at a time unless several may read it, so a call on the event loop is
refused a handle that a long call is still using, and a long call waits its turn for it, and is refused it if it was
closed meanwhile. A handle that is closed or collected is freed on a thread that does nothing else, before any long
call made after it runs, and before JavaScript ends. The bytes a handle holds, if `bindings.toml` names the function
that says how many, are counted by the collector from when the handle is made until it is closed or collected. A
`uint64_t` or `int64_t` is a `bigint`, every other number a `number`, refused where C takes a
whole number and it is not one in the range of the type. An array of `double`s that a function
gives is a `Float64Array`, which holds millions of them without filling Node's heap and is freed as any other value. In an object,
a text or a value that may be left out is a field that may be left out, not `null`. A value no enum
has is refused, as the library must not be given one.

```ts
import { qasmParse, QraceControlError, QraceControlStatus } from './generated/qrace_control/index.js';

try {
  await qasmParse('qubit q;\n\n  ¤');
} catch (error) {
  if (error instanceof QraceControlError && error.kind === QraceControlStatus.INVALID_INPUT) {
    console.log(`${error.line}:${error.column}: ${error.message}`);
  }
}
```

The addon is the file the environment variable `<NAME>_ADDON` names, `QRACE_CONTROL_ADDON`, or else
`<name>.node` beside `index.js`, where [the package](./javascript.md) puts it. Its test is
`bindings/javascript/tests/layer.test.mts`, which runs with those of the package, once `npm ci` and
`npm run build` have:

```sh
npm test
```

The Rust of the addon is not laid out by rustfmt, which would make it differ from what the
generator writes; clippy checks it as it checks every crate.

### Swift

For Swift 6, compiled into the module of the wrapper over it: nothing of it is `public`, so a user of the wrapper does
not see it. All of it is in an enum named after the ABI, `QraceControlLayer`, which stands for the prefix of the types:
`QraceControlSchedule` is `QraceControlLayer.Schedule`. It imports the C header as a module, `CQraceControl`, which the wrapper's
package declares. A handle is a class that frees it when the last reference to it goes. A text or a value that may be
left out is an optional, several results are a tuple, and a failure is thrown as `Failure`, or
[the error of the wrapper](#the-error-of-a-wrapper).

```swift
let schedule = try QraceControlLayer.convertToSchedule(qasm: program, options: nil)
do {
    _ = try QraceControlLayer.qasmParse(qasm: "qubit q;\n\n  ¤")
} catch let error as ControlError {
    print("\(error.line):\(error.column): \(error.message)")
}
```

### R

For R 4, two files: `<name>_layer.R`, a function for each of the C ABI, under its C name; and `<name>_layer.c`, which
R's functions call and which links the library. The wrapper's package builds both, and gives R the table of functions
that the C file ends with, `<name>_functions`. A handle is an external pointer that R frees once nothing holds it, and
its `_free` function frees early. A struct is a named list, for which there is a function named as the struct; an enum
is a text, as `"json"`; several results are a named list. A number is a double, and one past 2<sup>53</sup>, which a
double may not hold, is refused. `NULL` leaves out what may be left out.

```r
schedule <- qrace_control_convert_to_schedule(program, NULL)
tryCatch(qrace_control_qasm_parse("qubit q;\n\n  \u00a4"), control_error = function(error) {
  cat(error$line, error$column, conditionMessage(error))
})
```

### Dart

For Dart 3.10 or later, over `dart:ffi` and with no other package: `api.dart`, a function for each of the C ABI, and
beside it the enums, structs and handles, which it exports. It stands under `lib/src/generated/<name>` of the wrapper's
package, in whose `lib/src/library.dart` there must be a function `openLibrary(String name)` that finds the shared
library and gives its `DynamicLibrary`: each isolate asks for it. A handle is freed by a `NativeFinalizer`, or by
`close()`, once the calls that use it are done. It cannot be sent to another isolate. Several results are a record, and
a value that does not fit in C is a `RangeError`. A `uint64_t` is the `int` of the same 64 bits.

```dart
final schedule = await layer.convertToSchedule(program, null);
try {
  await layer.qasmParse('qubit q;\n\n  ¤');
} on ControlException catch (error) {
  print('${error.line}:${error.column}: ${error.message}');
}
```

### Ruby

For Ruby 3.2 or later, over `fiddle`, which comes with it: `api.rb`, a module `<Name>Layer` with a function for each
of the C ABI, and beside it the enums, structs and handles. The wrapper sets the constant `LIBRARY_PATH` of the module
to the path of the shared library before it requires `api.rb`. An enum is a hash of its symbols, a struct is a
`Struct` with keywords, and several results are a hash. A handle is freed by a finalizer, or by `close`, and a call on
a closed one is an `IOError`. Other threads run during a call, and what interrupts one, as `Timeout` does, waits until
it is done. `fiddle` passes no struct by value: one of one or two `double`s is passed as those, and the generator
refuses any other.

```ruby
schedule = QraceControlLayer.convert_to_schedule(program, nil)
begin
  QraceControlLayer.qasm_parse("qubit q;\n\n  ¤")
rescue Qrace::Control::Error => e
  puts "#{e.line}:#{e.column}: #{e.message}"
end
```

### Python

For Python 3.10 or later, over `ctypes`, which comes with it: `api.py`, a function for each of the C ABI, and beside
it the enums, structs and handles, which it offers too. It is a package that stands in the package of the wrapper,
whose module `_library` must have a function `open_library(name: str)` that finds the shared library and gives its
`ctypes.CDLL`. All of it has type hints, which `mypy --strict` accepts. A struct is a dataclass, an enum an
`enum.Enum`, several results are a named tuple, and the `double`s of an array that a function gives are an
`array.array`, which has no object for each. A handle is freed once nothing holds it, or by `close()` or the end of a
`with`; one that a call still uses is freed after that call, and one alive at the end of Python is left to the system.
A process that is forked frees only what it makes itself, and is not to use a handle that another thread was using at
the fork. A call on a closed one is a `ValueError`, and a number that does not fit in C an `OverflowError`. Other
threads run during a call, and an interrupt from the keyboard waits until it is done. qrace-control's own package for
Python is written by hand, so the layer is only written for other libraries.

```python
schedule = api.convert_to_schedule(program, None)
try:
    api.qasm_parse("qubit q;\n\n  ¤")
except ControlError as error:
    print(f"{error.line}:{error.column}: {error}")
```

### Go

For Go 1.24 or later, with cgo and no other module: a package `layer`, with a function for each of the C ABI, which
returns its results and an `error`. A handle is freed by `Close`, or once nothing refers to it. `Close` does not wait for
a call that uses the handle: that call frees it at its end, and any other is refused it. A text or a value that may be
left out is a pointer, a `size_t` is an `int` that is refused below 0, and each value of an enum starts with the enum's
name. Other goroutines run during a call.

The layer finds the C header, `<name>.h`, in the folder `native` beside the folder that has `generated/<name>`. It does
not say where the library is: a package of the wrapper does, with `#cgo LDFLAGS`, which Go collects from every package
of a program. So the wrapper has to import that package too.

```go
schedule, err := layer.ConvertToSchedule(&program, nil)
if err != nil {
	log.Fatal(err)
}
defer schedule.Close()
```

qrace-control has no layer of Go checked in, as [its wrapper](./go.md) is written by hand over the C header.

### What a layer does not do yet

Go takes a parameter of an enum only where the C header declares it as `enum Name`, as cbindgen does, and not by the
name of a `typedef`, as those of `QraceControlFormat` are. So it cannot write a layer of Go for qrace-control.

A parameter that is an enum's value passed as a `uint32_t`, as the strategy of `qrace_control_operation_loop`,
stays a number: the source does not say which enum it is. `abi.json` can say a handle among
several results, which no ABI has, and which is refused when Dart is written.

## Adding a language

A language is a folder in `crates/tools/bindgen/src/languages`, with one function that takes the
`Abi` and returns the files:

1. Add the folder, with `pub fn generate(abi: &Abi) -> Result<Vec<GeneratedFile>>` in its
   `mod.rs`. `names.rs` has the words of a name in each case, `plan.rs` what a function takes and
   returns, `code.rs` the indenting of what is written, `layout.rs` where C puts the fields of a
   struct. What the language's runtime needs and no
   ABI changes, such as the base class of handles, is a file of that language beside the Rust,
   included as text.
2. Add the language to `Language` and `LANGUAGES` in `languages/mod.rs`, with the name of its
   folder under `bindings/`. A language that needs a crate of its own, as JavaScript does, adds
   its generated folder to the members of the workspace.
3. Test what it writes on the small ABI of `languages/tests.rs`.
4. Write `bindings/<language>/tests` by hand: it loads the built library and reads the version, a
   syntax error with its line and column, and a handle that it closes. Run it in the toolchain
   image, and add the commands to this page and to CONTRIBUTING's checks.

## Keeping it up to date

The `abi.json` of each C ABI and what each language is given from it are checked in, and
`cargo test` fails if one is not what the generator writes from the source now, or if a generated
folder holds a file the generator wrote once and no longer writes. Such a file is removed when
the folder is written again. A file without the line that says it is generated in the
comment at its top is not the generator's: it is left where it is, and `generate` names it.
After changing a C ABI, write them again:

```sh
QRACE_CONTROL_UPDATE_BINDINGS=1 cargo test -p qrace-control-bindgen --test generated
```

`qrace-control-bindgen abi <crate> --prefix <prefix> --check` and
`qrace-control-bindgen generate <abi.json> --language <language> --output <folder> --check` do the
same checks for one crate and one language, for a library outside this repository.
