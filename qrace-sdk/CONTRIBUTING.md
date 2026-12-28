# Contributing to alqontrol

**This project is currently not accepting pull requests from the general public yet.**

**It is currently being developed by the core developers only.**

[Chalmers Next Labs AB (CNL)](https://chalmersnextlabs.se) manages and maintains this project on behalf of all
contributors.

What the software is and how its parts fit is in [the design](./docs/src/design.md).

### How we work

- **By prototypes.** Development is a series of prototypes, each more capable than the last, listed in
  [the roadmap](./docs/src/roadmap.md). A prototype runs end to end and is shown working before the next one starts.
- **A prototype is reviewed before the next.** Its automated tests pass, its diff is read once against the rules
  below alone, then someone who did not write it follows an acceptance script that uses it as a user would, and
  what they find is fixed. The scripts are working notes, kept out of the repository.
- **Commit often.** Each logical change is committed as soon as it works, with its changelog entry.
- **Document as you go.** A change and the documentation it affects go in the same commit.

### Checks

Every commit passes these:

```shell
cargo fmt --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

`crates/interface/c/include/alqontrol.h` is generated. After changing the C ABI, rewrite it with
`ALQONTROL_UPDATE_HEADER=1 cargo test -p alqontrol-ffi --test header`. The tests of the C ABI compile C programs
with `cc`, or with the compiler the variable `CC` names.

`crates/interface/c/abi.json` and what is in `bindings/*/generated` are generated from the C ABI too, by the
generator of wrappers in rfqontrol's repository. After changing the C ABI, rewrite them with
`ALQONTROL_UPDATE_BINDINGS=1 cargo test -p alqontrol-ffi --test bindings`. A function that may take long is
listed in `crates/interface/c/bindings.toml`.

Every wrapper runs the cases of `bindings/cases/cases.json`: circuits, and what is asked of them. What each must
give is what Rust gives, in `expected.json` beside them, which
`ALQONTROL_UPDATE_CASES=1 cargo test -p alqontrol-ffi --test cases` rewrites. Numbers are the same within 1e-9, as
their last digits differ between processors, and what has an order, such as counts, is a list of pairs.

A change to the C ABI or to `bindings/javascript` passes the tests of the JavaScript package too, with Node 24:

```shell
cd bindings/javascript
npm ci
npm run build
npm test
npm run test:package   # the example, run from the package installed apart from the checkout
npm run test:twin      # circuits on rfqontrol's twin, with its package at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/csharp` passes those of the C# package, with the .NET 8 SDK:

```shell
cd bindings/csharp
scripts/build-library.sh
dotnet format src --verify-no-changes
dotnet format tests --verify-no-changes
dotnet test tests
scripts/test-package.sh   # the example, run from the package installed in a new project
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the package of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/java` passes those of the Java package, with a JDK of version 22 or later:

```shell
cd bindings/java
scripts/build-library.sh
./gradlew test
scripts/test-package.sh   # the example, run from the package installed in a new project
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the package of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/cpp` passes those of the C++ package, with a compiler for C++17 and pkg-config:

```shell
cd bindings/cpp
scripts/test.sh           # builds the package, and runs the tests and the examples with it, unpacked
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the package of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/swift` passes those of the Swift package, with Swift 6:

```shell
cd bindings/swift
scripts/test.sh           # builds the library, and runs the tests
scripts/test-package.sh   # the examples, run from the package unpacked beside a new program
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the package of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/python` passes those of the Python package, with [uv](https://docs.astral.sh/uv/):

```shell
cd bindings/python
scripts/test.sh           # builds the library, checks the code and its types, and runs the tests
scripts/test-package.sh   # the examples, with the wheel installed in a new environment
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the wheel of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/ruby` passes those of the Ruby package, with Ruby 3.2 or later and minitest:

```shell
cd bindings/ruby
scripts/test.sh           # builds the library, and runs the tests
scripts/test-package.sh   # installs the gem, and runs the examples with it
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the gem of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/dart` passes those of the Dart package, with Dart 3.8 or later:

```shell
cd bindings/dart
scripts/test.sh           # builds the library, checks the code, and runs the tests
scripts/test-package.sh   # the examples, run from the package unpacked beside a new program
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the package of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/r` passes those of the R package, with R 4.3 or later, on Linux:

```shell
cd bindings/r
scripts/test.sh           # builds the package, installs it, and runs the tests
scripts/test-package.sh   # the examples, with the package installed as a user does, and R's own check
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the package of rfqontrol at the commit in Cargo.toml
```

A change to the C ABI or to `bindings/go` passes those of the Go package, with Go 1.24 or later and a C compiler:

```shell
cd bindings/go
scripts/test.sh           # builds the library, checks the code, and runs the tests
scripts/test-package.sh   # the examples, run from the package unpacked beside a new program
scripts/test-on-twin.sh   # circuits on rfqontrol's twin, with the package of rfqontrol at the commit in Cargo.toml
```

The simulator is compared with Qiskit on the fixtures in `crates/simulation/simulator/tests/fixtures`: circuits that
Qiskit wrote as OpenQASM 3, with the state it works out for each, or how likely each result is on noisy qubits. After
changing which circuits they are, rewrite them, which needs Python:

```shell
uv run --python 3.13 --with qiskit==2.6.1 tests/reference/qiskit_fixtures.py
```

### Layout

The folders show the architecture, so that the path from a circuit to its counts or its diagram can be read off
the tree. A crate is added by the prototype that needs it, not before.

1. **Six parts.** `crates/interface` is how a caller reaches the library: the Rust API, the C ABI and the `alq`
   command, with the wrappers for other languages in `bindings/`. `crates/circuits` holds what a circuit is,
   what its program comes to, and ready-made circuits. `crates/simulation` runs a circuit. `crates/compiler` fits
   a circuit to a device. `crates/remote` sends circuits to a backend. `crates/drawing` draws circuits and results.
2. **Follow the caller.** What a caller names directly is interface. What it reaches through the interface is
   one of the other five, by what it does.
3. **Inward only.** The interface calls the rest. Simulation, the compiler and drawing call circuits, and not
   one another. The remote part calls circuits, and has the simulator's counts and the compiler's target.
   Circuits call rfqontrol's parser and gate maths, and the compiler its reader of device configurations too;
   nothing calls anything else of rfqontrol.
4. **A folder holds one kind of thing, and so does a file.** A module that builds a circuit does not also draw
   it. A file past about a thousand lines of code is usually doing several things: split it along them, into a
   folder of modules named for each.
5. **Utils stay by their user.** A helper used in one module sits in it; once a second crate needs it, it
   moves to a crate of `crates/libs`.
6. **The root holds what tools look for there**, and the README, CONTRIBUTING, CHANGELOG and AGENTS. The
   design and the roadmap are in `docs/src/`.

| Task | Where |
| --- | --- |
| A method of a circuit | `crates/circuits/circuit` |
| A ready-made circuit | `crates/circuits/algorithms` |
| What a statement of OpenQASM does when it runs | `crates/circuits/evaluator` |
| How a gate changes a state, or a kind of noise | `crates/simulation/simulator` |
| A pass that rewrites a circuit for a device | `crates/compiler/transpiler` |
| What is asked of a server or a backend | `crates/remote/provider`, then `crates/remote/stand-in` for the tests |
| How something is drawn | `crates/drawing/diagram` |
| A command of `alq` | `crates/interface/cli` |
| A function of the C ABI | `crates/interface/c`, then its header and what is generated from it |
| How a circuit is used from another language | `bindings/<language>`, by hand; never in its `generated` folder |

### Code structure

The conventions are rfqontrol's, so the two read alike. Code reads like an article: the overview first, the
detail below it.

1. **A function is a composition of functions.** A public function's body is a short sequence of calls, each to a
   function that does one thing and is named for it. Do not extract a step that would be a one-line function.
2. **Callees sit below their callers.** A file runs: constants, public items in the order a caller uses them,
   then private helpers in the order they are first called.
3. **A comment that labels a phase is a missing function.**
4. **Data is a plain struct or enum; state gets methods.** A gate, an instruction, counts or the options of a
   simulation is a struct or enum with public fields and no behaviour. A circuit being built and a state being
   simulated are structs with methods. A struct that holds only what its single method needs is a function.
5. **Stateless behaviour is a module-level function**, taking explicit arguments. No trait with one
   implementation, and none used only to share behaviour.
6. **Dependencies arrive as arguments.** A function is given the circuit, the options, the source of random
   numbers or the value it needs.
7. **A library never takes over its host.** No `std::process::exit`, no printing, no signal handlers, no global
   mutable state, no write into the working directory. The `alq` command is the one place that prints. No panic
   is to cross the C ABI: it is caught and returned as an error. Errors are the one error type.
8. **One home per kind of thing.** Each crate knows only what the design says it knows: the circuit nothing of
   simulating or drawing, the simulator nothing of drawing, and none of them anything of an instrument. `unsafe`
   is for the C ABI's crate only. Shared test helpers live in `tests/utils/`.
9. **Names are Qiskit's** wherever it has one: classes, methods, gates and the order of their arguments, in Rust's
   casing. A gate is named as OpenQASM's `stdgates.inc` names it where the two differ. Invent a name only for what
   they lack, and list a departure in [the design](./docs/src/design.md#names).
10. **Numbers of physics and limits are named once**, at the top of the module that owns them.
11. **A reputable crate beats our own code.** Write our own only where no crate does the job, or where getting
    the behaviour would mean fighting it; the commit says which.
12. **A name says what the thing is.** Variables are nouns, functions verbs, booleans `is_`/`should_`. No
    `build_*`: a constructed thing comes from its type's `new` or `from_*`, anything else is a `get_*`.
13. **Obvious beats clever.**
14. **A value that is only defined stays where it is used.**

### Readable code

The code is its own tutorial. A reader who knows Python and is new to Rust follows it from the top with nothing
else to read first, as they would the code of an article that teaches sorting: each function does one thing, its
name says which, and a larger thing is a few of them put together.

**Small pieces, put together**

1. **A function does one thing.** If saying what it does takes an "and", it is two functions.
2. **A name saves opening the function.** It says what the function gives or does, so a caller reads without
   looking inside. A comment needed to say what a function returns is a name to change.
3. **A larger step is its smaller steps, by name.** A public function reads as a short list of calls; how each is
   done is in a helper below, or in a submodule once the helpers are a topic of their own.
4. **A file opens with what it offers**, and a folder with a doc comment saying what it is for, its parts
   declared in the order a reader needs them.
5. **A type is named for what it means**: `QuantumCircuit`, `Instruction`, `Counts`, not `Data`, `Info` or
   `Helper`.

**Plain constructs**

6. **A loop or a `match` over a chain.** A `for` loop, `if let` or `match` rather than a chain of iterator or
   `Option` adaptors (`fold`, `flat_map`, `and_then`, `map_or_else`), unless the chain is one obvious step:
   `map` then `collect`, `filter` then `count`, `sum`.
7. **One step a line.** An intermediate result gets a name rather than nesting calls inside calls.
8. **Own rather than borrow into a struct.** A struct holds a `String` or a `Vec` rather than a borrow with a
   lifetime, unless a measurement shows the copy costs.
9. **Functions and enums over traits and closures.** A plain function, or a `struct`/`enum` with a `match`,
   rather than a trait, a generic or a closure passed around. A closure is for a short, local step.
10. **Rust's machinery stays low.** Lifetimes, `Arc`, `Mutex`, `Box<dyn …>` and generic bounds live in the
    helpers that need them, not in the functions a reader starts from.

**Few comments**

11. **Names and small functions explain, not comments.** A comment that says what code does is a name to change
    or a function to split out.
12. **A short comment where Rust has what Python does not**: a lifetime, a borrow the checker insists on, a
    trait, a pointer type (`Box`, `Rc`, `Arc`), an `Option` or `Result` used in a way a Python reader would not
    guess, or `unsafe`. A line or two in plain words, where it is used: "the run borrows the circuit rather than
    copying it, so the circuit must outlive the run".

**Where speed wins.** The loops that touch every amplitude of a state are written for speed first, in one small
file that says so at its top. Everything around them follows the rules above.

### Style

- **Comments and doc comments earn their place**: the constraint, the gotcha, the *why* the code cannot say.
  One line where one line does. Never narrate the history of a fix.
- **Constants at the top** of the file, after imports. **Module-private helpers at the bottom.**
- **No banner comments** at any indent.
- **Every `unsafe` block has a `// SAFETY:` comment** saying why it is sound.
- **Tests**: the name says what is tested; a comment only when the why is not obvious. Unit tests sit in a `tests`
  module at the bottom of the file they test, or, once they outgrow the code, in a `tests.rs` beside it; tests
  of a crate's public API sit in its `tests/` folder.
- **License header** on every file, with a copyright line per contributing party:

  ```rust
  // This code is part of alqontrol.
  //
  // (C) Copyright Chalmers Next Labs 2026
  //
  // This code is licensed under the Apache License, Version 2.0. You may
  // obtain a copy of this license in the LICENSE file in the root directory
  // of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
  //
  // Any modifications or derivative works of this code must retain this
  // copyright notice, and modified files need to carry a notice indicating
  // that they have been altered from the originals.
  ```

  A file taken or ported from another project keeps its notices and says which file it was modified from.

### Documentation

- The documentation site is an [mdBook](https://rust-lang.github.io/mdBook/) in `docs/`. Preview it with
  `mdbook serve docs`. The checks build it, and `python3 docs/check_links.py` looks for links
  that lead nowhere in what `mdbook build docs` made.
- The documents at the root of the repository are included in the site, not copied into it.
- Write for a reader new to the project and to quantum computing: short sentences, present tense, one idea per
  paragraph, and an example where it helps.

### Commits and changelog

- One logical change per commit.
- A commit message has a subject in the imperative, 72 characters at most, and, when the reason is not obvious, a
  body that says why. No attribution footers.
- Every change users notice gets a [CHANGELOG.md](./CHANGELOG.md) entry under `[Unreleased]`, in
  `Added`/`Changed`/`Fixed`: one or two sentences on what changed and what a user would have hit before. The
  reasoning goes in the commit body.
- [The roadmap](./docs/src/roadmap.md) lists only what is left to do. The commit that finishes an item deletes it
  there, and one that finds or leaves a gap adds it.
- A change to how the parts fit updates [the design](./docs/src/design.md) in the same commit.
- Versions are `{year}.{month}.{patch}`, with no leading zeros, as Cargo requires.
