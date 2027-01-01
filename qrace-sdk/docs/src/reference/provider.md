# Running on a backend

A backend is a quantum computer, or a simulator of one, that takes jobs through a server. The server is a
[qrace-cloud](https://qrace-org.github.io/qrace-cloud/latest/), which knows some backends and who may use them, or
[a qrace-runner](#straight-to-a-runner), which has the backend itself.

```rust
use qrace::{Provider, RunOptions, TranspileOptions, transpile};

let provider = Provider::new("https://cloud.example.com/api/v1", token)?;
let backend = provider.get_backend("sim_2q")?;

let fitted = transpile(&circuit, &backend.target()?, &TranspileOptions::default())?;
let options = RunOptions { shots: 1000, ..RunOptions::default() };
let job = backend.run(&[fitted.circuit], &options)?;

println!("{:?}", job.result()?.counts[0]);
```

`crates/interface/rust/examples/run_on_backend.rs` is a whole program, and
[each language](../running-on-a-backend.md) has one too.

## The cloud

`Provider::new(url, token)` takes the address of the cloud's API, wherever it is:

| The cloud is | URL |
| --- | --- |
| On the internet | `https://cloud.example.com/api/v1` |
| On another computer of the network | `http://192.168.1.20:8012/api/v1` |
| On this computer | `http://localhost:8012/api/v1` |

- **The token** is one that you make on the cloud's page Tokens, for one of your projects. Its jobs take the time of that
  project. A token that is for no project is needed to [see projects and ask for time](#projects-and-their-time), and to
  [book](#bookings). Its jobs must name [a `project_id`](#jobs).
- **Use `https`** for a cloud that is not on this computer: with `http`, anyone on the way can read the token. The
  certificates that the operating system trusts are trusted here.

## Straight to a runner

A runner also takes jobs from a program whose public key its admin has registered, with no cloud in between. A key
is to a runner what an API key is to a web service, except that it is never sent: each request is signed with it.

```rust,ignore
let provider = Provider::with_key("http://192.168.1.20:8010", "lab-laptop", "lab-laptop.key")?;
```

1. Make a pair of keys. The first file is yours alone, and the second is for the admin:

   ```shell
   (umask 077; openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:3072 -out lab-laptop.key)
   openssl pkey -in lab-laptop.key -pubout -out lab-laptop.pem
   ```

2. The admin registers `lab-laptop.pem` under a name, as ["Registered clients"](https://qrace-org.github.io/qrace-cloud/latest/runner/auth.html#registered-clients)
   says, with the networks it may be used from and the day it expires.
3. Give `Provider::with_key` the URL of the runner, that name and the file of the private key. The rest is as with a
   cloud: the same `Backend` and `Job`.

- **`provider.for_user(user)`** is the same runner asked for one of your own users, whose jobs no other user sees. With
  it a server sends jobs for the people who use it. Check who they are first: the runner takes your word for it. A
  user is named with letters, digits and any of `-_.@`.
- **Keep the private key to yourself**: readable by its owner only, out of version control, and one for each program at
  each runner. A key that every user of the computer can read is refused. The admin cuts one off by taking it out of
  the runner's file.
- **Use `https`** here too, unless all is on one computer. A signature keeps a request from being changed or sent again,
  not from being read, and the answers are not signed.
- **The URL is that of the runner's root.** A path in it is not signed, so it works only behind a proxy that takes it
  away again.
- **The clock must be right**, as a request holds for a short time only.
- **A refusal says only `user not authenticated`**, whatever is wrong. The reason is in the runner's log: a name or a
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
| `project_id` | The [project](#projects-and-their-time) whose time the job takes, for a token that is for none |

| | |
| --- | --- |
| `job.job_id()` | The id that `provider.job(job_id)` finds it by, from this program or another |
| `job.status()` | `Queued`, `Running`, `Done`, `Cancelled` or `Failed`, asked of the server until the job has ended. `is_final()` of it says whether the job has ended |
| `job.wait(timeout)` | The same, once the job has ended or the time is over |
| `job.result()` | What was measured. It waits for the end of the job |
| `job.data()`, `job.save_data(path)` | [All that was measured](#the-data-of-a-job), to read here or to keep in a file |
| `job.cancel()` | Asks the backend to cancel it |

A result has the `shots`, and the `counts` of each circuit in the order they were sent, with the keys that
[a simulation](simulator.md#counts) has. Its `memory` has the key of each shot, in the order the shots were run.

**A job found by its id has one register.** The server keeps how many bits a circuit has and not how they are
named, so the key `10 0` of two registers is `100` there.

## Projects and their time

A cloud takes the time of a job from a project. A runner has no projects.

| | |
| --- | --- |
| `provider.projects()` | Your projects, by name |
| `project.id`, `name`, `description` | Which one it is |
| `project.qpu_seconds` | The time left. The last job may have made it negative |
| `project.is_active`, `is_personal`, `is_pulse_allowed` | Whether it may run jobs, whether it is yours alone, and whether its jobs may have pulses of their own |
| `provider.create_time_request(project_id, qpu_seconds, reason)` | Asks the administrators for more time, and gives the id of the request |
| `provider.requests()` | All that you asked for, the newest first |
| `request.status`, `answer`, `granted_qpu_seconds` | `Pending`, `Granted`, `Declined` or `Withdrawn`, what the administrators said, and the time they gave |
| `request.id`, `kind`, `project_name`, `qpu_seconds`, `reason`, `created_at` | What you asked for, and when |

```rust,ignore
for project in provider.projects()? {
    if project.qpu_seconds < 60.0 {
        provider.create_time_request(&project.id, 3600.0, "One more sweep of the couplers")?;
    }
}
```

## Bookings

A booking keeps a backend of a cloud for one user: meanwhile it runs only their jobs. A runner takes no bookings.

| | |
| --- | --- |
| `backend.booking_rules()` | What the backend allows: the `min_length` and `max_length` of a booking, how many start on one day, `max_per_day`, how far ahead, `max_days_ahead`, and how long its user may leave the backend idle, `max_idle_time` |
| `backend.bookings()`, `backend.my_bookings()` | Those that have not ended, of everyone or your own, by when they start |
| `booking.id`, `starts_at`, `ends_at` | Which one it is, and when |
| `booking.user_id` | Whose it is. It is empty for a booking of someone else, unless you are an administrator |
| `backend.create_booking(starts_at, ends_at)` | Books the backend, and gives the id of the booking |
| `backend.change_booking(booking_id, starts_at, ends_at)` | Moves one that has not started |
| `backend.cancel_booking(booking_id)` | Cancels one that has not started |

```rust,ignore
let starts_at = SystemTime::now() + Duration::from_secs(3600);
let booking_id = backend.create_booking(starts_at, starts_at + Duration::from_secs(1800))?;
```

- **A booking that cannot be is refused**, and the error says why: another is in the way, or the rules do not allow it.
- **An idle booking is lent out.** Once its user has run nothing for the `max_idle_time` of the rules, the backend runs jobs
  of others too.

## Shots, points and signals

A qubit is read by a signal that comes back from its resonator. The backend makes that signal one point in the IQ plane,
and the point a 0 or a 1. `meas_level` says how far it goes, by Qiskit's names and numbers:

| Level | What a result has | `meas_return` |
| --- | --- | --- |
| 2, `Classified` | The `counts` and the `memory` of each circuit | Always each shot |
| 1, `Kerneled` | The `points` of each circuit: a list for each bit that was measured, the lowest first | `Single` for each shot, or `Average` for their mean |
| 0, `Raw` | The same, with the signal at each nanosecond | Always `Average` |

At level 0 the backend runs a circuit once for each of its measurements, as a module of a Qblox cluster records one
signal at a time, of at most 16,384 ns.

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

- **A program gets the data of every job of its user**, and cancels it, also of one that another program sent.
- **The file is a `.npz` file**, as numpy writes them, laid out as
  [qrace-control's datasets](https://github.com/qrace-org/qrace/blob/main/qrace-control/docs/src/reference/datasets.md) are.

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
| `Connection` | The server cannot be reached |
| `Timeout` | It was silent for 30 seconds, or took more than 5 minutes to check a job that it was sent. A long download may take longer, as long as more of it keeps coming |
| `InvalidInput` | It refused what it was asked, and says why: a token or a key it does not know, too many shots, a gate it lacks |
| `Instrument` | It failed itself, or the job did or was cancelled |
| `Unsupported` | The provider cannot do it: a runner has no projects, requests and bookings, and only a provider with a key has `for_user` |

**A server that sends its callers to another address is not followed**, as whoever is there could use the token or the
signature. The error says which address: give the provider that one, if it is right.

**A proxy is used if the environment names one**, in `HTTPS_PROXY`, `HTTP_PROXY` or `ALL_PROXY`, but for the hosts in
`NO_PROXY`. A runner then sees the proxy's address, which must be in the networks its admin
allows.

A job that could not be sent is deleted at the server, so that none is left there waiting for good.
