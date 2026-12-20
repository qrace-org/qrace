# resonator_spectroscopy

Finds each qubit's resonator: the dip in the readout line's S21 as its frequency is swept.

## What it measures

S21, complex, over the readout frequency. The measurement is run through rfqontrol from the next prototype;
today the analysis runs on a recorded dataset.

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

- `InvalidInput`: the dataset has no complex variable for the qubit, the sweep has fewer than 8 points, its
  frequencies do not rise, or it holds a value that is not finite.
- `AnalysisFailed`: the fit does not converge, or the dip's frequency is not finite. The qubit is then not
  calibrated.

## Compared with tergite-tuner

On the 12 dips that tergite-tuner recorded, the dip's frequency is within one standard error of `fr` of
tergite-tuner's, and the chi-square is at most 0.5% above tergite-tuner's, and lower on most. The quality
factors can differ by several errors: lmfit stops short of the minimum in this flat valley, and this library
goes on to a lower one.
