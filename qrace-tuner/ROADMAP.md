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

A coupler is brought up from a design value of its current to the current it parks at, as
tergite-autocalibration does, whose `initial_parking_current` is a first guess and whose
`cz_parametrization` stores the current of its best point as `parking_current`. tergite-tuner, cut from it
for recalibration, kept `cz_parametrization`'s current axis and its pick, but sweeps one current and dropped
the SQUID fit and `zz_coupling`; this library reads the current and stores none. Nothing of the chip is
known beforehand but design values, which only start the search: the tuner measures the rest.

- `coupler_dc_spectroscopy`: the coupler's SQUID curve, `fmax`, `Ic`, `I0` and `offset`, tergite-
  autocalibration's model, fitted through the crossings the coupler's spectroscopy nodes stored.
  tergite-autocalibration measures its own sweep of both, and takes a resonator's crossing at the
  resonator's frequency. A resonator also jumps where the coupler crosses its qubit: the fit takes each
  resonator's crossing at whichever frequency leaves no crossing within the resonators' sweep that the
  sweep did not find. On two_transmons both readings fit exactly, one with a coupler 1.8 GHz higher.
- `cz_parametrization` sweeps the coupler's current around `parking_current`, by `current_span` and
  `current_points`: one current by default, as tergite-autocalibration's; its fine and broad sweeps are
  10 µA in 6 currents and about 90 µA in 14. It stores the current whose best lead, averaged with its
  neighbours', is highest as `parking_current`, where tergite-autocalibration keeps the best of all,
  which over a plateau is the shots' noise; and the coupler's frequency there, if fitted, as
  `coupler_frequency`. Its search measures each frequency it flags at every current, as tergite measures
  every frequency at each.
- A coupler parked elsewhere moves its qubits: the session calibrates them again there before the nodes
  after, where tergite-autocalibration does it in its next run.
- `zz_coupling`: the qubits' ZZ, by the control qubit's Ramsey with the target in 0 and in 1, at the
  currents of tergite-autocalibration's fine sweep around `parking_current`, storing the ZZ at it.
- On every test chip with a coupler, from a parking current 40 µA off: the current found gives a CZ that
  benchmarks.

Later: a search that measures a part of the currents as well, so that a broad sweep costs little more than
one current; the leads may be too flat over the currents for one.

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
