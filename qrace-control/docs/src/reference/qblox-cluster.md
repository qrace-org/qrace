# Qblox cluster

rfqontrol talks to a cluster over its SCPI port. So far it runs sequences written by hand: a
Q1ASM program with its waveforms, weights and acquisitions.

## Run a sequence

```rust
use std::time::Duration;

use rfqontrol::qblox::{Cluster, Sequence};

fn main() -> rfqontrol::Result<()> {
    let timeout = Duration::from_secs(10);
    let sequence: Sequence = serde_json::from_str(r#"{"program": "wait 100\nstop"}"#).unwrap();

    let mut cluster = Cluster::connect("192.168.0.2", timeout)?;
    cluster.upload_sequence(2, 0, &sequence)?; // slot 2, sequencer 0
    cluster.arm_sequencer(2, 0)?;
    cluster.start_sequencer(2, 0)?;
    let status = cluster.wait_for_sequencer(2, 0, timeout)?;
    println!("{:?}", status.state);
    Ok(())
}
```

`examples/run_sequence.rs` in the `rfqontrol` crate does the same from a sequence file and
prints what was acquired:

```sh
cargo run --example run_sequence -- <address> <slot> <sequencer> <sequence file>
```

## The API

| Call | What it does |
| --- | --- |
| `Cluster::connect(address, timeout)` | Connects, identifies the instrument and lists its modules. The port defaults to 5025. |
| `get_identity()`, `get_modules()` | What was learned on connecting. |
| `upload_sequence(slot, sequencer, &sequence)` | Replaces the sequencer's program, waveforms, weights and acquisitions. |
| `arm_sequencer`, `start_sequencer`, `stop_sequencer` | Control one sequencer. |
| `get_sequencer_status(slot, sequencer)` | Status, state and flags. |
| `wait_for_sequencer(slot, sequencer, timeout)` | Polls until the sequencer is no longer running. |
| `get_acquisitions(slot, sequencer)` | Everything acquired, by acquisition name. |
| `check_error_queue()` | Empties the cluster's error queue; fails if it held anything. |

Every call returns `rfqontrol::Result`. An `Error` has a `kind` and a `message`:

| Kind | Meaning |
| --- | --- |
| `Connection` | The cluster could not be reached, or the connection broke. |
| `Timeout` | No answer within the timeout. |
| `Protocol` | An answer SCPI does not allow. |
| `Instrument` | The cluster reported an error, for example a program that does not assemble. |
| `Unsupported` | Not a Qblox cluster, or one whose SCPI version is above 1.x. |
| `InvalidInput` | A slot without a module, a name with a quote, acquiring on a QCM. |

## Sequences

A `Sequence` has the layout of a qblox-instruments sequence file, so files written for
`qblox-instruments` load unchanged:

```json
{
  "program": "play 0, 0, 100\nstop",
  "waveforms": {"block": {"data": [0.5, 0.5], "index": 0}},
  "weights": {},
  "acquisitions": {"averaged": {"num_bins": 10, "index": 0}}
}
```

Acquisitions come back in the layout of qblox-instruments too: `index`, then
`acquisition.scope.path0/path1` (`data`, `out-of-range`, `avg_cnt`) and `acquisition.bins`
(`integration.path0/path1`, `threshold`, `avg_cnt`). Values are scaled as the driver scales
them. A bin nothing was acquired into is NaN, which JSON writes as `null`.

## What is supported

- QCM and QRM modules, baseband and RF. QTM and QRC modules are listed but cannot be used.
- Clusters that report SCPI version 0.x or 1.x. The lowest firmware is not pinned down yet: see
  the [roadmap](../ROADMAP.md).
- Parameters such as gain, offset and frequency are not set yet. A sequencer runs with the
  settings it already has.

## The emulator

`rfqontrol-emulator` answers SCPI on a local port as a cluster does. It checks that a program
uses Q1ASM instructions, keeps what is uploaded, and reports the states of a run. It plays and
measures nothing: a started sequencer stops at once, and its bins stay empty unless a test fills
them.

```sh
cargo run -p rfqontrol-emulator -- qblox --port 5025 --module 2=qcm --module 4=qrm
```

In Rust tests, `rfqontrol_emulator::qblox::ClusterEmulator::start` runs one on a free port.

## The protocol

Commands are lines of text over TCP port 5025, ending in a line feed. Answers end in a carriage
return and a line feed. Binary data travels as an IEEE 488.2 block: `#`, one digit giving the
number of length digits, the length, then that many bytes.

| Step | Commands |
| --- | --- |
| Identify | `*IDN?`, `*DESCribe?` |
| Error queue | `SYSTem:ERRor:COUNt?`, `SYSTem:ERRor:NEXT?` |
| Program | `SLOT<s>:SEQuencer<q>:PROGram <block>`, then `SLOT<s>:STATus:ASSEMbler:SUCCess?` and `...:LOG?` |
| Waveforms | `...:AWG:WLISt:WAVeform:DELete "all"`, `:NEW "<name>",<length>,0`, `:DATA "<name>",<block>`, `:INDex "<name>",<index>` |
| Weights | The same under `...:ACQ:WLISt:WEIght` |
| Acquisitions | `...:ACQ:ALISt:ACQuisition:DELete "all"`, `:NEW "<name>",<bins>`, `:INDex "<name>",<index>` |
| Run | `...:ARM`, `...:START`, `...:STOP`, `...:STATE?` |
| Results | `...:ACQ:ALISt?` |

Samples are 32-bit floats, least significant byte first. The program is sent without comments
or blank lines. These commands are the same in every SCPI version up to 1.2.
