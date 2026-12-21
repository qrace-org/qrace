# Roadmap

What is left to do. Development is a series of prototypes, each more capable than the last. A prototype is
working software: it runs end to end, has automated tests, is shown working, and is
pushed. Releases are tagged.

The commit that finishes an item deletes it here; one that finds or leaves a gap adds it. The design the
prototypes grow into is in [DESIGN.md](./DESIGN.md).

What each prototype needs of rfqontrol, whose roadmap numbers its own:

| Here | Needs of rfqontrol |
| --- | --- |
| 15 | Its prototype 20: rfqontrol on real hardware. |

A node is finished when it tunes every chip in `tests/chips/` on the twin, and each
number it takes from tergite-tuner is sorted as [the design](./DESIGN.md#a-node) says: a default, worked out
from the device, or the node configuration's.

## Prototype 14: a coupler's curve from its qubits' pull

`coupler_dc_spectroscopy` stores a curve for more couplers, and never another curve. Today it fits only the
crossings, and refuses about one coupler in three swept over ±3 mA: most cross their qubits fewer than four
times, or fit two curves. Between the crossings, the coupler pulls each qubit by about its coupling squared
over their detuning, several MHz on the test chips: the qubit's frequency over the currents holds the
curve's shape. tergite-autocalibration measures the qubits' spectroscopy over the currents for their
crossings only.

- `coupler_anticrossing` and `qubit_spectroscopy_vs_current` store each qubit's frequency at each current,
  where its peak is found.
- `coupler_dc_spectroscopy` fits the crossings and the qubits' frequencies together: each qubit as the
  branch of its avoided crossing with the coupler, its frequency and coupling fitted, robust to a peak taken
  on the other branch near a crossing. The pull fixes the curve's current and period, the crossings its
  top and offset. On the twin, the pull alone gives both chips' current within 2 µA and tergite_v8a's period
  within 0.1%, at tergite-tuner's 6 MHz span.
- Over couplers of many tops, periods and currents: more curves stored than from the crossings alone, and
  none wrong.

## Prototype 15: real hardware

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

- Repetitions the twin works out once. rfqontrol's twin no longer simulates a stretch whose populations
  have settled, but each shot still costs the emulator's and the twin's bookkeeping, in proportion to its
  pulses' samples: tergite_v8a's chain to `ramsey_correction` takes 185 s at tergite-tuner's 1024 and 37 s
  at 200, so the tests take 200. Needs rfqontrol.
- Port prototype 12's searches to tergite-tuner, whose nodes these follow.
- A search over `cz_parametrization`'s currents, so that a broad sweep costs little more than one current;
  the leads may be too flat over the currents for one.
- `coupler_dc_spectroscopy` stores no curve for about one coupler in three swept over ±3 mA: most cross
  their qubits fewer than four times there, or fit two curves. Measuring the qubits' crossings over the
  sweep, as tergite-autocalibration does, would tell more.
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
