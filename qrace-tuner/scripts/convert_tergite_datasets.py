# This code is part of rfqontrol-tuner.
#
# (C) Copyright Chalmers Next Labs 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Turns tergite-tuner's recorded datasets into this library's, with tergite-tuner's fits of each.

Run it with the Python of a tergite-tuner checkout, from the root of this repository:

    <tergite-tuner>/.venv/bin/python scripts/convert_tergite_datasets.py <tergite-tuner>

tergite-tuner's fitting models are loaded from their file, so its package and the rest of its
dependencies need not be installed: numpy, xarray, h5netcdf and lmfit are enough.

Each dataset becomes a folder in crates/rfqontrol-tuner/tests/data/<node>/: its dataset.json, a .npy file
for each variable and each axis, and expected_fits.json, which holds tergite-tuner's fits of each element.
"""

import importlib.util
import json
import sys
from pathlib import Path

import numpy as np
import xarray as xr

OUTPUT = Path("crates/rfqontrol-tuner/tests/data")

# Each node's recorded datasets, relative to the root of tergite-tuner.
DATASETS = {
    "resonator_spectroscopy": [
        "tergite_tuner/lib/nodes/readout/resonator_spectroscopy/tests/data/"
        "dataset_resonator_spectroscopy_0.hdf5",
        "tergite_tuner/tests/fixtures/data/"
        "16-51-33_standard_run_ro_amplitude_three_state_optimization-SUCCESS/"
        "20250728-165136-525-9c2f16-resonator_spectroscopy/dataset_resonator_spectroscopy.hdf5",
    ],
}


def main() -> None:
    if len(sys.argv) != 2:
        sys.exit(f"usage: {sys.argv[0]} <tergite-tuner>")
    tergite_tuner = Path(sys.argv[1])
    models = get_models(tergite_tuner)
    for node, paths in DATASETS.items():
        for path in paths:
            with xr.open_dataset(tergite_tuner / path) as recorded:
                dataset = get_dataset(recorded.load())
            folder = OUTPUT / node / dataset.attrs["tuid"]
            write_dataset(dataset, folder)
            write_json(get_fits(node, dataset, models), folder / "expected_fits.json")


def get_models(tergite_tuner: Path):
    path = tergite_tuner / "tergite_tuner/lib/utils/fitting_models.py"
    spec = importlib.util.spec_from_file_location("fitting_models", path)
    models = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(models)
    return models


def get_dataset(recorded: xr.Dataset) -> xr.Dataset:
    """``recorded`` with each variable split into real and imaginary parts made complex."""
    variables = {}
    for name, variable in recorded.data_vars.items():
        if "ReIm" in variable.dims:
            variable = (variable.isel(ReIm=0) + 1j * variable.isel(ReIm=1)).assign_attrs(variable.attrs)
        variables[name] = variable
    return xr.Dataset(variables, attrs=recorded.attrs)


def write_dataset(dataset: xr.Dataset, folder: Path) -> None:
    folder.mkdir(parents=True, exist_ok=True)
    for name, axis in dataset.coords.items():
        np.save(folder / f"{name}.npy", np.ascontiguousarray(axis.values, dtype="<f8"))
    for name, variable in dataset.data_vars.items():
        dtype = "<c16" if np.iscomplexobj(variable.values) else "<f8"
        np.save(folder / f"{name}.npy", np.ascontiguousarray(variable.values, dtype=dtype))
    description = {
        "attributes": get_attributes(dataset.attrs),
        "axes": {name: {"attributes": get_attributes(axis.attrs)} for name, axis in dataset.coords.items()},
        "variables": {
            name: {"axes": list(variable.dims), "attributes": get_attributes(variable.attrs)}
            for name, variable in dataset.data_vars.items()
        },
    }
    write_json(description, folder / "dataset.json")


def get_attributes(attributes: dict) -> dict:
    return {name: value.tolist() if hasattr(value, "tolist") else value for name, value in attributes.items()}


def get_fits(node: str, dataset: xr.Dataset, models) -> dict:
    """tergite-tuner's fits of each element, with its fit's chi-square, or null where it failed."""
    if node == "resonator_spectroscopy":
        return {
            variable.attrs["qubit"]: get_resonator_fits(variable, models) for variable in dataset.data_vars.values()
        }
    raise ValueError(f"no fits for {node}")


def get_resonator_fits(s21: xr.DataArray, models) -> dict | None:
    """As fit_resonator in tergite-tuner's tergite_tuner/lib/nodes/readout/resonator_spectroscopy/analysis.py."""
    frequencies = s21.coords[s21.dims[0]].values
    model = models.ResonatorModel()
    try:
        result = model.fit(s21.values, params=model.guess(s21.values, f=frequencies), f=frequencies)
    except Exception:
        return None
    fits = {name: get_fit(parameter.value, parameter.stderr) for name, parameter in result.params.items()}
    fr, Ql, Qe, theta = (result.params[name].value for name in ("fr", "Ql", "Qe", "theta"))
    frequency = (
        fr
        / (4 * Qe * Ql * np.sin(theta))
        * (
            4 * Qe * Ql * np.sin(theta)
            - 2 * Qe * np.cos(theta)
            + Ql
            + np.sqrt(4 * Qe**2 - 4 * Qe * Ql * np.cos(theta) + Ql**2)
        )
    )
    fits["frequency"] = get_fit(frequency, None)
    fits["minimum"] = get_fit(frequencies[np.argmin(np.abs(s21.values))], None)
    return {"fits": fits, "chi_square": float(result.chisqr), "success": bool(result.success)}


def get_fit(value: float, error: float | None) -> dict:
    return {"value": float(value), "error": None if error is None else float(error)}


def write_json(value: object, path: Path) -> None:
    path.write_text(json.dumps(value, indent=2) + "\n")


if __name__ == "__main__":
    main()
