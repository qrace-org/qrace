# Datasets

A dataset is measured values over named axes. The tuner keeps what its nodes measure in one, and a backend what a job
measured. In Rust it is `qrace_control::dataset::Dataset`. On disk it is a few files that any language reads, in a folder
or in one `.npz` file, which is a zip archive of them:

```text
dataset.json    the attributes, and each axis and variable by name
frequency.npy   an axis: float64, one dimension
q0.npy          a variable: complex128 or float64, one dimension per axis it is over, in C order
```

`dataset.json`:

```json
{
  "attributes": {"name": "resonator_spectroscopy"},
  "axes": {
    "frequency": {"attributes": {"unit": "Hz"}}
  },
  "variables": {
    "q0": {"axes": ["frequency"], "attributes": {"qubit": "q06"}}
  }
}
```

- Each name is a file name: letters, digits, `_`, `-` and `.`, not first. An axis and a variable never share one.
- `attributes` hold any JSON, and may be left out.
- A variable has as many values as its axes have points together; the last axis varies fastest. One over no axis holds one
  value.

## Reading one

numpy opens either form:

```python
import json, numpy as np

file = np.load("dataset.npz")
s21, frequencies = file["q0"], file["frequency"]
description = json.loads(file["dataset.json"])

s21 = np.load("dataset/q0.npy")  # from a folder
```

In Rust:

```rust
use std::path::Path;

use qrace_control::dataset;

let recorded = dataset::read_npz(Path::new("dataset.npz"))?;
dataset::write(&recorded, Path::new("folder"))?;
```

`read` and `write` are for a folder, `read_npz` and `write_npz` for one file, and `from_npz` and `to_npz` for its bytes. All
refuse numbers that are not float64 or complex128, an array in Fortran order, and a shape that is not its axes'.

## Why not HDF5

Reading HDF5 needs its C library, which every package in every language would have to carry. `.npy` files need nothing, and
most languages have a small library that reads them.
