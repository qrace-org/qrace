# Contributing to rfqontrol-tuner

**This project is currently not accepting pull requests from the general public yet.**

**It is currently being developed by the core developers only.**

[Chalmers Next Labs AB (CNL)](https://chalmersnextlabs.se) manages and maintains this project on behalf of all
contributors.

What the software is and how its parts fit is in [the design](./docs/src/design.md). The conventions here are
rfqontrol's, so the two read alike.

### How we work

- **By prototypes.** Development is a series of prototypes, each more capable than the last, listed in
  [the roadmap](./docs/src/roadmap.md). A prototype runs end to end and is shown working before the next one starts.
- **A prototype is reviewed before the next.** Its automated tests pass, then someone who did not write it
  follows an acceptance script that uses it as a user would, and what they find is fixed. The scripts are
  working notes, kept out of the repository. `main` is then pushed to GitLab.
- **Commit often.** Each logical change is committed as soon as it works, with its changelog entry.
- **Document as you go.** A change and the documentation it affects go in the same commit.
- **Two remotes.** Development happens on CNL's internal GitLab. GitHub is the public repository: releases are
  pushed there, and its CI publishes the documentation.
- **rfqontrol is used as any caller uses it.** What this library needs and rfqontrol lacks is added to
  rfqontrol, in its repository, as a feature for every caller. Nothing here reaches into its internals.

### Checks

Every commit passes these:

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

`crates/interface/c/include/rfqontrol_tuner.h` is generated from the Rust source, and a test fails
when it is out of date. After changing the C ABI, write it again:

```shell
RFQONTROL_TUNER_UPDATE_HEADER=1 cargo test -p rfqontrol-tuner-ffi --test header
```

`crates/interface/c/abi.json` and what is in `bindings/*/generated` are generated from the C ABI too, by rfqontrol's
[wrapper generator](https://gitlab.quantum.chalmersnextlabs.se/ch-ahindura/rfqontrol/-/blob/main/docs/src/reference/bindgen.md),
and written again with `RFQONTROL_TUNER_UPDATE_BINDINGS=1 cargo test -p rfqontrol-tuner-ffi --test bindings`. What the
source does not say is in `crates/interface/c/bindings.toml`, as which calls take long.

The C ABI's tests build `examples/tune.c` with `cc`.

rfqontrol is a git dependency on one commit of CNL's GitLab, fetched over SSH with your own keys
(`.cargo/config.toml` has Cargo use the `git` command). The tests that run nodes start rfqontrol's twin
in the test process, on free local ports.

The Python and Go wrappers have their own tests, which start the twin themselves. A change to the C ABI or
to a wrapper runs them, with [uv](https://docs.astral.sh/uv/) and Go:

```shell
cd bindings/python && uv run pytest && uvx ruff check . && uvx ruff format --check .
cargo build --release -p rfqontrol-tuner-ffi --features twin
cd bindings/go && go vet ./... && go test -race ./...
```

`uv run` builds the extension module with maturin; the Go packages link `target/release`'s shared library.

The packages of the other languages are tested as a program has them, on the twin of rfqontrol's own package for the
same language, which their scripts build. A change to the C ABI or to one of them passes its tests, with that
language's own tools:

```shell
bindings/cpp/scripts/test.sh
bindings/csharp/scripts/test.sh
bindings/dart/scripts/test.sh
bindings/java/scripts/test.sh
bindings/javascript/scripts/test.sh
bindings/r/scripts/test.sh
bindings/ruby/scripts/test.sh
bindings/swift/scripts/test.sh
bindings/go/scripts/test-backend.sh
```

Each also checks its language's [minimal backend](./examples/minimal-backend/README.md), with Python 3.

GitLab CI runs them all, each in the small image its language publishes.

What the nodes calibrate is guarded by snapshots: the tests that tune each test chip to a pi pulse, and a
coupler to a benchmarked CZ, on the twin, check the device state they leave against
`crates/tuner/tests/data/snapshots/`, and fail when it differs. On the platform a snapshot was taken on
(each says which), a value must match to the last bits of a float. Another platform's mathematics moves a few
of the twin's shots, so there a value may move by three of its fit errors, or 5% where it has none. A change
meant to change what a node calibrates writes the snapshots again, and says what changed in the changelog:

```shell
RFQONTROL_TUNER_UPDATE_SNAPSHOTS=1 cargo test -p rfqontrol-tuner --test tune --test cz
```

Speed and memory are guarded by the performance suite: tuning two_transmons' qubits to a pi pulse and their
coupler to a CZ, and the memory it takes, against a baseline recorded on one machine. It fails if a measure
is more than a tenth worse. Run it by hand, before and after a change that may touch speed or memory, on the
machine the baseline was recorded on (an Apple M1 Pro), or record one of your own first into a file that
`RFQONTROL_TUNER_PERF_BASELINE` names, with `RFQONTROL_TUNER_PERF_RECORD=1`:

```shell
cargo test --release -p rfqontrol-tuner --test performance -- --ignored --nocapture
```

The documentation must build with no warning:

```shell
mdbook build docs
```

No check of the library needs Python. The datasets tergite-tuner recorded, and its fits of them, are fixtures in
`crates/tuner/tests/data/<node>/`, written by a script that runs with tergite-tuner's Python and
loads its fitting models from their file. A node whose analysis is ported adds its datasets to the script's
`DATASETS`, and runs it from the root of this repository:

```shell
<tergite-tuner>/.venv/bin/python scripts/convert_tergite_datasets.py <tergite-tuner>
```

### Nodes

- **A node is ported with its tests.** It is finished when its analysis gives tergite-tuner's fits on recorded
  data, and when it tunes every chip in `tests/chips/` on the twin.
- **Each number a node takes from tergite-tuner is sorted as the node is ported**, into one of three:
  1. *It holds for any chip*: a named default of the node, at the top of its file.
  2. *It follows from the device*: worked out from the device state, as a sweep around a frequency that is
     already known.
  3. *It is one chip's*: no default in the library. It is a field of the node configuration, and its value
     for the chip tergite-tuner was tested on goes into that chip's fixture in `tests/chips/`.
- **No number about a chip is written into a program or an analysis.**
- **A chip that a node cannot tune is a fixture too**: add it to `tests/chips/` with the fix.

### Layout

The folders show the architecture, so that the path from a caller to a node can be read off the tree.

1. **Three parts.** `crates/interface` is how a caller reaches the library from another language: the C ABI,
   with the wrappers in `bindings/`, and whole programs that use them in `examples/`. `crates/tuner` is what
   the library is for: the Rust API, the session, the device state and its file, and the nodes. `crates/libs`
   holds what the tuner builds on and that knows nothing of it: the fitting layer.
2. **Follow the caller.** What only a caller from another language needs is interface. What knows of a node,
   a device or a session is the tuner. What would serve any caller, knowing neither, is a lib.
3. **Inward only.** The interface calls the tuner; the tuner calls the libs; a lib calls nothing of ours.
4. **A folder holds one kind of thing, and so does a file.** A module that writes a coupler's gates does not
   also tune. A file past about a thousand lines of code is usually doing several things: split it along them,
   into a folder of modules named for each.
5. **Utils stay by their user.** A helper used in one module sits in it; once a second crate needs it, it
   moves to a lib.
6. **The root holds what tools look for there**, and the README, CONTRIBUTING, CHANGELOG and AGENTS. The
   design, the roadmap and the reference are in `docs/src/`.

| Task | Where |
| --- | --- |
| A node | `crates/tuner/src/nodes/<name>/`, listed in `nodes/mod.rs`, with its page in `docs/src/nodes/` |
| How a session tunes, measures or searches | `crates/tuner/src/session/` |
| A gate or a field of the device file | `crates/tuner/src/device_file/` |
| A Clifford group | `crates/tuner/src/clifford/` |
| A model or a fit that knows nothing of nodes | `crates/libs/fit` |
| A function of the C ABI | `crates/interface/c`, then its header and the wrappers |

### Code structure

Code reads like an article: the overview first, the detail below it.

1. **A function is a composition of functions.** A public function's body is a short sequence of calls, each to a
   function that does one thing and is named for it. Do not extract a step that would be a one-line function.
2. **Callees sit below their callers.** A file runs: constants, public items in the order a caller uses them,
   then private helpers in the order they are first called.
3. **A comment that labels a phase is a missing function.**
4. **Data is a plain struct or enum; state gets methods.** A dataset, a fit, a node, a configuration or the
   device state is a struct or enum with public fields and no behaviour. A session is a struct with methods. A
   struct that holds only what its single method needs is a function.
5. **Stateless behaviour is a module-level function**, taking explicit arguments. No trait with one
   implementation, and none used only to share behaviour.
6. **Dependencies arrive as arguments.** A function is given the device state, the configuration or the value
   it needs.
7. **A library never takes over its host.** No `std::process::exit`, no printing, no signal handlers, no global
   mutable state, no read of the environment, no write anywhere the caller did not name. No panic crosses the
   C ABI: it is caught and returned as an error. Errors are the one error type.
8. **One home per kind of thing.** Each crate knows only what the design says it knows: the fitting crate nothing
   of nodes or instruments. A node is a folder: its program, its sweeps, its analysis and its tests. `unsafe`
   appears in `rfqontrol-tuner-ffi` only. Shared test helpers live in `tests/utils/`.
9. **Names are tergite-tuner's** wherever it has one: nodes, fits, and the fields of the device state and of
   the configuration files. Ports, clocks and operations carry qblox-scheduler's names, as in rfqontrol.
   Invent a name only for what they lack.
10. **Physics constants and a node's defaults are named once**, at the top of the module that owns them.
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
   done is in a helper below, or in a submodule once the helpers are a topic of their own. A least-squares fit is
   `check_parameters`, `check_start`, `minimise`, then `get_fitted`.
4. **A file opens with what it offers**, and a folder with a doc comment saying what it is for, its parts
   declared in the order a reader needs them.
5. **A type is named for what it means**: `Session`, `NodeRun`, `DeviceState`, not `Data`, `Info` or `Helper`.

**Plain constructs**

6. **A loop or a `match` over a chain.** A `for` loop, `if let` or `match` rather than a chain of iterator or
   `Option` adaptors (`fold`, `flat_map`, `and_then`, `map_or_else`), unless the chain is one obvious step:
   `map` then `collect`, `filter` then `count`, `sum`.
7. **One step a line.** An intermediate result gets a name rather than nesting calls inside calls.
8. **Own rather than borrow into a struct.** A struct holds a `String` or a `Vec` rather than a borrow with a
   lifetime, unless the performance suite shows the copy costs.
9. **Functions and enums over traits and closures.** A plain function, or a `struct`/`enum` with a `match`,
   rather than a trait, a generic or a closure passed around. A closure is for a short, local step.
10. **Rust's machinery stays low.** Lifetimes, `Arc`, `Mutex`, `Box<dyn …>` and generic bounds live in the
    helpers that need them, not in the functions a reader starts from.

**Few comments**

11. **Names and small functions explain, not comments.** A comment that says what code does is a name to change
    or a function to split out.
12. **A short comment where Rust has what Python does not**: a lifetime, a borrow the checker insists on, a
    trait, a pointer type (`Box`, `Rc`, `Arc`), a `Mutex`, an `Option` or `Result` used in a way a Python reader
    would not guess, or `unsafe`. A line or two in plain words, where it is used: "`'a`: the values are borrowed
    from the dataset rather than copied".

A rewrite for readability keeps behaviour and speed: the snapshots and the performance suite check it.

### Style

- **Comments and doc comments earn their place**: the constraint, the gotcha, the *why* the code cannot say.
  One line where one line does. Never narrate the history of a fix.
- **Constants at the top** of the file, after imports. **Module-private helpers at the bottom.**
- **No banner comments** at any indent.
- **Every `unsafe` block has a `// SAFETY:` comment** saying why it is sound.
- **Every function in the C ABI documents** who owns each pointer it takes or returns, and which function frees
  it.
- **Tests**: the name says what is tested; a comment only when the why is not obvious. Unit tests sit in a `tests`
  module at the bottom of the file they test, or, once they outgrow the code, in a `tests.rs` beside it
  (`foo.rs` + `foo/tests.rs` with `#[cfg(test)] mod tests;`); tests of a crate's public API sit in its `tests/`
  folder.
- **License header** on every file, with a copyright line per contributing party:

  ```rust
  // This code is part of rfqontrol-tuner.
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

  A file ported from tergite-tuner or tergite-autocalibration keeps their copyright lines and says which file
  it was modified from.

### Documentation

- The documentation site is an [mdBook](https://rust-lang.github.io/mdBook/) in `docs/`. Preview it with
  `mdbook serve docs`.
- The documents at the root of the repository are included in the site, not copied into it.
- Each node has a page: what it measures, its sweeps, its settings, what it stores, and how it fails.
- CI publishes the site to GitHub Pages: `main` as `dev`, and each release tag under its own version. Earlier
  versions stay online.
- Write for a reader new to the project: short sentences, present tense, one idea per paragraph, and an example
  where it helps.

### Commits and changelog

- One logical change per commit.
- A commit message has a subject in the imperative, 72 characters at most, and, when the reason is not obvious, a
  body that says why. No attribution footers.
- Every change users notice gets a [CHANGELOG.md](./CHANGELOG.md) entry under `[Unreleased]`, in
  `Added`/`Changed`/`Fixed`: one or two sentences on what changed and what a user would have hit before. The
  reasoning goes in the commit body.
- [The roadmap](./docs/src/roadmap.md) lists only what is left to do. The commit that finishes an item deletes it there, and one
  that finds or leaves a gap adds it.
- A change to how the parts fit updates [the design](./docs/src/design.md) in the same commit.
- Versions are `{year}.{month}.{patch}`, with no leading zeros, as Cargo requires. A release sets the version in
  the workspace `Cargo.toml` and in each wrapper's manifest, updates `Cargo.lock`, states the version of rfqontrol
  it is built on, and dates the `[Unreleased]` section.

### Releases

1. Set the version in the workspace's `Cargo.toml`, and update `Cargo.lock`.
2. Turn the changelog's `[Unreleased]` section into `## [X.Y.Z] - <date>`, under a new, empty `[Unreleased]`.
3. Commit to `main`, tag it and push both to GitLab:

   ```shell
   git tag -a vX.Y.Z -m "rfqontrol-tuner X.Y.Z"
   git push gitlab main vX.Y.Z
   ```

The tag's pipeline fails if the tag is not `v` followed by the version in `Cargo.toml`. It publishes, to the
project's package registry and as a GitLab release of the tag, the tuner's wheel for Linux x86_64, the wheel of
the rfqontrol commit it is pinned to, and the C library with its header
(`rfqontrol-tuner-X.Y.Z-x86_64-linux.tar.gz`). The release's notes are the version's changelog section.

The build reads rfqontrol with the job's token, so rfqontrol's job token allowlist (Settings > CI/CD > Job token
permissions) must include this project.

Pushing the tag to GitHub builds the same for Linux x86_64 and macOS arm64, and attaches it to a GitHub release.
It needs the repository secret `RFQONTROL_DEPLOY_TOKEN`: a deploy token of rfqontrol on CNL's GitLab, with the
username `rfqontrol-tuner` and the scope `read_repository`.

Install the tuner's wheel together with rfqontrol's from the same release (`A.B.C` is rfqontrol's version), so
that pip does not look for `rfqontrol` elsewhere:

```shell
pip install \
    https://gitlab.quantum.chalmersnextlabs.se/api/v4/projects/ch-ahindura%2Frfqontrol-tuner/packages/generic/rfqontrol-tuner/X.Y.Z/rfqontrol-A.B.C-cp310-abi3-manylinux_2_28_x86_64.whl \
    https://gitlab.quantum.chalmersnextlabs.se/api/v4/projects/ch-ahindura%2Frfqontrol-tuner/packages/generic/rfqontrol-tuner/X.Y.Z/rfqontrol_tuner-X.Y.Z-cp310-abi3-manylinux_2_28_x86_64.whl
```

A private project needs a token with the `read_api` scope. Download with it, then install the files:

```shell
curl --fail --location --header "PRIVATE-TOKEN: $GITLAB_TOKEN" --remote-name \
    https://gitlab.quantum.chalmersnextlabs.se/api/v4/projects/ch-ahindura%2Frfqontrol-tuner/packages/generic/rfqontrol-tuner/X.Y.Z/rfqontrol-A.B.C-cp310-abi3-manylinux_2_28_x86_64.whl
curl --fail --location --header "PRIVATE-TOKEN: $GITLAB_TOKEN" --remote-name \
    https://gitlab.quantum.chalmersnextlabs.se/api/v4/projects/ch-ahindura%2Frfqontrol-tuner/packages/generic/rfqontrol-tuner/X.Y.Z/rfqontrol_tuner-X.Y.Z-cp310-abi3-manylinux_2_28_x86_64.whl
pip install ./*.whl
```
