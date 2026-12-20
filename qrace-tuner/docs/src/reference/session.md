# Session

A `Session` runs nodes through rfqontrol and keeps what they find.

```rust
use std::collections::BTreeMap;
use std::time::Duration;

use rfqontrol::qblox::HardwareConfig;
use rfqontrol_tuner::{DeviceConfig, NodeConfig, Session, SessionConfig};

let config = SessionConfig {
    qubits: vec!["q06".into(), "q07".into()],
    device: DeviceConfig::from_toml(&std::fs::read_to_string("device_config.toml")?)?,
    nodes: NodeConfig::from_toml(&std::fs::read_to_string("node_config.toml")?)?,
    hardware: HardwareConfig::from_json(&std::fs::read_to_string("hardware.json")?)?,
    clusters: BTreeMap::from([("cluster0".into(), "192.168.0.2".into())]),
    start: None,
    output: Some("runs/today".into()),
    timeout: Duration::from_secs(60),
};
let mut session = Session::open(config)?;
let run = session.run_node("resonator_spectroscopy")?;
for (qubit, fits) in &run.fits {
    match fits {
        Ok(fits) => println!("{qubit}: {} Hz", fits["frequency"].value),
        Err(error) => println!("{qubit}: not calibrated, {error}"),
    }
}
```

## What it is given

| Field | Is |
| --- | --- |
| `qubits` | The qubits to tune. The device file numbers them from 0 in this order. |
| `device` | tergite-tuner's `device_config.toml`: what is known of each element before tuning. |
| `nodes` | tergite-tuner's `node_config.toml`: values laid over the device state while a node runs. |
| `hardware` | qblox-scheduler's hardware configuration, which rfqontrol compiles for. |
| `clusters` | The address of each cluster of the hardware configuration, by its name. |
| `start` | An earlier run's results, laid over the device configuration. |
| `output` | The run's folder. Nothing is written without one. |
| `timeout` | How long a cluster may take to answer, and a program to run. |

`open` connects to every cluster, and `run_node` refuses a program for a cluster it has no address of. The
library reads no file and no environment variable: the caller reads the configurations.

### The device configuration

```toml
[device]
name = "two_transmons"

[device.resonator]
q06 = { VNA_frequency = 6.5006e9 }

[device.qubit.all]
measure.pulse_amp = 0.1
measure.pulse_duration = 2e-6
measure.acq_delay = 220e-9
measure.integration_time = 1.5e-6
reset.duration = 20e-6

[device.qubit.q06]
VNA_f01_frequency = 4.79e9
```

`[device.<kind>.all]` is laid under each element of its kind that has a section of its own. A section other
than `resonator`, `qubit` and `coupler` under `[device]` is refused; `[layout]` is read and not used.

### The node configuration

```toml
[resonator_spectroscopy.all]
frequency_span = 4e6
repetitions = 512

[resonator_spectroscopy.q07]
frequency_span = 2e6
```

While a node runs, its `all` section and then the element's own are laid over each element's values.
Before anything runs, `InvalidInput` names the element and the value when:

- a section is not a node's (`open` refuses it), or a value is neither a setting of the node's nor one the
  element has, such as a misspelt name;
- a value the node needs is missing, or is out of its range;
- `repetitions` is in an element's section: the qubits are measured together, so it is in `all`;
- the run would keep more than 3,000,000 acquisitions, what a QRM holds: each repetition of each point of
  each qubit is one.

A section for an element the session does not tune is not used.

## The device state

`session.get_state()` is the device state, and `results.json` is it as JSON, in tergite-tuner's shape:

```json
{
  "transmons": {"q06": {"clock_freqs": {"readout": 6500000437.9}, "Ql": 19339.2, "Ql_error": 142.0, "resonator_minimum": 6500000000.0}},
  "couplers": {},
  "cs": {"q06": {"resonator_spectroscopy": "calibrated"}}
}
```

- Each qubit starts with its section of the device configuration, reading out at its resonator's
  `VNA_frequency`, with `start` over it.
- A node stores each fit it names in its field, and the fit's error beside it, under the field's name and
  `_error`, when it has one. An element whose analysis fails, because its fit does not know what it
  measured, gets the status `not_calibrated` and keeps the values it had.
- The state changes only once the run's folder is written: a run that cannot write it changes nothing.
- `DeviceState::from_json` reads a `results.json`, for the `start` of a later session.

## The device file

The device state as OpenPulse, which a node's program includes as `device.inc`:

```qasm
cal {
    @rfqontrol.port q06:res
    port q0_res;
    @rfqontrol.clock q06.ro
    frame q0_ro = newframe(q0_res, 6500600000.0, 0.0);
    @rfqontrol.clock q06.ro
    frame q0_acquire = newframe(q0_res, 6500600000.0, 0.0);
}
defcal reset $0 { delay[20000ns] q0_ro; }
defcal set_readout_frequency(float frequency) $0 { set_frequency(q0_ro, frequency); }
defcal measure $0 -> bit {
    play(q0_ro, constant(0.1, 2000ns));
    delay[220ns] q0_acquire;
    return capture_v1(q0_acquire, 1500ns);
}
```

Ports and clocks have qblox-scheduler's names: `<qubit>:res` and `<qubit>.ro`. Durations are whole
nanoseconds; one that is not, or is negative, or an amplitude beyond full scale, is `InvalidInput`. A
duration the instrument cannot play, such as a reset of a second, is its `Instrument` error.

## A run's folder

| File | Holds |
| --- | --- |
| `results.json` | The device state after the last node. |
| `<node>/` | The node's [dataset](./datasets.md), and `device.inc`, the device file its program included. |

A node run again into the same folder replaces its `<node>/`.

## Errors

An error has a `kind` and a `message`. One from rfqontrol keeps its kind: `Connection`, `Timeout`,
`Protocol`, `Instrument`, `Unsupported` or `Stopped`. `InvalidInput` is a configuration, a name or a value
that cannot be used; `Io` a file that could not be written; `AnalysisFailed` an element whose fit failed,
which `run_node` reports in its `fits` rather than as its error.
