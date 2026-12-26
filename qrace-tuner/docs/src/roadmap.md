# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is
pushed. Releases are tagged.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. What the
prototypes grow into is in [the design](./design.md).

What each prototype needs of rfqontrol, whose roadmap numbers its own:

| Here | Needs of rfqontrol |
| --- | --- |
| 15 | Its prototype 20: rfqontrol on real hardware. |

A node is finished when it tunes every chip in `tests/chips/` on the twin, and each
number it takes from tergite-tuner is sorted as [the design](./design.md#a-node) says: a default, worked out
from the device, or the node configuration's.

## Prototype 15: real hardware

A chip is tuned from rough values to a CZ. This is the first release meant for use.

- Compare each node's values with tergite-tuner's on the same chip, the same day.
- Time a full tune-up against tergite-tuner's. If programs written out are too slow, ask rfqontrol for a loop
  the instrument runs over a sweep.

## Code that is its own tutorial

A page on Rust to read before the code is one more document that is not read. The code is to be its own
tutorial for a reader who knows Python, as the code of an article that teaches sorting is: a function does one
thing, its name says which, and a larger step is a few of them put together.

- Rewrite each crate to that, behaviour and speed kept: the snapshots and the performance suite check it.
- Keep comments few and short, and only where Rust has what Python does not: a lifetime, the borrow checker, a
  trait, a pointer type, an `Option`, `unsafe`.
- Say so in `Readable code` of CONTRIBUTING and in AGENTS, in place of what they say of the page.
- Delete `docs/src/rust-for-python-readers.md` and the links to it.

## Open questions

Answers these prototypes wait on. None is a prototype.

- How CI fetches rfqontrol: it is a git dependency on one commit of CNL's GitLab, over SSH, which neither
  GitLab's nor GitHub's CI can reach without a deploy key or a token. Until rfqontrol is published, the
  checks run on a developer's machine.
- Who writes the seed file tergite-backend takes: this library, or its caller from `results.json`, which
  keeps tergite-tuner's shape, `inv_cm_opt` included.
- Whether a dataset must stay readable by tergite-autocalibration's tools, which read HDF5. Datasets are
  `.npy` files, which need no C library.
- Whether the device also comes out as a `qblox-scheduler` device configuration, for callers that run gates
  through rfqontrol's own transmon element. Needed by prototype 4.
- What `tof`, the time of flight, measures: tergite-tuner names the node and does not implement it.
- The Go module path, and how the wrappers are packaged: as rfqontrol answers them. Once rfqontrol's Go
  module is published and links a library it can find, the tuner's Go takes its `qblox.HardwareConfig`,
  `twin.Chip` and `twin.Wiring` themselves, as the Python package takes rfqontrol's.
- How each node's pulses are compared with tergite-tuner's, as timed schedules: its schedules made in Python
  and rfqontrol's of the same program, as fixtures, made with the quantify-scheduler in tergite-tuner's
  environment. Its `drag` gives the DRAG pulse the device file plays; the rest is not compared yet.
- Whether three states are read out where tergite-tuner's weighing puts them, `(|S0 - S1| + 2 |S1 - S2| +
  |S2 - S0|) / 4`. On a chip whose dispersive shift is wider than its resonator, it can pick the dip in 2,
  where 0 and 1 read alike: `three_transmons`' q1 is told apart 82% of the time, its others 98%.

## Later

- Repetitions the twin works out once. rfqontrol's twin no longer simulates a stretch whose populations
  have settled, but each shot still costs the emulator's and the twin's bookkeeping, in proportion to its
  pulses' samples: tergite_v8a's chain to `ramsey_correction` takes 185 s at tergite-tuner's 1024 and 37 s
  at 200, so the tests take 200. Needs rfqontrol.
- Port prototype 12's searches to tergite-tuner, whose nodes these follow.
- A search over `cz_parametrization`'s currents, so that a broad sweep costs little more than one current;
  the leads may be too flat over the currents for one.
- `coupler_dc_spectroscopy` stores no curve for about one coupler in seven swept over ±3 mA, with its
  qubits' pull: most cross their qubits and resonators twice or less there. A qubit sweep that follows the
  qubit, rather than a fixed span around its `f01`, would keep it to the crossings and pull more.
- Couplers whose currents reach each other's SQUIDs. A coupler node's rounds keep apart the couplers whose
  qubits are kept apart, which a coupler between them does, but a coupler's flux line can bias a coupler
  that no coupler joins to it. A node that measures the flux crosstalk between couplers would say which.
- A plot of each node, as a crate or a wrapper's module of its own, outside the library.
- A command line.
- Other elements than a fixed-frequency transmon with a tunable coupler.
- Other controllers, as rfqontrol gains them.
