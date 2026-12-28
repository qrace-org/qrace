# purity_benchmarking

Measures how much of each qubit's Cliffords' error is incoherent: how fast random sequences of them lose the
purity of its state. It runs after `t2_echo`, as tergite-tuner's.

## What it measures

S21 after random sequences of [Cliffords](../reference/clifford.md), with no element that undoes them,
measured along x, y and z: after `y90`, `x90` and nothing. tergite-tuner turns x onto z with a Hadamard; the
sign of a component does not change its square. Each length is also measured with the qubit in 0 and in
1, which turn S21 into the share in 1:

| `bases` | Is |
| --- | --- |
| 0, 1, 2 | The sequence measured along x, y and z. |
| 3, 4 | The qubit in 0, and in 1 after `x`. |

tergite-tuner measures 0 and 1 once a run; this measures them at each length, averaged over a seed's.
Each seed, basis and length is a run, where tergite-tuner plays a seed's bases and lengths in one: a QCM_RF
holds 16384 instructions, about 5 a Clifford, so a run holds one sequence of about 3000 Cliffords, long
enough to reach where the purity of a long-lived qubit ends. A longer sequence is `InvalidInput` before it
is played.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `seeds` | How many seeds, from 0, from 1 to 100. | 4, tergite-tuner's. Relaxation leaves some sequences purer than others, so a qubit whose `T1` limits it needs more. |
| `number_of_cliffords` | The lengths: at least 4 whole numbers, rising, as `randomized_benchmarking`'s. | 0, 2, 4, 8, 16, 128, 256 and 512, tergite-tuner's. |
| `repetitions` | In the `all` section. | 500, tergite-tuner's. |

## What it finds

The purity after each length, `x² + y² + z²` of the Bloch vector, each component `2 P(1) - 1`, averaged
over the seeds; then `A p^m + B` fitted to it, as tergite-tuner's, from several first guesses of `p` as
`randomized_benchmarking`'s. `purity_fidelity`, stored under that
name, is `p`: the unitarity of a Clifford, 1 for an error that is wholly coherent, and the square of
`randomized_benchmarking`'s `p` for an error that is wholly incoherent.

## How it fails

S21 that is not finite, a qubit that reads the same in 0 and in 1, and a fit that does not converge are
`AnalysisFailed`; so is one whose `p` is not known to within `1 - p`, as `randomized_benchmarking`'s.

## On the twin

The twin's error is incoherent, so its unitarity is `p²` of a Clifford's coherence-limited `p`. On every
test chip it is within 40% of that in `1 - p` and three times its own error, with 10 seeds of 100 shots,
or below it by less than twice the leakage: tergite_v8a's q06, whose pulses leak about 0.3% a Clifford,
reads 0.9954 against 0.9984 with sequences of up to 2560 Cliffords, whose ends the leakage reaches.
