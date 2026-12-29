# Contributing to qrace

**This project does not accept pull requests from the general public yet. Its core developers develop it.**

[Chalmers Next Labs AB](https://chalmersnextlabs.se) manages and maintains it on behalf of all contributors. Write to
contact@quantum.chalmersnextlabs.se.

Each component has a page of its own, for what differs there: [the control library's](./qrace-control/CONTRIBUTING.md),
[the tuner's](./qrace-tuner/CONTRIBUTING.md), [the backend's](./qrace-backend/CONTRIBUTING.md) and
[the SDK's](./qrace-sdk/CONTRIBUTING.md).

## Layout

| Folder | What is in it |
| --- | --- |
| `qrace-control` | The control library: compiles OpenQASM 3 and plays it on instruments. The twin, a simulated chip |
| `qrace-tuner` | The tuner: calibrates qubits and couplers through the control library |
| `qrace-backend` | The backend: takes jobs over HTTP and runs them on a chip |
| `qrace-sdk` | The SDK: builds, draws, simulates and sends circuits |
| `qrace` | The Rust crate that gathers the libraries, each behind a feature |
| `tools` | What checks all of them |

## The components stay apart

Each is a Cargo workspace with a `Cargo.lock` of its own, and could be moved out tomorrow. One uses another only as a
dependency that its `Cargo.toml` or `pyproject.toml` names, and through its public API. No source, script or test
names a path into another's folder. These are the dependencies there may be:

| Component | May depend on |
| --- | --- |
| `qrace-control` | none |
| `qrace-tuner` | `qrace-control` |
| `qrace-backend` | `qrace-control`, `qrace-tuner` |
| `qrace-sdk` | `qrace-control` |
| `qrace` | `qrace-control`, `qrace-tuner`, `qrace-sdk` |

The backend and the SDK meet over HTTP only. `uv run --project tools tools/check_boundaries.py` checks all this.

## Languages

What a component learns to do, it learns in all ten languages. [`capabilities.toml`](./capabilities.toml) lists what each
does and the test that shows it, by the same name in every language; add to it what a user would miss. This fails when a
language lacks the test:

```shell
uv run --project tools tools/check_capabilities.py
```

## Versions

All components have one version, `{year}.{month}.{patch}` without leading zeros. A script checks that every manifest and
page states it, and gives them all the next one:

```shell
uv run --project tools tools/version.py
uv run --project tools tools/version.py <new version>
```

After that, `cargo check` in each component updates its `Cargo.lock`, and the tests of the generated layers say how to
write those again.

## Tests

One command finds what a change can break and runs only that:

```shell
uv run --project tools tools/affected                     # what differs from main, and what tests that needs
uv run --project tools tools/affected --run               # runs its Rust tests
uv run --project tools tools/affected --run --languages   # and those of the other languages
```

- A crate's tests run when its code changes, or the code of a crate it is built on, in any component.
- A test program that changes runs alone.
- A file that is not code runs the tests that name it or its folder, in its component and in those built on it.
- All ten languages of a component run when its C functions change. When only the Rust behind them does, Python runs.
- Whole tune-ups, and the few tests that are ignored for their length, run with `--everything`.

GitLab runs the same: `tools/affected` writes its pipeline. What takes long waits there for someone to press its
button, and so do the languages other than Python when all ten are due. A pipeline started by hand, or by a tag, runs everything. Nothing runs on a
schedule.

Rust, [uv](https://docs.astral.sh/uv/) and Docker are all it takes. The backend's HDF5 also needs CMake. Each other
language has an image, built once on one that they share, and one script in each component that checks all of it:

```shell
tools/toolchains/image.sh build ruby
tools/toolchains/image.sh run ruby qrace-sdk/bindings/ruby/scripts/check.sh
```

`image.sh run` runs a command in the folder it is called from. On a Mac, run one at a time in a checkout: Docker ignores
there the locks that keep Cargo's builds apart.

GitLab's jobs start in the same images, so that they download no tools. After a change to `tools/toolchains/Dockerfile`,
write the new name of the shared image, which `image.sh name base` prints, in `.gitlab-ci.yml` and `.gitlab/checks.yml`,
and publish the images before you push, on a computer with an x86_64 processor, as the runners have:

```shell
tools/toolchains/image.sh push
```

Finished libraries are in the `target` folder of a component, or in `target/toolchains` when an image builds them.
What Cargo makes on the way is in `target/build`, shared by all.
