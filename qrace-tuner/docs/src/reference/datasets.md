# Datasets

A dataset is what a node measured: variables over named axes, one axis for each sweep, and for a node that
keeps each shot, a last axis `shots<qubit>`, numbered from 0. It is a plain
struct, `rfqontrol_tuner::fit::Dataset`, and on disk a folder any language reads.

```text
dataset/
  dataset.json           the attributes, and each axis and variable by name
  ro_frequenciesq06.npy  an axis: float64, one dimension
  yq06.npy               a variable: complex128 or float64, one dimension per axis it is over, in C order
```

`dataset.json`:

```json
{
  "attributes": {"name": "resonator_spectroscopy"},
  "axes": {
    "ro_frequenciesq06": {"attributes": {"qubit": "q06"}}
  },
  "variables": {
    "yq06": {"axes": ["ro_frequenciesq06"], "attributes": {"qubit": "q06"}}
  }
}
```

- Each name is a file name: letters, digits, `_`, `-` and `.`, not first. An axis and a variable never share
  one.
- `attributes` hold any JSON, and may be left out.
- A variable has as many values as its axes have points together; the last axis varies fastest.

numpy reads each file as it is:

```python
import json, numpy as np

description = json.load(open("dataset/dataset.json"))
s21 = np.load("dataset/yq06.npy")
frequencies = np.load("dataset/ro_frequenciesq06.npy")
```

In Rust:

```rust
use rfqontrol_tuner::fit::dataset;

let recorded = dataset::read(Path::new("dataset"))?;
dataset::write(&recorded, Path::new("copy"))?;
```

`read` refuses a file that is not float64 or complex128, an array in Fortran order, and a shape that is not
its axes'. `write` checks the dataset before it writes a file.

## Why not HDF5

tergite-tuner writes HDF5 through xarray. Reading it needs the HDF5 C library, which every build of this
library would have to carry; `.npy` files need nothing. tergite-tuner's recorded datasets are converted by
`scripts/convert_tergite_datasets.py`, as [Contributing](../CONTRIBUTING.md) says.
