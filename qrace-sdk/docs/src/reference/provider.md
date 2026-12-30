# Running on a backend

A backend is a quantum computer, or a simulator of one, that takes jobs through a server. The server is
[tergite-frontend](https://github.com/tergite/tergite-frontend)'s API, which knows the backends and who may use them,
and each backend is a tergite-backend or a qrace-backend. qrace sends them jobs as the
[tergite SDK](https://github.com/tergite/tergite) does for a circuit of Qiskit.

```rust
use qrace_sdk::{Provider, RunOptions, TranspileOptions, transpile};

let provider = Provider::new("http://localhost:8002", Some(token))?;
let backend = provider.get_backend("sim_2q")?;

let fitted = transpile(&circuit, &backend.target()?, &TranspileOptions::default())?;
let options = RunOptions { shots: 1000, ..RunOptions::default() };
let job = backend.run(&[fitted.circuit], &options)?;

println!("{:?}", job.result()?.counts[0]);
```

`crates/interface/rust/examples/run_on_backend.rs` is a whole program, and
[each language](../running-on-a-backend.md) has one too.

## The server

`Provider::new(url, token)` takes the address of the server, wherever it is:

| The server is | URL |
| --- | --- |
| On the internet | `https://api.example.com` |
| On another computer of the network | `http://192.168.1.20:8002` |
| On this computer | `http://localhost:8002` |

- **The token** is the app token that the server's dashboard gives an account. One that asks for none is given none.
- **Use `https`** for a server that is not on this computer: with `http`, anyone on the way can read the token. The
  certificates that the operating system trusts are trusted here.
- **The backend is reached too.** The server says where a job is to be sent, which is the URL that the backend
  told it. A backend that calls itself `http://localhost:8010` can only be sent jobs from its own computer: its
  settings must name an address that yours can reach.
- **The frontend and the backend both run**, also when all is on one computer: the backend takes a job only with the
  token that the server asked it for. Without a frontend, a program needs [a key](#straight-to-a-backend).

## Straight to a backend

A backend also takes jobs from a program whose public key its admin has registered, with no frontend in between. A key
is to a backend what an API key is to a web service, except that it is never sent: each request is signed with it.

```rust,ignore
let provider = Provider::with_key("http://192.168.1.20:8010", "lab-laptop", "lab-laptop.key")?;
```

1. Make a pair of keys. The first file is yours alone, and the second is for the admin:

   ```shell
   (umask 077; openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:3072 -out lab-laptop.key)
   openssl pkey -in lab-laptop.key -pubout -out lab-laptop.pem
   ```

2. The admin registers `lab-laptop.pem` under a name, as "Registered clients" of qrace-backend's `docs/auth.md`
   says, with the networks it may be used from and the day it expires.
3. Give `Provider::with_key` the URL of the backend, that name and the file of the private key. The rest is as with a
   frontend: the same `Backend` and `Job`.

- **`provider.for_user(user)`** is the same backend asked for one of your own users, whose jobs no other user sees. With
  it a server sends jobs for the people who use it, as a frontend does. Check who they are first: the backend takes your
  word for it. A user is named with letters, digits and any of `-_.@`.
- **Keep the private key to yourself**: readable by its owner only, out of version control, and one for each program at
  each backend. A key that every user of the computer can read is refused. The admin cuts one off by taking it out of
  the backend's file.
- **Use `https`** here too, unless all is on one computer. A signature keeps a request from being changed or sent again,
  not from being read, and the answers are not signed.
- **The URL is that of the backend's root.** A path in it is not signed, so it works only behind a proxy that takes it
  away again.
- **The clock must be right**, as a request holds for a short time only.
- **A refusal says only `user not authenticated`**, whatever is wrong. The reason is in the backend's log: a name or a
  key it does not know, a key that has expired, a network that is not allowed, or a clock that is off.

## Backends

| | |
| --- | --- |
| `provider.backends()` | Those the server knows, offline ones too |
| `provider.get_backend(name)` | The one of a name |
| `backend.name`, `version`, `description` | What the server says of it |
| `backend.num_qubits`, `is_online`, `is_simulator` | How many qubits it has, whether it is in use, and whether it simulates |
| `backend.target()` | Its gates and couplings, to [fit a circuit](transpiler.md) to |

A target has the gates `rz`, `sx`, `x` and `rx`, and `cz` on the pairs of qubits whose coupler is in the latest
calibration. Qubit 0 is the first qubit of the backend, whatever the backend calls it.

What a backend is does not change by itself: ask for it again to know whether it is online now. A backend that is asked
with a key says there whether its admin has it in use. One that is switched off for a while is still online, and refuses
a job.

## Jobs

`backend.run(circuits, options)` sends one circuit or several as one job, and gives the job without waiting for it. A
circuit whose [parameters](circuit.md#parameters) have no values is refused before anything is sent.

| Option | |
| --- | --- |
| `shots` | How many times each circuit is run: 1024 unless told otherwise |
| `meas_level` | [How far the backend works out what it measures](#shots-points-and-signals): bits unless told otherwise |
| `meas_return` | Whether the points of each shot are sent, as they are unless told otherwise, or only their mean |

| | |
| --- | --- |
| `job.job_id()` | The id that `provider.job(job_id)` finds it by, from this program or another |
| `job.status()` | `Queued`, `Running`, `Done`, `Cancelled` or `Failed`, asked of the server |
| `job.wait(timeout)` | The same, once the job has ended or the time is over |
| `job.result()` | What was measured. It waits for the end of the job |
| `job.data()`, `job.save_data(path)` | [All that was measured](#the-data-of-a-job), to read here or to keep in a file |
| `job.cancel()` | Asks the backend to cancel it. At a frontend, only the program that sent a job can |

A result has the `shots`, and the `counts` of each circuit in the order they were sent, with the keys that
[a simulation](simulator.md#counts) has. Its `memory` has the key of each shot, in the order the shots were run.

**A job found by its id may have one register.** The server keeps how many bits a circuit has and not how they are
named, so the key `10 0` of two registers is `100` there.

## Shots, points and signals

A qubit is read by a signal that comes back from its resonator. The backend makes that signal one point in the IQ plane,
and the point a 0 or a 1. `meas_level` says how far it goes, by Qiskit's names and numbers:

| Level | What a result has | `meas_return` |
| --- | --- | --- |
| 2, `Classified` | The `counts` and the `memory` of each circuit | Always each shot |
| 1, `Kerneled` | The `points` of each circuit: a list for each bit that was measured, the lowest first | `Single` for each shot, or `Average` for their mean |
| 0, `Raw` | The same, with the signal at each nanosecond | Always `Average` |

At level 0 the backend runs a circuit once for each of its measurements, as a module of a Qblox cluster records one
signal at a time, of at most 16,384 ns. A tergite-backend refuses such a job. Today's tergite-frontend cannot
store its result, so there `result` would wait for ever: send it [straight to a backend](#straight-to-a-backend).

A bit that is measured twice has the points of the last time in a result. The data of a job have both.

## The data of a job

A backend keeps all that a job measured in a file, whatever the level: at level 2 it has the points that the bits were
worked out from. `job.data()` reads it, and `job.save_data(path)` saves it for `JobData::read(path)` to read later, in any
of the languages.

| | |
| --- | --- |
| `data.job_id`, `shots`, `meas_level`, `meas_return` | How the job was run |
| `data.measurements` | Each measurement of the first circuit, in order, then those of the second |
| `measurement.circuit`, `qubit`, `clbit` | The place of its circuit in the job, the number that the backend's owners know the qubit by, as 12 of `q12`, and the bit |
| `measurement.points` | A point for each shot, or only their mean, or the signal |
| `measurement.frequency`, `start` | Of a signal, what makes it a point: see below |

- **At a frontend, only the program that sent a job gets its data**, as the backend asks for the job's own token. With
  [a key](#straight-to-a-backend), a program gets the data of every job of its user.
- **The file is a `.npz` file**, as numpy writes them, laid out as
  [qrace-control's datasets](https://github.com/qrace-org/qrace/blob/main/qrace-control/docs/src/reference/datasets.md) are. A tergite-backend keeps HDF5
  files instead: `save_data` saves one as it is, and `data` refuses it.

For analysis in Python, with numpy and xarray:

```python,ignore
import numpy
import xarray

data = JobData.read("job.npz")
points = {f"q{found.qubit}": ("shot", found.points()) for found in data.measurements if found.circuit == 0}
print(xarray.Dataset(points).mean("shot"))

# The same without qrace:
print(numpy.load("job.npz")["circuit0_measurement0"])
```

**A signal is not mixed down.** It is still at its `frequency`, the phase of which is zero `start` seconds before the first
point. The mean of the signal, turned back by that phase, is the point of level 1:

```python,ignore
signal = numpy.array(measurement.points())
time = measurement.start + numpy.arange(len(signal)) * 1e-9
point = numpy.mean(signal * numpy.exp(-2j * numpy.pi * measurement.frequency * time))
```

A result or a file of more than 2 GB is not read: that is some 40 million points in a result, so send fewer shots at a
time, or ask for their mean.

## What goes wrong

| Kind | When |
| --- | --- |
| `Connection` | The server or the backend cannot be reached |
| `Timeout` | It took too long: 30 seconds to begin an answer, 5 minutes to take a job or to send a result |
| `InvalidInput` | It refused what it was asked, and says why: a token or a key it does not know, too many shots, a gate it lacks |
| `Instrument` | It failed itself, or the job did or was cancelled |

**A server that sends its callers to another address is not followed**, as whoever is there could use the token or the
signature. The error says which address: give the provider that one, if it is right.

**A proxy is used if the environment names one**, in `HTTPS_PROXY`, `HTTP_PROXY` or `ALL_PROXY`, but for the hosts in
`NO_PROXY`. A backend that is asked with a key then sees the proxy's address, which must be in the networks its admin
allows.

A job that could not be sent is deleted at the server, so that none is left there waiting for good.
