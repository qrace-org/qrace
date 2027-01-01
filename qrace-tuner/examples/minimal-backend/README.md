# A minimal quantum backend

A quantum computer's backend in one file, in ten languages. It calibrates a chip with qrace-tuner, then takes
OpenQASM 3 programs over HTTP and runs them with qrace-control on the calibrated gates. The calibrations are OpenPulse,
so a program may call them, change them, or play pulses of its own.

It is a picture of what [qrace-runner](https://github.com/qrace-org/qrace-cloud) does, to read and to start from. It has no
users, no database and no bookings, and forgets its jobs when it stops.

| Language | File |
| --- | --- |
| C++ | [backend.cpp](./cpp/backend.cpp) |
| C# | [Backend.cs](./csharp/Backend.cs) |
| Dart | [backend.dart](./dart/backend.dart) |
| Go | [main.go](./go/main.go) |
| Java | [Backend.java](./java/Backend.java) |
| JavaScript | [backend.mjs](./javascript/backend.mjs) |
| Python | [backend.py](./python/backend.py) |
| R | [backend.R](./r/backend.R) |
| Ruby | [backend.rb](./ruby/backend.rb) |
| Swift | [main.swift](./swift/main.swift) |

Each uses the packages of qrace-control and qrace-tuner and its language's standard library, and nothing else. For
Rust there is [qrace-runner](https://github.com/qrace-org/qrace-cloud) itself.

## Run it

Python is the shortest to start, from the folder `qrace-tuner`:

```shell
cd bindings/python
uv run python ../../examples/minimal-backend/python/backend.py ../../crates/tuner/tests/chips/two_transmons
```

The arguments are the folder of a chip, then a port, 8000 if left out, then the address of a cluster and the port
of the SPI rack that biases the coupler. Without those two the backend starts a twin of the chip. In another terminal,
from `qrace-tuner` again:

```shell
curl --data-binary @examples/minimal-backend/jobs/one.qasm "localhost:8000/jobs?shots=1000"
curl localhost:8000/jobs/0
```

The second answers, once the job is done:

```json
{"job_id": 0, "status": "successful", "counts": {"01": 985, "00": 15}}
```

| Request | Does |
| --- | --- |
| `POST /jobs?shots=1000` | Puts the program in the body in the queue, and gives the job. `shots`, 1000 if left out, is the only parameter. |
| `GET /jobs/{job_id}` | Gives the job: its `status`, which is `pending`, `executing`, `successful` or `failed`, and its `counts` or its `error`. |
| `GET /dynamic-properties` | Gives what the calibration found of each qubit and coupler. |
| `POST /recalibration/init` | Calibrates the chip again, after the jobs that wait. |
| `GET /health` | Says that the backend is up. |

R does one thing at a time: its backend answers when the job, or the calibration, is done.

These servers are to be read, not put on a network: they know no users, and most serve one client at a time, so one that
stalls holds up the others. All but R's can be reached from their own computer alone; R cannot limit that.

## Programs

[jobs](./jobs) has a program with a calibrated gate, one that entangles two qubits with a CZ, one with pulses of its
own, and three that are refused. A program includes `device.inc`, which has the calibrations, and measures into each bit
of its one register, `bit[n] c`. Bits after the last one that is measured are left out of the counts.

```openqasm
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

bit[1] c;
reset $0;
x $0;
c[0] = measure $0;
```

## How it works

1. A `Session` of the tuner finds each qubit's frequencies and pulses, and the CZ of their coupler, and writes them as
   `defcal`s.
2. The backend measures each qubit in 0 and in 1. The line halfway between the two is written into the `defcal` of
   `measure`, so that the cluster itself gives a 0 or a 1.
3. A job's program is compiled with those calibrations as `device.inc`, and run on the cluster.
4. One worker does the calibrations and the jobs in turn, as the chip does one thing at a time.

## Check it

[check.py](./check.py) starts a backend, sends it the programs and looks at the counts. The tests of each language's
package run it, as in `bindings/java/scripts/test.sh`; Go's is `bindings/go/scripts/test-backend.sh`.
