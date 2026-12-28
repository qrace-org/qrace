# randomized_benchmarking

Measures the fidelity of each qubit's Cliffords, and of one gate interleaved with them. It runs after
`ro_amplitude_three_state_optimization`, and reads out at its three-state readout,
`extended_clock_freqs:readout_3state_opt` and `measure_3state_opt:pulse_amp`.

## What it measures

Single shots after random sequences of [Cliffords](../reference/clifford.md), each ending in the element
that undoes it, so that a qubit without error ends in 0. A sequence of each length is drawn from each seed,
and each Clifford is played as its turns, `rxy(theta, phi)`:

```qasm
reset q[element];
int turn = int(rxy_starts[element, point]);
while (turn < int(rxy_ends[element, point])) {
    rxy(rxy_thetas[element, turn], rxy_phis[element, turn]) q[element];
    turn += 1;
}
measured[element * points + point] = measure q[element];
```

Each seed, interleaved gate and length is a run, where tergite-tuner plays a seed's lengths in one. With a
gate interleaved, each Clifford is followed by it. The dataset keeps every shot, and the boundaries of the
three-state readout.

A QCM_RF holds 16384 instructions, about 8 a Clifford with a gate interleaved and 5 without: one sequence of
about 2000 Cliffords. Played in one run, a seed's lengths would share that, and could not reach where the
decay of a long-lived qubit ends. A longer sequence is `InvalidInput` before it is played.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `seeds` | How many seeds, from 0, from 1 to 100. Each is a run of its own sequences. | 6, tergite-tuner's. |
| `number_of_cliffords` | The lengths of the sequences: at least 4 whole numbers, rising. The longest should reach about `2 / (1 - p)`, where the share in 0 nears where it ends: the fit's offset is free, and shorter sequences leave it unknown. | 0, 8, 32, 512 and 1200, tergite-tuner's, which reach that for `p` up to 0.998. |
| `interleave_gate` | The gate interleaved, `X`, `Y`, `X90` or `Y90`, or `Standard` for none, as tergite-tuner's. A standard run is always made. | `Y90`, tergite-tuner's. |
| `repetitions` | Shots of each sequence, in the `all` section. | 500, tergite-tuner's. |

## What it finds

Each shot is read as 0, 1 or 2 by the boundaries the dataset keeps, as tergite-tuner's `assign_state`.
The share in 0 at each length is averaged over the seeds, and `A p^m + B` is fitted to it over the lengths
`m`, `p` from 0 to 1 and `B` at least 0; tergite-tuner's `p` has no upper bound. The fit starts from
tergite-tuner's guess, `p` 0.95, and again from each `p` that decays by a quarter to four over the longest
length, and keeps the best: from 0.95, a fit to long sequences finds nothing past the first few Cliffords.

| Fit | Stored as | Is |
| --- | --- | --- |
| `p` | not stored | The decay of the standard run. |
| `interleaved_p` | not stored | The decay with the gate interleaved. |
| `fidelity` | `fidelity` | The interleaved gate's fidelity, `1 - (1 - interleaved_p / p) / 2`, as tergite-tuner's. With no gate interleaved, a Clifford's average fidelity, `(1 + p) / 2`, where tergite-tuner stores `p`. |
| `leakage` | `leakage` | `1 - p` of `A p^m + B` fitted to the share in 2 as it rises, as tergite-tuner's. A qubit whose share in 2 does not rise by more than three times its shot noise has none, and a run that finds none removes what an earlier one stored. A readout that reads 1 as 2 raises the share in 2 as the qubit depolarizes, so this is an upper bound unless the three-state readout is faithful. |

## How it fails

A dataset that keeps no boundaries is `InvalidInput`. A fit of the share in 0 that does not converge, or
whose `p` is not known to within `1 - p`, is `AnalysisFailed`: sequences that end before the decay does
cannot tell its end from its rate, and the message gives the lengths to reach, about `2 / (1 - p)`; a decay
that is not one exponential, as a qubit's that leaks much, fits loosely too. Settings out of range are `InvalidInput` before anything runs.

## On the twin

A tuned qubit's error on the twin is its coherence, a turn of `t` losing `t / (6 T1) + t / (3 T2)` of its
average fidelity, and its leakage where its pulses are short against its anharmonicity. On every test chip,
`1 - p` is within 30% of the coherence's over a Clifford's 1.875 turns and three times its own error, or
above it by less than the leakage, and the fidelity of `Y90` within its own error and its share of the
leakage; leakage is below 1% where the three-state readout is more than 95% faithful. tergite_v8a's q06, of
a 28 ns pulse at an anharmonicity of 128.6 MHz, leaks about 0.3% a Clifford. The test chips give 6 seeds of
200 shots, and lengths up to `2 / (1 - p)` where a sequence holds them.
