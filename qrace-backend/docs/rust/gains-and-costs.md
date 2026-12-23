# What moving to Rust gained and cost

The backend was rewritten from Python into Rust in 2027.02.0-rc.0. This page records what that
gained, in numbers where they were measured, and what it cost. The behaviour of the two was
compared before the Python was removed; that record is [parity.md](./parity.md).

Unless a figure says otherwise, the Python backend is 2027.01.0-rc.3, the Rust one is
2027.02.0-rc.0, and both ran on an Apple M1 Pro (8 cores, 16 GB) with macOS 27.3.

## In short

The case for the move is resources and speed. Serving two devices, the backend takes a tenth of
the memory (75 MB against 796 MB), starts 110 times as fast, returns a job's result in 22 to
35 % less time and runs 29 to 39 % more jobs a second. The API alone takes an eighth of the
memory (15 MB against 126 MB) and takes a job's upload in under a third of the time. It installs
as one 25 MB binary instead of 176 MB of Python packages and an interpreter. What it cost is
Python as the reference to compare against, the team's knowledge of the code, and more
third-party code and build resources.

## Gains

### Speed and memory

Each backend serving a real-device config (`system_test`) and a simulated qubit (`sim_1q`),
with a mock MSS, medians of five runs ([parity.md](./parity.md#performance)):

| Figure | Python | Rust | Change |
| --- | --- | --- | --- |
| start until every worker is ready | 5.57 s | 0.05 s | 110 times as fast |
| memory of its processes, idle | 796 MB | 75 MB | a tenth |
| memory of its processes, after the jobs | 816 MB | 105 MB | an eighth |
| `system_test` upload to result, p50 | 84.4 ms | 59.6 ms | 29 % less |
| `system_test` upload to result, p95 | 95.8 ms | 61.8 ms | 35 % less |
| `system_test` queued jobs a second | 17.6 | 24.4 | 39 % more |
| `sim_1q` upload to result, p50 | 111.8 ms | 87.0 ms | 22 % less |
| `sim_1q` queued jobs a second | 12.4 | 16.0 | 29 % more |

The API alone, `python -m main serve` against `bcc serve` on the same two devices, with no
workers, medians of five runs of [api_perf.py](./api_perf.py):

| Figure | Python | Rust | Change |
| --- | --- | --- | --- |
| start until `/health` answers | 1.77 s | 0.05 s | 35 times as fast |
| memory, idle | 126 MB | 15 MB | an eighth |
| memory, after 300 requests | 129 MB | 19 MB | a seventh |
| `GET /health`, p50 | 0.46 ms | 0.26 ms | 43 % less |
| a job's upload, p50 | 3.19 ms | 0.92 ms | 71 % less |

Checking an upload takes 1.4 to 2.8 times less time a circuit, and preprocessing it 1.4 to 2.7
times less: least on circuits of 200 layers, most on pulse-level ones.

As starting takes 5.5 s less, so does every restart: after a crash, an upgrade or a config
change.

### Size

| Figure | Python | Rust |
| --- | --- | --- |
| what is installed | a 176 MB virtualenv, plus a Python 3.13 interpreter | one 25 MB binary |
| the deb | | 12.9 MB (amd64), 12.0 MB (arm64) |
| packages it brings in at run time | 78 | none beyond glibc: all are linked into the binary |

### Behaviour

- A register of 64 or more classical bits reads as the right hex. Python summed shots in
  `int64`, so 64 ones read as `-0x1`.
- A preprocessed job is kept as JSON, not a pickle, so reading a file in the backend's folders
  can no longer run code.
- Every request, config and setting is checked once, into types. Where Python logged a bare
  exception, such as a `KeyError`, Rust reports a message saying what is wrong.
- One process serves requests on every core, with no global interpreter lock, so the
  `--workers` processes Python needed have nothing to do.

## Costs

### Python as the reference to compare against

The comparisons in [parity.md](./parity.md) ran the two backends side by side. With the Python
removed, they can only be run again by checking out commit 5b8b69d. What keeps the behaviour
fixed from now on are the references recorded from Python in `tests/fixtures/reference` and the
Rust tests, 423 against Python's 1172.

### Knowing the code

The Python was code the team had written, read and fixed for years. Its replacement is new:
22,341 lines of Rust, and 13,679 of tests, written over one day in 71 commits. Fewer of the
people who run the lab can change Rust than Python, and a change can no longer be made by
editing a file on the machine: every fix is a rebuild and a release.

### Interrupting a stage

Python interrupted a stage that ran past its time limit, with `SIGALRM`, and carried on. Rust
cannot stop a thread from outside, so the worker fails the job and exits, and is started again.
The job fails as it did; what is lost is the worker's state, such as its connections to the
instruments, which it makes again as it starts.

### Third-party code

The binary is built from 377 crates, 10 of them rfqontrol's and rfqontrol-tuner's, against the
101 packages Python locked, 78 of them used at run time. Each is code to keep up to date and to
watch for advisories. One has an advisory with no fix: `rsa` 0.9 does not take constant time
over its private key (RUSTSEC-2023-0071). The known attack needs the key to decrypt what an
attacker sends, and the backend only signs with it, but the advisory stays until the crate is
fixed or replaced. Python signed with `cryptography`, which uses OpenSSL.

### Building and testing

| Figure | Python | Rust |
| --- | --- | --- |
| install, or release build, from cold | 72 s | 103 s |
| test suite | 59 s, and 19 s for the real-time tests | 75 s to build, 75 s to run |
| build cache | the 176 MB virtualenv | 5.5 GB target folder |

From cold, building and testing take 4.2 minutes against Python's 2.5, though Python too
compiled rfqontrol and rfqontrol-tuner from Rust. Memory was the harder limit: linking the tests
ran out of it on an 8 GB machine until dependencies kept only line tables of debug info.
