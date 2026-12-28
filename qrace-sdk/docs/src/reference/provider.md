# Running on a backend

A backend is a quantum computer, or a simulator of one, that takes jobs through a server. The server is
[tergite-frontend](https://github.com/tergite/tergite-frontend)'s API, which knows the backends and who may use them,
and each backend is a tergite-backend or a tergite-backend-rs. alqontrol sends them jobs as the
[tergite SDK](https://github.com/tergite/tergite) does for a circuit of Qiskit.

```rust
use alqontrol::{Provider, RunOptions, TranspileOptions, transpile};

let provider = Provider::new("http://localhost:8002", Some(token))?;
let backend = provider.get_backend("sim_2q")?;

let fitted = transpile(&circuit, &backend.target()?, &TranspileOptions::default())?;
let job = backend.run(&[fitted.circuit], &RunOptions { shots: 1000 })?;

println!("{:?}", job.result()?.counts[0]);
```

[Running on a backend](../running-on-a-backend.md) has a whole program, and so has
`crates/interface/rust/examples/run_on_backend.rs`.

## The server

`Provider::new(url, token)` takes the address of the server, wherever it is:

| The server is | URL |
| --- | --- |
| On the internet | `https://api.example.com` |
| On another computer of the network | `http://192.168.1.20:8002` |
| On this computer | `http://localhost:8002` |

- **The token** is the app token that the server's dashboard gives an account. A server that asks for none is given none.
- **Use `https`** for a server that is not on this computer: with `http`, anyone on the way can read the token. The
  certificates that the operating system trusts are trusted here.
- **The backend is reached too.** The server says where a job is to be sent, which is the URL that the backend
  told it. A backend that calls itself `http://localhost:8000` can only be sent jobs from its own computer: its
  settings must name an address that yours can reach.
- **The frontend and the backend both run**, also when all is on one computer: the backend takes a job only with the
  token that the server asked it for.

## Backends

| | |
| --- | --- |
| `provider.backends()` | Those the server knows, offline ones too |
| `provider.get_backend(name)` | The one of a name |
| `backend.name`, `version`, `description` | What the server says of it |
| `backend.num_qubits`, `is_online`, `is_simulator` | How many qubits it has, whether it takes jobs, and whether it simulates |
| `backend.target()` | Its gates and couplings, to [fit a circuit](transpiler.md) to |

A target has the gates `rz`, `sx`, `x` and `rx`, and `cz` on the pairs of qubits whose coupler is in the latest
calibration. Qubit 0 is the first qubit of the backend, whatever the backend calls it.

What a backend is does not change by itself: ask for it again to know whether it is online now.

## Jobs

`backend.run(circuits, options)` sends one circuit or several as one job, and gives the job without waiting for it. The
one option is `shots`, how many times each circuit is run: 1024 unless told otherwise. A circuit whose
[parameters](circuit.md#parameters) have no values is refused before anything is sent.

| | |
| --- | --- |
| `job.job_id()` | The id that `provider.job(job_id)` finds it by, from this program or another |
| `job.status()` | `Queued`, `Running`, `Done`, `Cancelled` or `Failed`, asked of the server |
| `job.wait(timeout)` | The same, once the job has ended or the time is over |
| `job.result()` | What was measured. It waits for the end of the job |
| `job.cancel()` | Asks the backend to cancel it. Only the program that sent a job can |

A result has the `shots`, and the `counts` of each circuit in the order they were sent, with the keys that
[a simulation](simulator.md#counts) has.

**A job found by its id may have one register.** The server keeps how many bits a circuit has and not how they are
named, so the key `10 0` of two registers is `100` there.

## What goes wrong

| Kind | When |
| --- | --- |
| `Connection` | The server or the backend cannot be reached |
| `Timeout` | It did not answer: 30 seconds for a question, 5 minutes for sending a job |
| `InvalidInput` | It refused what it was asked, and says why: a token it does not know, too many shots, a gate it lacks |
| `Instrument` | It failed itself, or the job did or was cancelled |

A job that could not be sent is deleted at the server, so that none is left there waiting for good.
