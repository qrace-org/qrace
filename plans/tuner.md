# Plan: nodes as data in the tuner

An item of [the roadmap](../ROADMAP.md), with a release of its own: a node is a text, so that a program in any language adds
one. [qrace-cloud](https://github.com/qrace-org/qrace-cloud) builds on it, for users who calibrate a chip there.

Whoever takes a step reads this page, [CONTRIBUTING.md](../CONTRIBUTING.md) and
[the tuner's](../qrace-tuner/CONTRIBUTING.md).

## How it is today

| | | Where |
| --- | --- | --- |
| Own nodes | In Rust only, with `Graph::add_node`. The program is data, its sweep and its analysis are functions | `qrace-tuner/crates/tuner/src/nodes/mod.rs` |

## Nodes as data

A node becomes two texts, one with its data and one with its program, for the tuner's own 36 as for a caller's:

```toml
name = "my_rabi"
element = "qubit"
program = "my_rabi.qasm"
after = ["qubit_01_spectroscopy"]
needs = ["clock_freqs:f01", "rxy:duration"]
repetitions = 1024

[settings]
amplitude_max = 0.9
amplitude_points = 61

[sweeps.mw_amplitudes]
from = 0.002
to = "amplitude_max"
points = "amplitude_points"

[analysis]
fit = "cosine"
fixed = { phase = 3.141592653589793 }
max_error = { frequency = 0.05 }
min_signal_to_noise = 3

[store]
half_period = "rxy:amp180"
```

- **`element` is one kind, `qubit` or `coupler`, and not a list.** It says how the program is written: for a qubit it drives and
  reads one, for a coupler it needs two qubits and a current. A node for both would be two programs. Which qubits it runs on is
  another question, and a list of the run.
- **Sweeps** are `values`, `from`, `to` and `points`, or `around`, `span` and `points`, where `around` names a field of the chip's
  state. A number can be the name of a setting. There are no formulas.
- **Fits** are the models in `crates/tuner/src/fit/models`, a peak and a dip. Each says by name what it finds, as `half_period`
  of a cosine. What lies outside the sweep counts as not found.
- **`builtin`** in place of `fit` names an analysis in Rust. The benchmarks and the discrimination of states keep theirs, as no
  list of fits describes them. The same word stands for the other parts that are algorithms: a sweep, the further inputs of a
  program (`get_inputs`), and a coupler's currents with the search over them (`Search`).
- **The other fields of `Node` are data already**, and get a key each: `outer_sweeps` with `outer_fields`, `reads_from`,
  `keeps_shots` and `keeps_fields`.
- **`element` has a third kind for the tuner's own nodes**, `coupler_fit`: one that measures nothing, and fits what other nodes
  stored.
- **`caller`** in place of `fit` leaves the analysis to whoever drives the tuner. The run then gives an event with the data, and
  waits for the fits or for word that there are none. It fits the C ABI, which gives events and calls nothing of the caller's.
- **`store`** may name only fields that nodes of the tuner store.
- **The tuner lists the builtins that a caller's node may name**, each with what it needs. A node that names another is refused.
- **A text that is wrong is refused** with its line and the reason, before anything runs.
- `Graph` owns its nodes, in place of `&'static Node`, and reads them from text. `add_node` is in all ten languages, with a test
  in each.

The move changes no result: the comparisons with recorded data and the tune-ups of the twin stay as they are and pass.

**Done when** all 36 nodes are read from texts, those with algorithms by `builtin`, with the results of before, and `my_rabi`
above is added and run in every language.

## Chosen here, and open to change

- A node's text says `after` for what the code calls `depends_on`.
