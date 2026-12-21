# C ABI

`rfqontrol-tuner-ffi` builds a static and a shared library, `librfqontrol_tuner_ffi`, with the header
`crates/rfqontrol-tuner-ffi/include/rfqontrol_tuner.h`. Any language that can call C can use it. It is its
own library, beside rfqontrol's: a caller that needs both loads both.

```sh
cargo build --release -p rfqontrol-tuner-ffi   # target/release/librfqontrol_tuner_ffi.{a,so,dylib}
```

On macOS the shared library is named `@rpath/librfqontrol_tuner_ffi.dylib`: a program finds it through its
run path, as on Linux.

```c
#include <stdio.h>
#include "rfqontrol_tuner.h"

static void on_progress(const char *event, void *context) {
    printf("%s\n", event); /* JSON */
}

int main(void) {
    const char *session_json = "{\"qubits\": [\"q06\"], \"device_config\": \"...\", ...}";
    RfqTunerSession *session = NULL;
    if (rfq_tuner_open(session_json, &session) != RFQ_TUNER_OK) {
        fprintf(stderr, "%s\n", rfq_tuner_last_error_message());
        return 1;
    }
    char *device_file = NULL;
    if (rfq_tuner_tune(session, "ramsey_correction", on_progress, NULL) != RFQ_TUNER_OK ||
        rfq_tuner_get_device_file(session, &device_file) != RFQ_TUNER_OK) {
        fprintf(stderr, "%s\n", rfq_tuner_last_error_message());
        rfq_tuner_close(session);
        return 1;
    }
    printf("%s", device_file); /* OpenPulse */
    rfq_tuner_free_string(device_file);
    rfq_tuner_close(session);
    return 0;
}
```

`crates/rfqontrol-tuner-ffi/examples/tune.c` is a whole program, which the tests build and run on the twin.

## Rules

They are rfqontrol's.

- **Every function returns an `RfqTunerStatus`**, but those that cannot fail. `RFQ_TUNER_OK` is 0. On
  anything else, `rfq_tuner_last_error_message()` returns the reason: a string the library owns, never null,
  valid until the calling thread next calls the library. Do not free it. A call that succeeds leaves it as
  it was.
- **Structured values are JSON text**, and the device file is OpenPulse.
- **Free what the library returns.** A `char **` output is yours to free with `rfq_tuner_free_string`. A
  session is yours to close with `rfq_tuner_close`. Both accept null. An output is null after a call that
  fails, so freeing it then is safe.
- **One call at a time per session**, but `rfq_tuner_stop`, which may be called from any thread and from a
  progress callback. A call from another thread waits for the one in hand: during a tune, until the tune
  returns. A call from a progress callback to its own session is `RFQ_TUNER_INVALID_INPUT`, since the tune
  that called back holds it.
- **Null is an error, not a crash.** A null argument gives `RFQ_TUNER_INVALID_INPUT`.
- **No panic crosses.** A fault of the library's gives `RFQ_TUNER_INTERNAL_ERROR`.

## The session's JSON

| Field | Is |
| --- | --- |
| `qubits` | The qubits to tune, numbered from 0 in this order in the device file. |
| `couplers` | The couplers to tune. Optional. |
| `spi_config` | The text of tergite-tuner's `spi_config.toml`. Needed with couplers, with `spi_port`. |
| `spi_port` | The SPI rack's port: a serial port, or `socket://HOST:PORT`. |
| `device_config` | The text of tergite-tuner's `device_config.toml`. |
| `node_config` | The text of its `node_config.toml`. Optional. |
| `hardware_config` | qblox-scheduler's hardware configuration, as JSON. |
| `clusters` | Each cluster's address, by its name in the hardware configuration. |
| `start` | An earlier run's `results.json`, as JSON. Optional. |
| `output` | The run's folder. Optional: nothing is written without one. |
| `timeout_ms` | How long a cluster may take to answer, and to run a program beyond how long it plays. 60,000 if left out. |
| `depends_on` | The nodes each named node runs after, in place of its own, such as `{"t1": ["rabi_oscillations"]}`. None if left out. |

A field it does not know is `RFQ_TUNER_INVALID_INPUT`; so are a qubit that the device configuration lacks, a
cluster of the hardware configuration with no address, and a timeout of 0. In Rust the same is `SessionConfig::from_json`.

## Functions

| Function | Does |
| --- | --- |
| `rfq_tuner_open(session_json, &session)` | Checks the configurations, connects to each cluster, and opens a session. |
| `rfq_tuner_close(session)` | Frees the session and its connections. |
| `rfq_tuner_tune(session, target, on_progress, context)` | Runs `target` and the nodes it depends on, for each element not calibrated for them. |
| `rfq_tuner_run_nodes(session, nodes_json, on_progress, context)` | Runs the nodes of a JSON array of names, in that order, for every element, whatever they depend on: one that fails a node is not run for the nodes after it. |
| `rfq_tuner_stop(session)` | Ends a tune before its next node, and a coupler node before its next current. |
| `rfq_tuner_run_node(session, node, &fits_json)` | Runs one node for every qubit, or every coupler, and gives what each found. |
| `rfq_tuner_get_dataset(session, node, &dataset_json)` | The dataset of the node's last run in the session. |
| `rfq_tuner_analyse(node, dataset_path, element, &fits_json)` | Analyses one element of a recorded dataset, with no instrument. |
| `rfq_tuner_read_dataset(dataset_path, &dataset_json)` | A recorded dataset. |
| `rfq_tuner_get_results(session, &json)` | The device state, as tergite-tuner's `results.json`. |
| `rfq_tuner_get_device_file(session, &openpulse)` | The device file of the device as calibrated. |
| `rfq_tuner_last_error_message()` | Why the calling thread's last call failed. |
| `rfq_tuner_free_string(text)` | Frees a string the library returned. |

### Progress

`on_progress`, if not null, is called with `context` on the thread that called `rfq_tuner_tune` or
`rfq_tuner_run_nodes`, as each node starts and ends:

```json
{"event": "started", "node": "qubit_01_spectroscopy", "elements": ["q06", "q07"]}
{"event": "finished", "node": "qubit_01_spectroscopy", "fits": {
  "q06": {"fits": {"frequency": {"value": 4.8e9, "error": null}, "amplitude": {"value": 0.002, "error": null}}},
  "q07": {"error": {"kind": "AnalysisFailed", "message": "..."}}}}
```

The event's text is valid during the call. `rfq_tuner_run_node` gives the same `fits` object;
`rfq_tuner_analyse` gives one element's `fits` alone. A fit's `error` is its standard error, `null` where it
could not be worked out; a number that is not finite is a string, as in [datasets](#datasets). A list, such as a coupler's crossings, is a fit `name[]`, its length, and a fit
`name[i]` of each item: `"control_qubit_crossing_points[]"`, `"control_qubit_crossing_points[0]"`.

### Datasets

`rfq_tuner_get_dataset` gives what a node measured in its last run in the session, by `rfq_tuner_run_node`
or `rfq_tuner_tune`; a node that has not run is `RFQ_TUNER_INVALID_INPUT`. `rfq_tuner_read_dataset` gives a
dataset a session with an `output` recorded. Both are JSON:

```json
{"attributes": {"name": "resonator_spectroscopy", "tuid": "20240904-151511-375"},
 "axes": {"ro_frequenciesq06": {"values": [6.8304733e9, 6.8305183e9], "attributes": {"qubit": "q06"}}},
 "variables": {"yq06": {"axes": ["ro_frequenciesq06"], "real": [0.01, 0.011], "imag": [0.002, 0.0021],
                        "attributes": {"qubit": "q06"}}}}
```

A variable's values are in C order over its axes, the last varying fastest. A complex variable, of I and Q,
has `imag`; a real one does not. JSON has no number that is not finite, so NaN and the infinities are the
strings `"NaN"`, `"Infinity"` and `"-Infinity"`, here and in fits. JSON is slow for large datasets: a
million complex points take about a second to cross.

### The twin

Built with the `twin` feature, the library starts rfqontrol's twin, a chip behind an emulated cluster and SPI
racks, for a caller to tune with no instrument. The header declares its functions when `RFQ_TUNER_TWIN` is
defined.

| Function | Does |
| --- | --- |
| `rfq_tuner_twin_start(chip, wiring, options, &twin)` | Starts a twin on free local ports, from the text of its chip and wiring; `options` is null or rfqontrol's JSON of a twin's options. |
| `rfq_tuner_twin_get_addresses(twin, &json)` | `{"cluster": "HOST:PORT", "racks": {"name": "socket://HOST:PORT"}}`, for the session's `clusters` and `spi_port`. |
| `rfq_tuner_twin_stop(twin)` | Stops the twin and frees it. Null is ignored. |

### Stopping

`rfq_tuner_stop` asks the tune to stop before its next node: a qubit's node in hand runs to its end, what it
found is stored, and `rfq_tuner_tune` returns `RFQ_TUNER_STOPPED`. A coupler's node, of a tune or of
`rfq_tuner_run_node`, stops before its next current, a ramp under way where it is, and each coupler's
current is put back. A stop asked for while neither runs does nothing.

### A qubit that fails

A qubit that a node cannot calibrate is not an error of the call: `rfq_tuner_tune` and `rfq_tuner_run_node`
return `RFQ_TUNER_OK`, the qubit's entry in `fits` is an `error`, its status in the results is
`not_calibrated`, and the nodes after it are not run for it. A call fails only when nothing could be
measured. The device file holds what the device state has: for a qubit that failed, its values from the
configuration.

### The device file

The device file is OpenPulse: a `cal` block of ports and frames, and a `defcal` for each gate, each qubit as
`$0`, `$1`, ... in the session's order. An OpenQASM 3 program that includes it as `device.inc` runs the
calibrated gates through rfqontrol. Its `measure` returns a bit for a qubit whose two-state readout is
calibrated, and I and Q for any other:

```qasm
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

qubit[1] q;
bit[1] measured;

reset q[0];
x q[0];
measured[0] = measure q[0];
```

Give its text to rfqontrol's compiler as the include `device.inc`. [The session](session.md#the-device-file)
lists its gates.

## Statuses

| Status | Value | Means |
| --- | --- | --- |
| `RFQ_TUNER_OK` | 0 | It was done. |
| `RFQ_TUNER_CONNECTION_ERROR` | 1 | An instrument could not be reached, or the connection broke. |
| `RFQ_TUNER_TIMEOUT` | 2 | An instrument did not answer in time. |
| `RFQ_TUNER_PROTOCOL_ERROR` | 3 | An instrument answered with something its protocol does not allow. |
| `RFQ_TUNER_INSTRUMENT_ERROR` | 4 | An instrument reported an error of its own. |
| `RFQ_TUNER_UNSUPPORTED` | 5 | An instrument, or something asked of it, is not supported. |
| `RFQ_TUNER_INVALID_INPUT` | 6 | A value that cannot be used. |
| `RFQ_TUNER_INTERNAL_ERROR` | 7 | A fault in rfqontrol-tuner. |
| `RFQ_TUNER_STOPPED` | 8 | The caller stopped it. |
| `RFQ_TUNER_IO_ERROR` | 9 | A file could not be read or written. |
| `RFQ_TUNER_ANALYSIS_FAILED` | 10 | An analysis did not find what it looks for. |
