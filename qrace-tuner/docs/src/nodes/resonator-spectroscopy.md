# resonator_spectroscopy

Finds each qubit's resonator: the dip in the readout line's S21 as its frequency is swept.

## What it measures

S21, complex, over the readout frequency: for each point and each qubit, the qubit is reset, its readout
frequency set, and it is measured. The qubits are measured together, on one feedline or several.

```qasm
for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        reset q[element];
        set_readout_frequency(ro_frequencies[element, point]) q[element];
        measured[element * points + point] = measure q[element];
    }
}
```

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `frequency_span` | The span of the sweep, in Hz, around the qubit's `clock_freqs:readout`: its resonator's `VNA_frequency` until a run finds the dip. It is one chip's: it depends on the resonator's linewidth and on how well its frequency is known. | None: the node configuration gives it. tergite-tuner's chip took 4 MHz. |
| `frequency_points` | How many frequencies, from 8 to 1,000, the same for every qubit. | 91, tergite-tuner's. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024, tergite-tuner's. |

The readout pulse and its acquisition are the device file's `measure`: `measure:pulse_amp`,
`pulse_duration`, `acq_delay` and `integration_time`, and the qubit waits `reset:duration` before each point.

The dataset has an axis `ro_frequencies<qubit>` and a variable `y<qubit>` over it for each qubit: S21
averaged over the repetitions.

## What it stores

| Fit | Field |
| --- | --- |
| `frequency` | `clock_freqs:readout` |
| `Ql` | `Ql`, and its error in `Ql_error` |
| `minimum` | `resonator_minimum` |

## Its dataset

Each qubit's variable is `y` and the qubit's name, such as `yq06`: complex S21 over one axis of frequencies.
These are tergite-tuner's names.

## Analysis

The hanger model of Bruno et al. (2015), arXiv:1502.04082, is fitted to S21:

```text
S21(f) = A (1 + alpha (f - fr) / fr) (1 - (Ql / Qe) e^(i theta) / (1 + 2i Ql (f - fr) / fr)) e^(i (phi_v f + phi_0))
```

Its first guess is tergite-tuner's: `fr` at the smallest `|S21|`, `Ql` between the quality factors the
sweep's span and its step can tell apart, the phase's slope from the median step between phases, and
`theta` and `alpha` at 0.

A recorded dataset is analysed without an instrument:

```rust
use rfqontrol_tuner::{fit::dataset, nodes};

let recorded = dataset::read(Path::new("dataset"))?;
let fits = nodes::analyse("resonator_spectroscopy", &recorded, "q06")?;
println!("{} Hz, Ql {}", fits["frequency"].value, fits["Ql"].value);
```

## Fits

| Fit | Is |
| --- | --- |
| `frequency` | Where the fitted `\|S21\|` is smallest, worked out from `fr`, `Ql`, `Qe` and `theta`. It has no error, as in tergite-tuner. |
| `minimum` | The swept frequency with the smallest `\|S21\|`. |
| `fr`, `Ql`, `Qe`, `A`, `theta`, `phi_v`, `phi_0`, `alpha` | The model's parameters, each with its error. |

## How it fails

- `InvalidInput`, before anything runs, for a setting out of its range: see the
  [session](../reference/session.md). From a dataset: it has no complex variable for the qubit, the sweep has fewer than 8 points, its
  frequencies neither all rise nor all fall, one is not above zero, or it holds a value that is not finite.
- `AnalysisFailed`, and the qubit is not calibrated, when the fit does not converge or does not know the
  dip: it cannot give the error of `fr`, `Ql` or `Qe`; `fr`'s error is over a tenth of the linewidth or
  `Ql`'s over a quarter of it; the dip is outside the sweep or wider than it; or the dip is less than three
  times as deep as the noise; or `Ql` is at its bound, so the sweep is too coarse or too narrow for the
  dip. A sweep with no dip in it fails here, and so does a dip a neighbour on the feedline distorts much.
  The recorded dips know `fr` to a hundredth of their linewidth and `Ql` to 3%.

## On the twin

On a twin of two transmons on one feedline, it finds each resonator within a hundredth of its linewidth, and
its loaded quality factor within 5%, from a `VNA_frequency` 600 kHz off.

## Compared with tergite-tuner

On the 12 dips that tergite-tuner recorded, the chi-square is at most 0.5% above tergite-tuner's, and lower
on most: lmfit stops short of the minimum in the flat valley of `alpha` and `theta`, and this library goes on
to a lower one. Where both reach the same floor, the dips' frequencies agree within both fits' errors; where
this one is lower, within a fiftieth of the linewidth. The quality factors can differ by several errors.

tergite-tuner's fits also hold the internal and coupling quality factors, `Qi` and `Qc`, which it does not
store; they are not worked out here. tergite-tuner stores any fit that converges, and so a frequency for a
sweep with no dip; this node does not.
