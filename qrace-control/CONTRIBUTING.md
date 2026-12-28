# Contributing to rfqontrol

**This project is currently not accepting pull requests from the general public yet.**

**It is currently being developed by the core developers only.**

[Chalmers Next Labs AB (CNL)](https://chalmersnextlabs.se) manages and maintains this project on behalf of all
contributors.

What the software is and how its parts fit is in [the design](./docs/src/design.md).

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

### Checks

Every commit passes these:

```shell
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

The wrappers have their own, which need the release build of the library and the emulator:

```shell
cargo build --release -p rfqontrol-ffi -p rfqontrol-twin-ffi -p rfqontrol-emulator
(cd bindings/python && uv run pytest)
(cd bindings/go && gofmt -l . && go vet ./... && go test -race ./...)
```

On your machine, the wrappers in other languages are built and tested in one image, so that nothing but
Docker is installed for them. `tools/toolchains/Dockerfile` holds the compiler and package tool of each
language at one version, for linux/amd64 and linux/arm64: Rust, Node with TypeScript, .NET, a JDK, Go, Python
with uv, R, Dart, Ruby, Swift and a C++ compiler. Build the image once, and again after its Dockerfile
changes; then run any command in it, at the root of the repository:

```shell
tools/toolchains/image.sh build
tools/toolchains/image.sh run toolchain-versions
tools/toolchains/image.sh run cargo build --release -p rfqontrol-ffi -p rfqontrol-twin-ffi
tools/toolchains/image.sh run bindings/cpp/scripts/test.sh
tools/toolchains/image.sh run sh -c 'cd bindings/csharp && scripts/build-libraries.sh && dotnet test tests'
tools/toolchains/image.sh run sh -c 'cd bindings/java && scripts/build-libraries.sh && ./gradlew test'
tools/toolchains/image.sh run bindings/swift/scripts/test.sh
tools/toolchains/image.sh run bindings/r/scripts/test.sh
tools/toolchains/image.sh run bindings/dart/scripts/test.sh
tools/toolchains/image.sh run bindings/ruby/scripts/test.sh
tools/toolchains/image.sh run sh -c 'cd bindings/javascript && npm ci && npm run build && npm test'
```

A command runs as you, with the repository mounted. Cargo builds into `target/toolchains` there, apart from
what your machine built, and a language that loads a library finds those of the release build.

GitLab CI does not use this image. It tests each wrapper in the small image that its language publishes, in a
job named after it: `.gitlab-ci.yml` has their versions.

What rfqontrol sends to an instrument is guarded by a snapshot: each circuit of tergite-backend's corpus
(`tests/reference/backend_corpus`) compiles to the instructions it compiled to before, or is refused with
the same error, and `cargo test` fails when one does not. A change meant to change what is sent writes the
snapshot again, and says what changed in the changelog:

```shell
RFQONTROL_UPDATE_SNAPSHOTS=1 cargo test -p rfqontrol --test snapshots
```

Speed and memory are guarded by the performance suite: each stage's time over the corpus, the twin's runs of
20 CZs, and the memory each takes, against a baseline recorded on one machine. It fails if a measure is more
than a tenth worse. Run it by hand, before and after a change that may touch speed or memory, on the machine
the baseline was recorded on (an Apple M1 Pro), or record one of your own first into a file that
`RFQONTROL_PERF_BASELINE` names, with `RFQONTROL_PERF_RECORD=1`:

```shell
cargo test --release -p rfqontrol --test performance -- --ignored --nocapture
```

The twin's benchmarks measure more of it; run one before and after a change to the emulator or the twin,
with the name of one measurement to run only that one:

```shell
cargo bench -p rfqontrol-twin -- 'CZ chevron'
```

`crates/interface/c/include/rfqontrol.h` and `crates/twin/c/include/rfqontrol_twin.h` are
generated. After changing a C ABI, rewrite its header with
`RFQONTROL_UPDATE_HEADER=1 cargo test -p rfqontrol-ffi --test header`, or `-p rfqontrol-twin-ffi`.

`abi.json`, beside the `Cargo.toml` of each C ABI, is generated too: it is what the
[wrapper generator](./docs/src/reference/bindgen.md) read from the source. So is every folder named
`generated` under `bindings/`: the low layer of a language, written from `abi.json`. After changing a C ABI,
rewrite them all with
`RFQONTROL_UPDATE_BINDINGS=1 cargo test -p rfqontrol-bindgen --test generated`. If the generator stops at a
function it cannot classify, name its parameters by the conventions, or state what they are in the crate's
`bindings.toml`.

The tests of every wrapper build two schedules of every operation and compare them with `bindings/fixtures`. After
changing an operation, write those again in `bindings/python` with
`RFQONTROL_UPDATE_FIXTURES=1 uv run pytest tests/test_golden_schedules.py`.

The tests that compare a stage with its Python reference need Python; nothing else does. To run the cluster
tests against the dummy cluster of `qblox-instruments`:

```shell
uv run --python 3.12 --with qblox-instruments==1.4.2 tests/reference/qblox_dummy_server.py --port 5026
```

```shell
RFQONTROL_TEST_QBLOX_ADDRESS=127.0.0.1:5026 cargo test -p rfqontrol --test qblox_cluster \
    --test qblox_parameters --test qblox_run -- --test-threads=1
```

The driver of `qblox-instruments` is run against the emulator, on ports 25002, 25004 and 25006, by a test of the
Python bindings that is skipped where that package is not installed. After `cargo build --release`:

```shell
uv run --no-project --python 3.12 --with qblox-instruments==1.4.2 --with pytest \
    python -m pytest bindings/python/tests/test_qblox_instruments.py
```

`qblox-scheduler` is run on top of that driver, on the emulator and on the twin, by a script that takes the
same ports. After `cargo build --release`:

```shell
uv run --no-project --python 3.12 --with qblox-scheduler==1.1.1 --with qblox-instruments==1.4.2 \
    tests/reference/qblox_scheduler_run.py
```

The Qblox compiler is compared with `qblox-scheduler` on the fixtures in `crates/instruments/qblox/tests/fixtures`.
Each comes from a scenario in `tests/reference/scenarios/`: a timed schedule and a hardware configuration. After
adding or changing a scenario, regenerate the fixtures and commit them:

```shell
uv run --python 3.12 --with qblox-scheduler==1.1.1 tests/reference/qblox_compile_fixtures.py
```

Compilation to a timed schedule is compared with `qblox-scheduler` on the fixtures in
`crates/compiler/schedule/tests/fixtures`. A fixture is written from a scenario in
`tests/reference/gate_scenarios`: a schedule of gates and a device in `tests/reference/devices`. After adding or
changing a scenario, regenerate the fixtures and commit them:

```shell
uv run --python 3.12 --with qblox-scheduler==1.1.1 tests/reference/device_compile_fixtures.py
```

The OpenQASM 3 parser is compared with `openqasm3`, the Python reference parser, on the programs in
`tests/reference/programs/`. A file there is one program, or several cases, each after a line `//// name`. After
adding or changing a program, regenerate the trees in `crates/compiler/qasm/tests/fixtures` and commit them:

```shell
uv run --python 3.12 --with 'openqasm3[parser]==1.0.2' tests/reference/qasm_tree_fixtures.py
```

The emulator's assembler is compared with the one `qblox-instruments` ships, on the cases in
`tests/reference/q1asm/` and on every program of the Qblox compiler's fixtures. Its table of instructions,
`crates/twin/emulator/src/qblox/q1asm/table.rs`, and the cases in `forms.q1asm` are written by asking that
assembler what it takes. After adding a case, or changing the Qblox compiler's fixtures, regenerate the
fixture in `crates/twin/emulator/tests/fixtures` and commit it; for another version of
`qblox-instruments`, write the table again first:

```shell
uv run --python 3.12 --with qblox-instruments==1.4.2 tests/reference/q1asm_table.py
uv run --python 3.12 --with qblox-instruments==1.4.2 tests/reference/q1asm_fixtures.py
```

The emulator's sequencer processor is ported from tergite-twin's, and is compared with it on the programs
of `tests/reference/q1_timelines.py`. After changing them, write the fixture again from a checkout of
tergite-twin:

```shell
uv run --python 3.12 --with qblox-instruments==1.4.2 tests/reference/q1_timelines.py ../tergite-twin
```

The twin's chip is compared with tergite-twin's on `tests/reference/twin_chip.py` and
`tests/reference/coupler_chip.py` the same way:

```shell
uv run --python 3.12 --with qblox-instruments==1.4.2 --with scipy --with pydantic --with threadpoolctl \
    tests/reference/twin_chip.py ../tergite-twin
uv run --python 3.12 --with qblox-instruments==1.4.2 --with scipy --with pydantic --with threadpoolctl \
    tests/reference/coupler_chip.py ../tergite-twin
```

Whole programs are compared too: `tests/reference/twin_cluster.py` compiles those of
`crates/twin/twin/tests/data/cluster` with rfqontrol's Python package, built from this checkout, and runs
them on tergite-twin's own cluster. That needs the `qblox-instruments` tergite-twin takes. After changing a
program, or the chip, wiring or configurations beside them, write the fixture again:

```shell
uv run --python 3.12 --with qblox-instruments==1.3.1 --with scipy --with pydantic --with threadpoolctl \
    --with 'qcodes<0.57' --with ./bindings/python tests/reference/twin_cluster.py ../tergite-twin
```

### Layout

The folders show the architecture, so that the path from a program to an instrument can be read off the tree.

1. **Five parts, and the tools.** `crates/interface` is how a caller reaches the library: the Rust API and the
   C ABI, with the wrappers for other languages in `bindings/`. `crates/compiler` holds the pipeline's stages
   that know no instrument: the parser, then the schedule. `crates/instruments` holds a crate per instrument:
   compilation to it and its transport. `crates/libs` holds what every crate uses and none owns: the error
   type and the maths of gates. `crates/twin` is the twin, built on the library: emulated instruments, a chip
   behind them, its C ABI. `crates/tools` holds what is run while developing and is in no library: the wrapper
   generator.
2. **Follow the caller.** What a caller names directly is interface. What it reaches through the pipeline is
   compiler, or instruments once it knows an instrument. Plumbing that several crates share is a lib.
3. **Inward only.** The interface calls the compiler and the instruments; instruments call the compiler;
   both call libs; libs call nothing of ours. The twin knows the library by its C ABI or Rust API only.
4. **A folder holds one kind of thing, and so does a file.** A module that converts declarations does not
   also expand gates. A file past about a thousand lines of code is usually doing several things: split it
   along them, into a folder of modules named for each.
5. **Utils stay by their user.** A helper used in one module sits in it; once a second crate needs it, it
   moves to a lib.
6. **The root holds what tools look for there**, and the README, CONTRIBUTING, CHANGELOG and AGENTS. The
   design, the roadmap and the reference are in `docs/src/`; the Python references and their fixtures in
   `tests/reference/`.

| Task | Where |
| --- | --- |
| A statement of OpenQASM or OpenPulse | `crates/compiler/qasm`, then its conversion in `crates/compiler/schedule/src/convert/` |
| A gate or a timing rule | `crates/compiler/schedule` |
| A Qblox instruction or setting | `crates/instruments/qblox/src/compile/`; a command sent to the cluster in `src/run.rs` |
| A function of the C ABI | `crates/interface/c`, then its header, its `abi.json` and the Go and Python wrappers |
| What the wrapper generator infers or writes | `crates/tools/bindgen`, then [its reference](./docs/src/reference/bindgen.md) |
| A behaviour of an emulated instrument | `crates/twin/emulator` |
| A behaviour of the chip | `crates/twin/twin` |

### Code structure

The conventions are tergite-tuner's, so the two read alike. Code reads like an article: the overview first, the
detail below it.

1. **A function is a composition of functions.** A public function's body is a short sequence of calls, each to a
   function that does one thing and is named for it. Do not extract a step that would be a one-line function.
2. **Callees sit below their callers.** A file runs: constants, public items in the order a caller uses them,
   then private helpers in the order they are first called.
3. **A comment that labels a phase is a missing function.**
4. **Data is a plain struct or enum; state gets methods.** A syntax tree node, a schedule, an operation, a device
   or hardware configuration or a sequencer's program is a struct or enum with public fields and no behaviour. A
   connection to an instrument is a struct with methods. A struct that holds only what its single method needs is
   a function.
5. **Stateless behaviour is a module-level function**, taking explicit arguments. No trait with one
   implementation, and none used only to share behaviour.
6. **Dependencies arrive as arguments.** A function is given the device configuration, the hardware configuration
   or the value it needs.
7. **A library never takes over its host.** No `std::process::exit`, no printing, no signal handlers, no global
   mutable state, no write into the working directory. No panic crosses the C ABI: it is caught and returned as
   an error. Errors are the one error type in `error.rs`.
8. **One home per kind of thing.** Each crate knows only what the design says it knows: the parser nothing of
   instruments, the schedule nothing of any one instrument, an instrument's transport nothing of schedules.
   `unsafe` appears in `rfqontrol-ffi` and `rfqontrol-twin-ffi` only, and in the addons for JavaScript that
   are generated from them. Shared test helpers live in `tests/utils/`.
9. **Names are qblox-scheduler's** wherever it has one: operations, ports, clocks, acquisition protocols and
   configuration keys. Invent a name only for what it lacks.
10. **Protocol and physics constants are named once**, at the top of the module that owns them.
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
   done is in a helper below, or in a submodule once the helpers are a topic of their own. `join_bits` of the
   Qblox results is `find_bits`, then `get_bit_values` and `set_bit` for each bit.
4. **A file opens with what it offers**, and a folder with a doc comment saying what it is for, its parts
   declared in the order a reader needs them.
5. **A type is named for what it means**: `Schedule`, `Pulse`, `Acquisition`, not `Data`, `Info` or `Helper`.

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
    would not guess, or `unsafe`. A line or two in plain words, where it is used: "`'a`: the statements are
    borrowed from the program rather than copied".

**Where speed wins.** The twin's stepping of a state, `cell/stepping.rs` and `cell/loss.rs`, is written for speed
first, and each file says so at its top. Everything around it follows the rules above.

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
  module at the bottom of the file they test, or, once they outgrow the code, in a `tests.rs` beside it; tests
  of a crate's public API sit in its `tests/` folder.
- **License header** on every file: copy the block from a neighbouring module, and add a copyright line per
  contributing party. A file taken or ported from another project keeps its notices and says which file it was
  modified from.

### Documentation

- The documentation site is an [mdBook](https://rust-lang.github.io/mdBook/) in `docs/`. Preview it with
  `mdbook serve docs`.
- The documents at the root of the repository are included in the site, not copied into it.
- What a prototype learns from a reference library is written as a page under `docs/src/`.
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
- [the roadmap](./docs/src/roadmap.md) lists only what is left to do. The commit that finishes an item deletes it there, and one
  that finds or leaves a gap adds it.
- A change to how the parts fit updates [the design](./docs/src/design.md) in the same commit.
- Versions are `{year}.{month}.{patch}`, with no leading zeros, as Cargo requires. A release sets the version in
  the workspace `Cargo.toml` and in each wrapper's manifest, updates `Cargo.lock`, states the supported firmware
  range, and dates the `[Unreleased]` section.

### Releases

1. Set the version in the workspace's `Cargo.toml` (`[workspace.package]` and `[workspace.dependencies]`), and
   update `Cargo.lock`.
2. Turn the changelog's `[Unreleased]` section into `## [X.Y.Z] - <date>`, under a new, empty `[Unreleased]`.
3. Commit to `main`, tag it and push both to GitLab:

   ```shell
   git tag -a vX.Y.Z -m "rfqontrol X.Y.Z"
   git push gitlab main vX.Y.Z
   ```

The tag's pipeline fails if the tag is not `v` followed by the version in `Cargo.toml`. It publishes, to the
project's package registry and as a GitLab release of the tag, the wheel for Linux x86_64, the source
distribution, and the C libraries with their headers (`rfqontrol-X.Y.Z-x86_64-linux.tar.gz`). The release's
notes are the version's changelog section.

Pushing the tag to GitHub builds the same for Linux x86_64 and macOS arm64, and attaches it to a GitHub release.

Install the wheel by its URL:

```shell
pip install https://gitlab.quantum.chalmersnextlabs.se/api/v4/projects/ch-ahindura%2Frfqontrol/packages/generic/rfqontrol/X.Y.Z/rfqontrol-X.Y.Z-cp310-abi3-manylinux_2_28_x86_64.whl
```

A private project needs a token with the `read_api` scope. Download with it, then install the files:

```shell
curl --fail --location --header "PRIVATE-TOKEN: $GITLAB_TOKEN" --remote-name \
    https://gitlab.quantum.chalmersnextlabs.se/api/v4/projects/ch-ahindura%2Frfqontrol/packages/generic/rfqontrol/X.Y.Z/rfqontrol-X.Y.Z-cp310-abi3-manylinux_2_28_x86_64.whl
pip install ./*.whl
```
