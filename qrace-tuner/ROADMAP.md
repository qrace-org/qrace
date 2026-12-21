# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is
pushed. Releases are tagged.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

What each prototype needs of rfqontrol, whose roadmap numbers its own:

| Here | Needs of rfqontrol |
| --- | --- |
| 14 | Its prototype 20: rfqontrol on real hardware. |

A node is finished when it tunes every chip in `tests/chips/` on the twin, and each
number it takes from tergite-tuner is sorted as [the design](./DESIGN.md#a-node) says: a default, worked out
from the device, or the node configuration's.

## Prototype 12: couplers from Python and Go, and searches that measure less

A coupler is tuned from Python and Go, and its slowest nodes measure a part of their grid.

- A Python script and a Go program find a coupler's crossings on the twin.
- The coupler's sweeps of current and `cz_parametrization`'s of frequency measure a part of their grid,
  by each of three strategies, each compared with the whole grid on every test chip for what it finds, the
  points it measures and its time: a coarse grid refined where the analysis needs more; the coupler's SQUID
  curve fitted from a few currents, predicting its crossings and the CZ's frequency so that only their
  neighbourhoods are measured; and adaptive sampling, its step following how fast each level moves. The
  best is the default; the whole grid stays a setting.

## Prototype 13: a coupler's parking current

A coupler is brought up from its crossings to the current it parks at, as tergite-autocalibration does.
tergite-tuner, cut from it for recalibration, kept `cz_parametrization`'s current axis and its pick over it,
but sweeps one current, the configuration's `initial_parking_current`, and dropped the SQUID fit and
`zz_coupling`; this library reads the current and stores none.

- `coupler_dc_spectroscopy`: the coupler's SQUID curve, `fmax`, `Ic`, `I0` and `offset`, fitted through the
  crossings the coupler's spectroscopy nodes find, each at the frequency it crosses, as
  tergite-autocalibration's.
- `cz_parametrization` sweeps the coupler's current around its parking current as well, finely or broadly
  as tergite-autocalibration's can, and stores the current of the best point as `parking_current`, with the
  coupler's frequency there from its curve. Its search measures a part of the three sweeps.
- `zz_coupling`: the qubits' ZZ over currents around the parking current, as tergite-autocalibration's.
- The first parking current worked out from the coupler's curve where the configuration gives none.
- On every test chip with a coupler, from rough values: the current found gives a CZ that benchmarks.

## Prototype 14: real hardware

A chip is tuned from rough values to a CZ. This is the first release meant for use.

- Compare each node's values with tergite-tuner's on the same chip, the same day.
- Time a full tune-up against tergite-tuner's. If programs written out are too slow, ask rfqontrol for a loop
  the instrument runs over a sweep.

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
- The Go module path, and how the wrappers are packaged: as rfqontrol answers them.
- How each node's pulses are compared with tergite-tuner's, as timed schedules: its schedules made in Python
  and rfqontrol's of the same program, as fixtures, made with the quantify-scheduler in tergite-tuner's
  environment. Its `drag` gives the DRAG pulse the device file plays; the rest is not compared yet.
- Whether three states are read out where tergite-tuner's weighing puts them, `(|S0 - S1| + 2 |S1 - S2| +
  |S2 - S0|) / 4`. On a chip whose dispersive shift is wider than its resonator, it can pick the dip in 2,
  where 0 and 1 read alike: `three_transmons`' q1 is told apart 82% of the time, its others 98%.

## Later

- Repetitions the twin works out once: it plays each shot, so a sweep costs its points times its
  repetitions. tergite-tuner's 1024 make its chip's qubit spectroscopy take two minutes, so the tests take
  200.
- Port prototype 12's searches to tergite-tuner, whose nodes these follow.
- The crossings of a coupler whose SQUID's period is short, a third of the sweep, depend on the noise:
  the analysis gathers a resonator's jumps into groups 10 steps wide, as tergite-tuner's 0.5 mA, about
  the distance between such a coupler's crossings, so a jump more or less moves a crossing by half a
  period, from one run of the grid to the next as from a search. Groups from the coupler's curve would
  not.
- A capture whose repetitions the instrument averages, from rfqontrol. Each repetition of each point is a
  bin of its own today, and a module holds 3,000,000: ten qubits on a feedline, 91 points and 1024
  repetitions take 931,840.

- A plot of each node, as a crate or a wrapper's module of its own, outside the library.
- A command line.
- Other elements than a fixed-frequency transmon with a tunable coupler.
- Other controllers, as rfqontrol gains them.
