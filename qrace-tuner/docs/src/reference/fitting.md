# Fitting

`qrace_tuner::fit` is the part of lmfit the nodes use, and knows nothing of nodes or instruments.

```rust
use qrace_tuner::fit::least_squares::{self, Parameter};

let parameters = [
    Parameter::new("amplitude", 0.5),
    Parameter::bounded("tau", 30e-6, 0.0, f64::INFINITY),
    Parameter::new("offset", 0.0),
];
let fitted = least_squares::fit(&parameters, |p| {
    times.iter().zip(&values).map(|(t, value)| p[0] * (-t / p[1]).exp() + p[2] - value).collect()
})?;
let tau = fitted.parameters["tau"]; // a Fit: its value, and its standard error if one was worked out
```

A parameter is held at its start with `vary = false`:

```rust
let mut offset = Parameter::new("offset", 0.0);
offset.vary = false;
```

`fit` minimises the sum of the squares of the residuals, as lmfit's `leastsq` does:

- **Levenberg-Marquardt**, MINPACK's, from the `levenberg-marquardt` crate, with lmfit's tolerances of
  `1e-7` and its limit of 2000 evaluations for each varying parameter.
- **Bounds** by lmfit's change of variables: a parameter bounded on both sides is the sine of a free one, and
  one bounded on a side a hyperbola. A start outside its bounds is moved to the nearest, and a start on a
  bound a thousandth of the range inside it, since the change of variables has no slope there.
- **Errors** from the covariance at the minimum, scaled by the reduced chi-square. Unlike lmfit's, it is the
  covariance of the parameters themselves, not of the change of variables, which has no slope on a bound: a
  parameter the data hardly know, which the fit leaves on its bound, then still has an error, and so do the
  others. A parameter's error is `None` where the covariance is singular, and for a parameter that does not
  vary. `unscaled_errors` has them before the reduced chi-square, for residuals in units of their own noise: a
  fit that is exact leaves the scaled ones 0.
- **Restarts**, which lmfit does not do: a fit that converges is started again from where it stopped,
  until its chi-square stops falling. In a flat valley MINPACK stops short of the minimum, and the restarts
  find a lower one. The restarts together evaluate the residuals about as often as one fit may.

Residuals that are not finite at the start are `InvalidInput`. A fit that does not converge, or that reaches
a value that is not finite, is `NotConverged`. A fit that converges is not judged: whether its parameters
are known well enough is the caller's question, which each node answers.

## Models

| Model | Module | From |
| --- | --- | --- |
| A hanger resonator's S21 | `models::resonator` | quantify-core's `ResonatorModel`, via tergite-tuner. Its fit goes on from where it stops with the phase about the sweep's middle, as `phi_0`, thousands of radians that `phi_v f` takes back, moves with `phi_v` so closely that the fit stops short in a flat valley, where rounding decides; the lower is kept. |
| An exponential decay | `models::decay` | tergite-tuner's `ExpDecayModel`, its exponent fixed at 1. |
| A benchmarking decay, `A p^m + B` | `models::decay` | tergite-tuner's analyses of benchmarking. |
| A cosine, and one that decays | `models::oscillation` | tergite-tuner's `RabiModel` and `RamseyModel`. Their frequency is guessed where the data's spectrum is strongest. |

Each model has its function, a first `guess` of its parameters from the data, and a `fit` of both.

## Discriminant analysis

`discriminant::fit` tells two states' single shots apart as scikit-learn's `LinearDiscriminantAnalysis`,
which tergite-tuner's readout nodes use: one covariance pooled over both states, and priors their shares of
the shots.

```rust
use qrace_tuner::fit::discriminant;

let found = discriminant::fit(&shots, &states)?; // shots in the IQ plane, each state 0 or 1
let state = found.get_state(shot); // 1 where coefficients · (I, Q) + intercept is above 0
let fidelity = found.get_fidelity(&shots, &states)?;
```

Its coefficients, intercept and every prediction match scikit-learn 1.5.2's on 1,900 shots, made by
`tests/data/lda/make_two_states.py`. Shots that do not spread over the IQ plane, or a state with fewer than
two, are `InvalidInput`; so are shots along one line, which scikit-learn fits in the direction they spread
along. Shots of any magnitude are fitted in units of the largest.

`discriminant::fit_three` does the same for three states, 0, 1 and 2; a shot is read as the state whose
score is highest. `get_sectors` gives its boundaries as tergite-tuner stores them: the point where they
meet, and the angle of each from it. tergite-tuner meets the lines where each score is 0, which are the
boundaries only for as many shots of each state.

```rust
let found = discriminant::fit_three(&shots, &states)?; // each state 0, 1 or 2
let sectors = found.get_sectors()?; // centroid, and omegas of 0|1, 1|2 and 2|0 in degrees
assert_eq!(sectors.get_state(shot), found.get_state(shot));
```

Its coefficients, intercepts and every prediction match scikit-learn's on 2,850 shots, made by
`tests/data/lda/make_three_states.py`, and its sectors read every one of them as it does.
