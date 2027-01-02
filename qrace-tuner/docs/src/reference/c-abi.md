# C ABI

`qrace-tuner-ffi` builds a static and a shared library, `libqrace_tuner_ffi`, with the header
`crates/interface/c/include/qrace_tuner.h`. Any language that can call C can use it. It is its
own library, beside qrace-control's: a caller that needs both loads both.

```sh
cargo build --release -p qrace-tuner-ffi   # target/release/libqrace_tuner_ffi.{a,so,dylib}
```

On macOS the shared library is named `@rpath/libqrace_tuner_ffi.dylib`: a program finds it through its
run path, as on Linux.

```c
#include <stdio.h>
#include "qrace_tuner.h"

/* Opens a session for one qubit on one cluster. */
static QraceTunerStatus open_session(const QraceTunerDeviceConfig *device, const QraceTunerNodeConfig *nodes,
                                   const QraceTunerHardwareConfig *hardware, QraceTunerSession **session) {
    const char *qubits[] = {"q06"};
    QraceTunerSessionConfig *config = NULL;
    QraceTunerStatus status = qrace_tuner_session_config_new(qubits, 1, device, hardware, &config);
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_session_config_add_cluster(config, "cluster0", "192.0.2.10");
    }
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_session_config_set_node_config(config, nodes);
    }
    if (status == QRACE_TUNER_OK) {
        status = qrace_tuner_open(config, session);
    }
    qrace_tuner_session_config_free(config); /* the session holds its own copy */
    return status;
}

/* Tunes to a node, saying as each node starts and ends. */
static QraceTunerStatus tune(const QraceTunerSession *session, const char *target) {
    QraceTunerTune *tune = NULL;
    bool has_event = false;
    QraceTunerStatus status = qrace_tuner_start_tune(session, target, &tune);
    while (status == QRACE_TUNER_OK) {
        status = qrace_tuner_tune_advance(tune, &has_event);
        if (!has_event) {
            break;
        }
        QraceTunerEvent event;
        qrace_tuner_tune_get_event(tune, &event);
        printf("%s %s\n", event.kind == QRACE_TUNER_STARTED ? "started" : "finished", event.node);
    }
    qrace_tuner_tune_free(tune);
    return status;
}

/* device_toml, node_toml and hardware_json are the texts of your three files. */
int main(void) {
    QraceTunerDeviceConfig *device = NULL;
    QraceTunerNodeConfig *nodes = NULL;
    QraceTunerHardwareConfig *hardware = NULL;
    if (qrace_tuner_device_config_read(device_toml, QRACE_CONTROL_FORMAT_TOML, &device) != QRACE_TUNER_OK ||
        qrace_tuner_node_config_read(node_toml, QRACE_CONTROL_FORMAT_TOML, &nodes) != QRACE_TUNER_OK ||
        qrace_tuner_hardware_config_read(hardware_json, QRACE_CONTROL_FORMAT_JSON, &hardware) != QRACE_TUNER_OK) {
        fprintf(stderr, "%s\n", qrace_tuner_last_error_message());
        return 1;
    }
    QraceTunerSession *session = NULL;
    QraceTunerStatus status = open_session(device, nodes, hardware, &session);
    qrace_tuner_device_config_free(device);
    qrace_tuner_node_config_free(nodes);
    qrace_tuner_hardware_config_free(hardware);
    char *device_file = NULL;
    if (status != QRACE_TUNER_OK ||
        tune(session, "ramsey_correction") != QRACE_TUNER_OK ||
        qrace_tuner_get_device_file(session, &device_file) != QRACE_TUNER_OK) {
        fprintf(stderr, "%s\n", qrace_tuner_last_error_message());
        qrace_tuner_close(session);
        return 1;
    }
    printf("%s", device_file); /* OpenPulse */
    qrace_tuner_free_string(device_file);
    qrace_tuner_close(session);
    return 0;
}
```

`crates/interface/c/examples/tune.c` is a whole program, which the tests build and run on the twin.

## Rules

They are qrace-control's.

- **Every function returns a `QraceTunerStatus`**, but those that cannot fail. `QRACE_TUNER_OK` is 0. On
  anything else, `qrace_tuner_last_error_message()` returns the reason: a string the library owns, never null,
  valid until the calling thread next calls the library. Do not free it. A call that succeeds leaves it as
  it was.
- **What a caller gives is read and checked once.** A configuration or a device state is read from its text
  into an opaque handle, `qrace_tuner_X_read(text, format, &handle)`, which refuses anything wrong in it with
  `QRACE_TUNER_INVALID_INPUT`; the session's configuration is a handle too, which takes them. No function takes
  JSON a caller assembles.
- **What the library gives is C.** A run, its fits and its dataset are handles read through getters that
  fill C structs and arrays; the device file is OpenPulse. Attributes, which are free-form, are JSON objects.
- **Free what the library returns.** A `char **` output is yours to free with `qrace_tuner_free_string`, a
  handle with its own `_free`, and a session with `qrace_tuner_close`. Each accepts null. An output is null
  after a call that fails, so freeing it then is safe. A text or an array a getter writes is the handle's, valid
  until the handle is freed; a handle a getter gives is yours, and may outlive the one it came from.
- **One call at a time per session**, but `qrace_tuner_stop`, which may be called from any thread. A call from
  another thread waits for the one in hand. While a tune is in hand, a call is `QRACE_TUNER_INVALID_INPUT`: take
  the tune's events to the last, or free it, first. Any other handle is used by one thread at a time.
- **The library calls no function of yours.** What takes long is asked for, step by step.
- **Null is an error, not a crash.** A null argument gives `QRACE_TUNER_INVALID_INPUT`, but where null means
  none.
- **No panic crosses.** A fault of the library's gives `QRACE_TUNER_INTERNAL_ERROR`.

## Documents

| Handle | Read from | Is |
| --- | --- | --- |
| `QraceTunerDeviceConfig` | TOML, JSON | tergite-tuner's `device_config.toml`. |
| `QraceTunerNodeConfig` | TOML, JSON | Its `node_config.toml`. |
| `QraceTunerSpiConfig` | TOML, JSON | Its `spi_config.toml`: the DAC biasing each coupler, its ramp and its limit. |
| `QraceTunerLimits` | TOML, JSON | [How far a session may go](session.md#limits). |
| `QraceTunerHardwareConfig` | JSON, YAML | qblox-scheduler's hardware configuration, as qrace-control reads it. |
| `QraceTunerDeviceState` | JSON, TOML | The device state, as tergite-tuner's `results.json`. |

Each has `qrace_tuner_X_read(text, format, &handle)`, `qrace_tuner_X_to_json(handle, &json)` and
`qrace_tuner_X_free(handle)`, `X` its name in snake case. `QraceControlFormat` is `QRACE_CONTROL_FORMAT_JSON`, `QRACE_CONTROL_FORMAT_YAML`
or `QRACE_CONTROL_FORMAT_TOML`, defined alike in qrace-control's headers; a format a document is not read from is
`QRACE_TUNER_INVALID_INPUT`. A document's JSON reads back as the same document.

`qrace_tuner_device_state_to_calibration_seed(state, &toml)` gives the seed file that qrace-runner starts from, a text
to free as the JSON is.

## The session's configuration

`qrace_tuner_session_config_new(qubits, qubit_count, device_config, hardware_config, &config)` makes a
`QraceTunerSessionConfig` of what every session needs: the qubits to tune, numbered from 0 in this order in the
device file, and the two configurations. Each of these says one thing more, its name after
`qrace_tuner_session_config_`:

| Function | Says |
| --- | --- |
| `add_cluster(config, name, address)` | A cluster's address, by its name in the hardware configuration. Each needs one. |
| `set_node_config(config, node_config)` | The node configuration. |
| `set_couplers(config, couplers, coupler_count)` | The couplers to tune. They need `set_spi`. |
| `set_spi(config, spi_config, spi_port)` | The SPI configuration, and the SPI rack's port: a serial port, or `socket://HOST:PORT`. |
| `set_start(config, start)` | An earlier session's device state, to start from. |
| `set_output(config, output)` | The run's folder. Nothing is written without one. |
| `set_timeout(config, timeout_ms)` | How long a cluster may take to answer, and to run a program beyond how long it plays: from 1, and 60,000 if this is not called. |
| `add_dependency(config, node, nodes, node_count)` | The nodes that a node runs after, in place of its own. |
| `set_limits(config, limits)` | How far the session may go. Nothing is held back without them. |

A configuration holds copies of the documents, and a session one of its configuration, so each may be freed once
the call that takes it returns; `qrace_tuner_session_config_free` frees the configuration, which can open more
sessions than one before. What cannot be used by itself, such as a cluster added twice or a timeout of 0, is
`QRACE_TUNER_INVALID_INPUT` as it is said. What does not fit the rest is as the session opens: a qubit that the device
configuration lacks, a cluster of the hardware configuration with no address, couplers without `set_spi`, or an
empty output. In Rust the same is `SessionConfig`.

## Functions

| Function | Does |
| --- | --- |
| `qrace_tuner_open(config, &session)` | Checks the configuration, connects to each cluster, and opens a session. |
| `qrace_tuner_close(session)` | Frees the session and its connections, and stops a tune of it. |
| `qrace_tuner_start_tune(session, target, &tune)` | Starts running `target` and the nodes it depends on, for each element not calibrated for them. |
| `qrace_tuner_start_nodes(session, nodes, node_count, &tune)` | Starts running the nodes named, in that order, for every element, whatever they depend on: one that fails a node is not run for the nodes after it. |
| `qrace_tuner_stop(session)` | Ends a tune before its next node, and a coupler node before its next current. |
| `qrace_tuner_run_node(session, node, &run)` | Runs one node for every qubit, or every coupler, and gives its run. |
| `qrace_tuner_get_device_state(session, &state)` | The device state. |
| `qrace_tuner_get_device_file(session, &openpulse)` | The device file of the device as calibrated. |
| `qrace_tuner_dataset_read(dataset_path, &dataset)` | A recorded dataset. |
| `qrace_tuner_analyse(node, dataset, element, &fits)` | Analyses one element of a dataset, with no instrument. |
| `qrace_tuner_last_error_message()` | Why the calling thread's last call failed. |
| `qrace_tuner_free_string(text)` | Frees a string the library returned. |

### Tunes

A tune, `QraceTunerTune`, is gone through event by event. `qrace_tuner_tune_advance(tune, &has_event)` goes on to the
next, and waits for it: a node starts, or has run. `has_event` is false once every node has run. A failure that ends
the tune early is the status of the call that would have given the next event.

`qrace_tuner_tune_get_event(tune, &event)` fills a `QraceTunerEvent`: `kind` is `QRACE_TUNER_STARTED` or
`QRACE_TUNER_FINISHED`, and `node` and `elements` name the node and what it runs for, valid until the next
`qrace_tuner_tune_advance`. `qrace_tuner_tune_get_run(tune, &run)` gives the run of a node that has finished.

The nodes run on a thread of the library's, which goes on only as the next event is asked for. To leave a tune before
its last event, call `qrace_tuner_tune_end(tune)`: it stops the tune, as `qrace_tuner_stop` does, and returns once the
node in hand has run. `qrace_tuner_tune_free(tune)` frees a tune. It stops one that is not at its end too, and does not
wait: the node in hand runs on after it, and the session's next call waits for that node. A node whose start
has been told is in hand, and runs.

### Runs and fits

A run, `QraceTunerRun`, is a node's outcome for each element. `qrace_tuner_run_get_node(run, &node)` gives the name of
the node. `qrace_tuner_run_get_count` and
`qrace_tuner_run_get(run, index, &outcome)` fill a `QraceTunerOutcome`. Its `status` is `QRACE_TUNER_OK`, or that of why
the element is not calibrated, with its `message`. `qrace_tuner_run_get_fits(run, index, &fits)` gives what the analysis
of a calibrated element found, and `qrace_tuner_run_get_dataset(run, &dataset)` what the node measured. A run is freed
with `qrace_tuner_run_free`.

`qrace_tuner_fits_get_count` and `qrace_tuner_fits_get(fits, index, &fit)` fill a `QraceTunerFit`: its `name`, its
`value`, and its standard `error` where `has_error` is true. Fits are freed with `qrace_tuner_fits_free`. A
list, such as a coupler's crossings, is a fit `name[]`, its length, and a fit `name[i]` of each item:
`control_qubit_crossing_points[]`, `control_qubit_crossing_points[0]`.

### Datasets

A dataset, `QraceTunerDataset`, is what a node measured, from a run or read from the folder a session with an
`output` recorded it in. `qrace_tuner_dataset_get_attributes` gives its attributes as a JSON object;
`qrace_tuner_dataset_get_axis_count` and `qrace_tuner_dataset_get_axis` fill a `QraceTunerAxis`, its name, values
and attributes; `qrace_tuner_dataset_get_variable_count` and `qrace_tuner_dataset_get_variable` fill a
`QraceTunerVariable`, its name, the names of its axes, its values and attributes. A variable's values are in C
order over its axes, the last varying fastest: `length` is the product of the axes' lengths. A complex
variable, of I and Q, has `real` and `imaginary`; a real one has `imaginary` null. The numbers are the
library's doubles, NaN and the infinities as they are. A dataset is freed with `qrace_tuner_dataset_free`.

### The twin

Built with the `twin` feature, the library starts [qrace-control's twin](../../../../qrace-control/docs/src/reference/twin.md)
of the instruments, the wiring and the chip, for a caller to tune with no instrument. The header declares its
functions when `QRACE_TUNER_TWIN` is defined.

| Function | Does |
| --- | --- |
| `qrace_tuner_twin_chip_read(text, format, &chip)` | Reads and checks qrace-control's chip of a twin, JSON, YAML or TOML; `_to_json` and `_free` as a document's. |
| `qrace_tuner_twin_wiring_read(text, format, &wiring)` | The same of its wiring, whose values are checked too. |
| `qrace_tuner_twin_start(chip, wiring, options, &twin)` | Starts a twin on free local ports; `options` is a `QraceTunerTwinOptions` or null for the defaults. |
| `qrace_tuner_twin_get_cluster_address(twin, &address)` | The cluster's `HOST:PORT`, for the session's configuration. |
| `qrace_tuner_twin_get_rack_count(twin, &count)`, `qrace_tuner_twin_get_rack(twin, index, &rack)` | Each SPI rack's name and `socket://HOST:PORT`, for the session's `spi_port`. |
| `qrace_tuner_twin_stop(twin)` | Stops the twin and frees it. Null is ignored. |

`QraceTunerTwinOptions` holds the cluster's name in the wiring, `cluster` if null; its port, 0 for a free one;
a `seed` of the noise, the chip's if null; `modules`, a `QraceTunerModule` type by slot; and the `idn` it
answers. The twin holds copies of the chip and the wiring.

### Stopping

`qrace_tuner_stop` asks the tune to stop before its next node: a qubit's node in hand runs to its end, what it
found is stored, and `qrace_tuner_tune_advance` returns `QRACE_TUNER_STOPPED` after its last event. A coupler's
node, of a tune or of `qrace_tuner_run_node`, stops before its next current, a ramp under way where it is, and
each coupler's current is put back. A stop asked for while neither runs does nothing.

### A qubit that fails

A qubit that a node cannot calibrate is not an error of the call: `qrace_tuner_tune_advance` and `qrace_tuner_run_node`
return `QRACE_TUNER_OK`, the qubit's outcome in the run has the status of its failure, its status in the device state is
`not_calibrated`, and the nodes after it are not run for it. A call fails only when nothing could be
measured. The device file holds what the device state has: for a qubit that failed, its values from the
configuration.

### The device file

The device file is OpenPulse: a `cal` block of ports and frames, and a `defcal` for each gate, each qubit as
`$0`, `$1`, ... in the session's order. An OpenQASM 3 program that includes it as `device.inc` runs the
calibrated gates through qrace-control. Its `measure` returns a bit for a qubit whose two-state readout is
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

Give its text to qrace-control's compiler as the include `device.inc`. [The session](session.md#the-device-file)
lists its gates.

## Statuses

| Status | Value | Means |
| --- | --- | --- |
| `QRACE_TUNER_OK` | 0 | It was done. |
| `QRACE_TUNER_CONNECTION_ERROR` | 1 | An instrument could not be reached, or the connection broke. |
| `QRACE_TUNER_TIMEOUT` | 2 | An instrument did not answer in time. |
| `QRACE_TUNER_PROTOCOL_ERROR` | 3 | An instrument answered with something its protocol does not allow. |
| `QRACE_TUNER_INSTRUMENT_ERROR` | 4 | An instrument reported an error of its own. |
| `QRACE_TUNER_UNSUPPORTED` | 5 | An instrument, or something asked of it, is not supported. |
| `QRACE_TUNER_INVALID_INPUT` | 6 | A value that cannot be used. |
| `QRACE_TUNER_INTERNAL_ERROR` | 7 | A fault in qrace-tuner. |
| `QRACE_TUNER_STOPPED` | 8 | The caller stopped it. |
| `QRACE_TUNER_IO_ERROR` | 9 | A file could not be read or written. |
| `QRACE_TUNER_ANALYSIS_FAILED` | 10 | An analysis did not find what it looks for. |
