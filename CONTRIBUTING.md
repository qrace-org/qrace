# Contributing to qrace

**This project does not accept pull requests from the general public yet. Its core developers develop it.**

[Chalmers Next Labs AB](https://chalmersnextlabs.se) manages and maintains it on behalf of all contributors. Write to
contact@quantum.chalmersnextlabs.se.

Each component has a page of its own, for what differs there: [the control library's](./qrace-control/CONTRIBUTING.md),
[the tuner's](./qrace-tuner/CONTRIBUTING.md) and [the SDK's](./qrace-sdk/CONTRIBUTING.md).

## Layout

| Folder | What is in it |
| --- | --- |
| `qrace-control` | The control library: compiles OpenQASM 3 and plays it on instruments. The digital twin of the instruments, the wiring and the chip |
| `qrace-tuner` | The tuner: calibrates qubits and couplers through the control library |
| `qrace-sdk` | The SDK: builds, draws, simulates and sends circuits. Its Rust crate, `qrace`, has the other libraries too, each behind a feature |
| `docs` | The documentation's site, with a link to each component's own pages |
| `tools` | What checks all of them, and what draws the documentation's drawings |
| `plans` | What is planned in detail, for items of the roadmap that are too long for it |

## The components stay apart

Each is a Cargo workspace with a `Cargo.lock` of its own, and could be moved out tomorrow. One uses another only as a
dependency that its `Cargo.toml` or `pyproject.toml` names, and through its public API. No source, script or test
names a path into another's folder. These are the dependencies there may be:

| Component | May depend on |
| --- | --- |
| `qrace-control` | none |
| `qrace-tuner` | `qrace-control` |
| `qrace-sdk` | `qrace-control`, and the crate `qrace` alone also `qrace-tuner` |

`uv run --project tools tools/check_boundaries.py` checks all this.

What one calls from a program is here. What one starts and leaves running, as a server, is in the application
[qrace-cloud](https://github.com/qrace-org/qrace-cloud), which uses these components as anybody does: from their packages.

## Languages

What a component learns to do, it learns in all ten languages. [`capabilities.toml`](./capabilities.toml) lists what each
does and the test that shows it, by the same name in every language; add to it what a user would miss. This fails when a
language lacks the test:

```shell
uv run --project tools tools/check_capabilities.py
```

## Notices

Every package has the licence and [NOTICE](./NOTICE), which holds the notices of the code that qrace is derived from and of
the libraries it is built with. Write it again when a `Cargo.lock` changes, or its CI fails:

```shell
uv run --project tools tools/notices/write_notice.py
```

The notices of code that you port go in `tools/notices/own.txt`. `tools/release/check_notices.py` looks into the packages of
a release.

## Versions

All components have one version, `{year}.{month}.{patch}` without leading zeros. A script checks that every manifest and
page states it, and gives them all the next one:

```shell
uv run --project tools tools/version.py
uv run --project tools tools/version.py <new version>
```

After that, `cargo check` in each component updates its `Cargo.lock`, and the tests of the generated layers say how to
write those again.

## Releases

`.github/workflows/release.yml` makes a release on GitHub, for the tag `v<version>`:

1. Give all components the version with `tools/version.py`, and its changes a section in the changelog. Merge that to `main`.
2. On GitHub, "Run workflow" builds the packages, and publishes nothing. It tries each on
   every system that it is for. GitHub has few Macs, so it leaves macOS out unless you tick it, and the packages for several
   systems then lack its libraries. Try macOS on a Mac before you push a tag:
   `tools/release/build.sh dist`, then the scripts that `.github/workflows/build.yml` runs after it.
3. Push the tag. It tests what changed since the last commit that a release tested, and builds for all systems at the same
   time. If no Mac is free, choose "Re-run failed jobs".
   Then the Python packages go to TestPyPI if the repository's variable `SHOULD_PUBLISH_TO_STAGING` is `true`, and to PyPI if
   `SHOULD_PUBLISH_TO_PROD` is, which a release needs. Their tokens are the secrets `TEST_PYPI_API_TOKEN` and
   `PYPI_API_TOKEN`. The other packages are attached to the release, and
   [some go to registries](#registries-of-the-other-languages).
4. If a job fails, choose "Re-run failed jobs". "Re-run all jobs" would build other files under the same version, which PyPI
   refuses once it has the first. If the code is at fault and nothing is published yet, mend it and replace the tag, which
   stops what still runs of it. Once a registry has the version, take the next one.

The tag `v<version>-rc.<number>` makes a candidate, in the same way: the packages have its version too, and go where a
release's go, but to no registry other than PyPI. (R knows no candidates: its packages have the version without `-rc`.) It is a pre-release on GitHub and
PyPI, its section in the changelog needs no date, and the documentation leaves it out.

The scripts in `tools/release` do the work, so that it can be tried without GitHub:

```bash
tools/release/build-linux.sh dist
tools/toolchains/image.sh run java tools/release/pack.sh java dist
tools/release/check-crates.sh
```

### Registries of the other languages

A release goes to a registry once the repository's variable for it is `true`. Before that, someone with the registry's account
does what is in the last column. Where it says "publisher", tell the registry of the owner `qrace-org`, the repository `qrace`
and the workflow `release.yml`: it then takes packages from that workflow, and there is no token to keep.

| Registry | Variable | To do first |
| --- | --- | --- |
| NuGet | `SHOULD_PUBLISH_TO_NUGET` | Add a trusted publisher for the organization, and the variable `NUGET_USER` with the name of the account that added it |
| RubyGems | `SHOULD_PUBLISH_TO_RUBYGEMS` | Add a pending publisher for each of `qrace`, `qrace-control` and `qrace-tuner`, and the variable `RUBYGEMS_OWNER` with the account's id, which that page shows |
| Maven Central | `SHOULD_PUBLISH_TO_MAVEN` | Make a token, for the secrets `MAVEN_CENTRAL_USERNAME` and `MAVEN_CENTRAL_PASSWORD`; and a GPG key, for `MAVEN_SIGNING_KEY` (`gpg --armor --export-secret-keys`) and `MAVEN_SIGNING_PASSPHRASE`. Send its public half to `keys.openpgp.org` |
| crates.io | `SHOULD_PUBLISH_TO_CRATES` | Publish the first version with a token of the account in `CARGO_REGISTRY_TOKEN`, from a checkout of the tag: `uv run --project tools tools/release/publish_crates.py <checkout>`. If it stops, run it again. Then add a publisher to each of `qrace-control`, `qrace-twin`, `qrace-tuner` and `qrace` |
| pub.dev | `SHOULD_PUBLISH_TO_PUB_DEV` | Publish the first version of each package with `dart pub publish`, from the release's files, and give it to the publisher `tergite.se`. Then allow the workflow, with the tag pattern `v{{version}}` |

npm has no job yet.

### The repositories of Go and Swift

Go and Swift fetch a package from a repository with nothing else in it: [qrace-go](https://github.com/qrace-org/qrace-go) and
[qrace-swift](https://github.com/qrace-org/qrace-swift). A release makes all that they hold, so change it here and never there:

- the packages are those of each component's `bindings`,
- the README, the CONTRIBUTING page, the tests and the CI are in `tools/release/<language>/repository`,
- the pages in `docs`, the examples and the changelog are made from those here. An entry of the changelog that is about other
  languages, by the words it starts with, is left out.

qrace fetches nothing from the two: its tests use the code that is here. Nor do the tests and the CI of the two run a script of
qrace.

To see what they will hold, run `uv run --project tools tools/release/write_repository.py go|swift <empty folder>`.

Once the variable `SHOULD_PUBLISH_TO_REPOSITORIES` is `true`, each release and candidate commits it to both, with a signed tag.
"Run workflow" of `repositories.yml` does it for the latest, if it is out already. It pushes to GitHub only. It needs
three SSH keys without a passphrase, made for this alone, as secrets. Add the deploy keys on the settings page of each
repository: one that is added with `gh` may not push the repository's workflows.

| Secret | Its public half |
| --- | --- |
| `QRACE_GO_DEPLOY_KEY` | A deploy key of qrace-go that may write |
| `QRACE_SWIFT_DEPLOY_KEY` | A deploy key of qrace-swift that may write |
| `REPOSITORIES_SIGNING_KEY` | A signing key of the GitHub account that has the email of the release's commit, or GitHub shows the tags as unverified |

To do it by hand, download the release's files into one folder, and give each archive to
`uv run --project tools tools/release/publish_to_repository.py <archive> <clone>`. It commits and tags, and says how to push.

A tag that is pushed can never be moved, as Go's servers and the computers of Swift's users keep what they were given. It starts
the repository's own `release.yml`, which fetches the package by its public address on Linux and macOS, runs two examples with it,
and then makes the release's page. `tests.yml` runs the repository's tests. If one fails, the package is out all the same: mend it
with a new version.

- **Go's tag** of 2027.1.8 is `v0.2701.8`: from 2 on, Go wants the first number of a version in every import, and
  with a year there they would all change each January.
- **Swift's C libraries** stay in the release, as `<library>-<version>.artifactbundle.zip`. The package names them with their
  checksums, which the script compares, so never replace them in a release.

## Commits, changelog and roadmap

- One logical change per commit, with its tests, its documentation and its entry in the changelog.
- A commit message has a subject in the imperative, 72 characters at most, and, when the reason is not obvious, a body that
  says why. No attribution footers.
- Every change that a user or an operator notices gets an entry in [CHANGELOG.md](./CHANGELOG.md) under `[Unreleased]`, in
  `Added`, `Changed` or `Fixed`. It starts with the component, and says in one or two sentences what changed and what one
  would have hit before. The reasoning goes in the commit's body.
- [ROADMAP.md](./ROADMAP.md) lists only what is left to do. The commit that finishes an item deletes it there, and one that
  finds or leaves a gap adds it. A long item has a page in `plans`, which goes with it.

## Documentation

One [mdBook](https://rust-lang.github.io/mdBook/) in `docs` holds all pages. Those of a component are in its own folder, and
`docs/src` has a link to each. Write for a reader who is new to it: short sentences, one idea in a paragraph, and an example
where it helps.

```shell
mdbook serve docs                                    # shows it while you write
mdbook build docs && python3 tools/book/check_links.py
uv run --project tools tools/drawings                # draws the drawings again
uv run --project tools tools/check_capabilities.py --write   # and lists again what each language does
```

- **Links** name the file they lead to, as GitHub follows them. `tools/book/prepare.py` makes them links of the site.
- **Drawings** are written in Python, in `tools/drawings`, and never by hand. Show one with
  `![what it shows](drawings/name.svg)` on a line of its own.
- **The logo** is `docs/src/logo.svg`. The README and the site use that one file.
- **The tutorial's commands are run by a test**, `tools/installed/check.sh`: the blocks marked `shell` are run, and those
  marked `text` are only shown.
- **`docs/publish.sh <version>`** adds the built book to the site as a version. Those before it stay, and the menu leads to
  each. Build a release with `QRACE_DOCS_REVISION=v<version>`, so that its links to the repository lead to that release.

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

GitLab and GitHub run the same: `tools/affected` writes their jobs. What takes long, and the languages other than Python
when all ten are due, wait in GitLab for someone to press their button, and on GitHub for "Run workflow". A pipeline started
by hand, or by a tag, runs everything. Nothing runs on a schedule.

Rust, [uv](https://docs.astral.sh/uv/) and Docker are all it takes. Each other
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
