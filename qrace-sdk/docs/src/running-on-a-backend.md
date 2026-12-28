# Running on a backend

A quantum computer that others use too is run through a server: you send it a circuit as a job, the job waits for its
turn, and you ask for what it measured. The server can be anywhere, also on this computer.

```text
 your program ──► alqontrol ──► tergite-frontend: who may use what
                      │
                      └───────► tergite-backend-rs: compiles the job with rfqontrol ──► instruments, or their twin
```

You need the URL of the server, an app token from its dashboard, and the name of a backend. This program
[fits](reference/transpiler.md) a Bell pair to the backend, runs it 1000 times and prints the counts: mostly `00` and
`11`, and a few others as a real device has noise.

```rust
use alqontrol::{Provider, QuantumCircuit, RunOptions, TranspileOptions, transpile};

fn main() -> alqontrol::Result<()> {
    let provider = Provider::new("http://localhost:8002", Some("my-app-token"))?;
    let backend = provider.get_backend("sim_2q")?;

    let mut circuit = QuantumCircuit::new(2, 0)?;
    circuit.h(0)?;
    circuit.cx(0, 1)?;
    circuit.measure_all()?;
    let fitted = transpile(&circuit, &backend.target()?, &TranspileOptions::default())?;

    let job = backend.run(&[fitted.circuit], &RunOptions { shots: 1000 })?;
    println!("{:?}", job.result()?.counts[0]);
    Ok(())
}
```

A job may wait for hours. Its id finds it again from another program, on another day: `provider.job(job_id)`.
[The reference](reference/provider.md) has the rest: what a job says of itself, and what can go wrong.
