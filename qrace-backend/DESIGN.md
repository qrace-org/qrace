# Tergite Backend — Design

A map of the backend for contributors: what its parts are, how a job moves through them, and
where to find things in the code. Each topic links to a page in [docs/](docs) with the
details. How to set up, test and follow the code conventions is in
[CONTRIBUTING.md](CONTRIBUTING.md).

## What it is

`tergite-backend`, the Backend Control Computer (BCC), is the device-facing half of the
[Tergite stack](https://tergite.github.io/). It runs the jobs of one or more quantum devices:
real ones on Qblox clusters through rfqontrol, or simulated ones.
Users reach it only to upload a job; everything else goes through MSS, the Main Service
Server in [tergite-frontend](https://github.com/tergite/tergite-frontend).

| Part | Path | Role |
| --- | --- | --- |
| **API** | `crates/bcc-api/` | The REST API that MSS and the SDK call: jobs, bookings, users, device properties, recalibration, switch. It reads each uploaded job's circuits with rfqontrol, to refuse what the device cannot run. |
| **Workers** | `crates/bcc-scheduler/` | Run each job's stages and the recalibrations, taking them from the SQL database. |
| **Executor** | `crates/bcc-executor/` | Compiles OpenQASM 3 circuits to the device's native programs and runs them, and recalibrates the device with its calibrator. |

It is one Rust binary, `bcc`, with rfqontrol and rfqontrol-tuner linked into it.

## How it fits in

```mermaid
flowchart LR
    SDK["tergite SDK"]
    MSS["MSS (tergite-frontend)"]

    subgraph backend ["tergite-backend"]
      API["API<br/>:8000"]
      Heavy["heavy worker<br/>(one per device)"]
      Light["light workers"]
      SQL[("SQL database")]
      Files[("storage root")]
    end

    Cluster["Qblox clusters"]

    SDK -->|"REST"| MSS
    SDK -->|"job upload"| API
    MSS -->|"signed HTTP"| API
    Heavy -->|"websocket events"| MSS
    Light -->|"websocket events"| MSS
    API --> SQL
    Heavy --> SQL
    Light --> SQL
    API --> Files
    Heavy --> Files
    Light --> Files
    Heavy --> Cluster
```

BCC and MSS meet in three places:

1. **MSS calls BCC** over HTTP, signed with MSS's key. See [docs/auth.md](docs/auth.md).
2. **BCC tells MSS** what happened (a device started, recalibrated, a job ended) with events on
   a websocket. See [docs/mss_events.md](docs/mss_events.md).
3. **Job tokens.** MSS gets a token from BCC for each job and hands it to the user's SDK,
   which uploads the job to BCC directly with it.

## A job's journey

```mermaid
sequenceDiagram
    participant C as SDK
    participant M as MSS
    participant A as API
    participant D as SQL database
    participant H as Heavy worker
    participant L as Light worker

    C->>M: POST /jobs
    M->>A: POST /token
    A-->>M: job token
    M-->>C: upload URL and token
    C->>A: POST /jobs, job file
    A->>D: insert the job
    A->>H: wake up
    H->>D: claim it, compile it, estimate its duration
    H->>D: claim it when the bookings allow, run it, save the results
    H->>L: wake up
    L->>D: claim it, turn IQ points into counts
    L-->>M: job_updated, with the results
```

There is no message queue. A job is a row in the SQL `job` table, and the workers query that
table to decide what to run next, with the booking rules in the query. Workers that have
nothing to do sleep until the API or another worker wakes them with a UDP datagram.

How the stages, the booking rules, wake-ups and timeouts work:
[docs/dispatcher.md](docs/dispatcher.md). The booking rules as users see them:
[docs/booking_and_queuing.md](docs/booking_and_queuing.md).

## Code map

```
.
├── crates/
│   ├── bcc/             # the `bcc` command: start, serve, worker, check-gate-level
│   ├── bcc-api/         # HTTP: routes, authentication, error mapping
│   ├── bcc-scheduler/   # jobs' stages, the dispatcher, recalibration, the supervisor
│   ├── bcc-executor/    # running circuits on the clusters or the twin
│   ├── bcc-calibrator/  # recalibration with rfqontrol-tuner
│   ├── bcc-device/      # reading, refusing and compiling circuits
│   ├── bcc-results/     # result files, memory, discrimination
│   ├── bcc-mss/         # the client to MSS, its events, signatures and job tokens
│   ├── bcc-db/          # the SQL database: tables, queries, migrations
│   └── bcc-config/      # each device's settings and config files
├── tests/fixtures/      # the simulated devices' configs, shared by the tests
├── pkg/                 # the deb, the macOS installer, provisioning
├── docs/
└── dev/                 # start_bcc.sh, the OpenAPI schema
```

### Layers

The crates depend one way: `bcc` on the API and the scheduler, those on the executor, device,
results, MSS and database crates, and all on `bcc-config`, which depends on none of them.
Cargo refuses a cycle.

- A **route** resolves what it depends on, calls one or two functions of the crates below and
  returns the result. SQL, MSS's protocol and the executor live below it.
- A function takes the device's resources as an argument and never reaches for a global. This
  is what lets one process serve several devices, and lets tests swap the executor, through the
  `Executor` trait.

## Runtime

### Processes

`bcc start` runs these as child processes:

| Process | Does |
| --- | --- |
| API | answers HTTP, on a Tokio runtime |
| Heavy worker, one per device | preprocessing, execution and recalibration: the work that needs the instruments |
| Light workers | postprocessing for every device: the work that does not |

A worker that stops, or that `bcc start` kills as stuck, is restarted alone, after a delay
that doubles from 10 s up to 5 minutes while it keeps stopping, so one device's failing heavy
worker leaves the other devices running. The API stopping, or stuck, stops them all, so the
service manager restarts the backend as a whole: the API serves every device, so none is
reachable without it, and systemd then shows, and limits, a backend that keeps failing. See
[docs/dispatcher.md](docs/dispatcher.md#timeouts-and-stuck-processes).

### Startup

Each process reads each device's settings once, as it starts, and passes them down with what
it opens from them: the database, job store, MSS client, keys, and in a heavy worker the
executor.

- The **API** creates each device's folders, migrates the database and schedules the first
  recalibration.
- A **heavy worker** also migrates (it may start first), loads the executor, saves the
  device's properties and calibration and sends them to MSS.
- Migrations run under a file lock at the storage root, so processes don't race.

### A request's path

1. A request under `/<device>/...` goes to that device; any other path goes to the first
   device.
2. CORS, if a device sets `BCC_CORS_ORIGINS`.
3. The reply is given the `X-Request-ID` header.
4. The route is given its device's resources, after MSS's signature or the job token is
   checked ([docs/auth.md](docs/auth.md)).
5. An error becomes its status code and `detail`.

## Devices

One process tree can serve several devices, one env file each. A device is named by its
`BCC_DEFAULT_PREFIX`, and everything it owns (jobs, bookings, switch, recalibrations,
executor, files) is keyed by that name. Databases may be shared between devices. How to run
several: [docs/deployment.md](docs/deployment.md#serve-several-devices-from-one-process).

## Data

**SQL** (`BCC_BOOKING_DB_URL`, SQLite by default; PostgreSQL works too):

| Table | Holds |
| --- | --- |
| `user`, `booking` | users who have booked or submitted, shared by the devices of the database, and each device's bookings |
| `job` | each device's jobs and their stages |
| `recalibration` | recalibrations done, kept for `BCC_RECALIBRATIONS_TTL`, running and due |
| `device_parameters` | each device's properties and calibration |
| `switched_off_device` | devices that are switched off |
| `mss_nonce` | MSS's request ids, against replays |
| `mss_event` | events kept while MSS was unreachable |

The API and the heavy workers migrate it as they start, recording the revision in
`alembic_version`, as the Python backend did, so a database it left is taken over as it is.
`crates/bcc-db/tests/migrations.rs` checks the resulting schema. On SQLite the database runs in WAL mode, so it wants a local disk.

**Files**, under `<BCC_STORAGE_ROOT>/<device>/`: each job's upload, preprocessed experiments,
results (as HDF5) and experiment folder in the executor's data, kept until the job is deleted
or expires; the rest of the executor's data and its lock, the workers' wake-up port files and
the job supervisor log, rotated as `BCC_JOB_SUPERVISOR_LOG_MAX_BYTES` and
`BCC_JOB_SUPERVISOR_LOG_BACKUP_COUNT` say.

**Configuration**: each device's env file and the files it names. See
[docs/configuration.md](docs/configuration.md).

## Known rough edges

- **MSS learns late what happened while it was unreachable.** Kept events reach it once it is
  back. A switch made in the meantime reaches it only when switched again.
- **A worker run alone is watched only by systemd.** Outside a unit with `WatchdogSec`,
  nothing restarts a stuck `bcc worker` or `bcc serve`.
- **Nothing ages a waiting job.** Outside bookings, a long job waits while shorter ones
  overtake it, until `BCC_MAX_EXECUTION_QUEUE_TIME` (a day) fails it.

## What is planned

The executor and its calibrator are the only parts that drive the control stack, so they are
the only parts that change to run a device on another, behind the `Executor` trait.
[ROADMAP.md](ROADMAP.md) plans what is left.

## Further reading

| Page | For |
| --- | --- |
| [docs/dispatcher.md](docs/dispatcher.md) | how jobs move through the workers: stages, booking rules, wake-ups, timeouts, recalibration |
| [docs/mss_events.md](docs/mss_events.md) | the websocket events to MSS, retries, outages, changing their schema |
| [docs/auth.md](docs/auth.md) | signatures, job tokens, and who may call which endpoint |
| [docs/executors.md](docs/executors.md) | compiling and running circuits, pulse-level jobs, the simulated chip, adding an executor |
| [docs/how_circuits_run.md](docs/how_circuits_run.md) | what the backend does to a circuit that can change its results |
| [docs/booking_and_queuing.md](docs/booking_and_queuing.md) | bookings and queueing as users see them |
| [docs/configuration.md](docs/configuration.md) | the config files, simulated devices |
| [docs/deployment.md](docs/deployment.md) | installing and running as a service |
| [ROADMAP.md](ROADMAP.md) | what is planned |
