# This code is part of Tergite
#
# (C) Copyright Chalmers Next Labs AB 2026
#
# This code is licensed under the Apache License, Version 2.0. You may
# obtain a copy of this license in the LICENSE.txt file in the root directory
# of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
#
# Any modifications or derivative works of this code must retain this
# copyright notice, and modified files need to carry a notice indicating
# that they have been altered from the originals.
"""Prints what the Python backend makes of the inputs that tests/interop.rs gives it, as JSON
on stdin, so that the two can be compared"""

import json
import os
import sys

import dotenv
import toml
from pydantic import ValidationError

from libs.device_parameters import BackendConfig, Device, DeviceCalibration
from libs.quantum_executor.utils.instruments import Instruments
from utils.config import read_device_settings


def device_parameters(case):
    config = BackendConfig.from_toml(case["config"], case["seed"])
    calibration = DeviceCalibration.from_config(config)
    calibration.last_calibrated = "NOW"
    device = Device.from_config(config)
    seed = calibration.to_calibration_config().model_dump(mode="json")
    return {
        "device": device.model_dump_json(),
        "calibration": calibration.model_dump_json(),
        "device_response": json.dumps(
            device.model_dump(mode="json"), ensure_ascii=False, separators=(",", ":")
        ),
        "seed": toml.dumps({"calibration_config": seed}),
    }


def settings(case):
    os.environ.clear()
    os.environ.update(case["environment"])
    os.chdir(case["cwd"])
    values = read_device_settings(case["env_file"]).model_dump(mode="json")
    return values


def run(case):
    kind = case["kind"]
    if kind == "device_parameters":
        return device_parameters(case)
    if kind == "settings":
        return settings(case)
    if kind == "toml":
        return toml.dumps(toml.load(case["file"]))
    if kind == "dotenv":
        os.environ.clear()
        os.environ.update(case["environment"])
        return list(dotenv.dotenv_values(case["file"]).items())
    if kind == "instruments":
        instruments = Instruments.from_yaml(case["file"])
        return {
            "names": list(instruments.root),
            "experiment_delay": instruments.experiment_delay,
        }
    raise KeyError(kind)


def outcome(case):
    environment = dict(os.environ)
    try:
        return {"ok": run(case)}
    except ValidationError as error:
        return {
            "errors": [
                [[str(step) for step in e["loc"]], e["type"], e["msg"]]
                for e in error.errors()
            ]
        }
    except ValueError as error:
        return {"refused": str(error)}
    finally:
        os.environ.clear()
        os.environ.update(environment)


print(json.dumps([outcome(case) for case in json.load(sys.stdin)]))
