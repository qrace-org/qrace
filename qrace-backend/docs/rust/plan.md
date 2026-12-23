# tergite-backend in Rust: plan

Branch `feature/rust`, from the v2027.01.0-rc.2 release. The Python backend of that release is the
reference: same outside behaviour, no slower. The spec is `inventory.md` beside this file.

## Decisions

- **Shape.** One Cargo workspace at the repo root, crates under `crates/`. One binary, `bcc`, with the
  same sub-commands and flags (`start`, `serve`, `worker --kind --device`, `--env-file`…), the same
  ready lines, systemd units and package names. Python stays in the tree until parity is shown, then
  is deleted in the last phase.
- **Crates.** `bcc-config` (settings, env layering and refusals, backend_config.toml, seed, instruments,
  hardware config), `bcc-db` (schema, migrations on `alembic_version`, stores), `bcc-device` (device
  parameters, calibration, frames, pulse limits, defcals, rfqontrol device configuration, circuit
  reading and refusal wording), `bcc-mss` (signing, tokens, nonces, websocket events), `bcc-results`
  (memory, discrimination, HDF5), `bcc-executor` (rfqontrol crates, twin, SPI rack), `bcc-calibrator`
  (rfqontrol-tuner crate), `bcc-scheduler` (dispatcher, stages, wake-ups, deadlines, supervisor),
  `bcc-api` (axum), `bcc` (CLI).
- **Libraries.** tokio, axum, tower-http; serde/serde_json; sqlx (SQLite and PostgreSQL); jsonwebtoken;
  `rsa` (PSS with the maximum salt, OAEP) and pkcs8/aes for encrypted PEM; tokio-tungstenite; toml;
  serde_yaml-compatible YAML; hdf5-metno with its bundled source (no system libhdf5); fs4 for flock.
  rfqontrol and rfqontrol-tuner as git crates at the commits the Python backend pins.
- **Contract.** Status codes, JSON field names and order, headers and every message text the Python
  backend writes are kept. FastAPI's 422 body keeps `type`, `loc`, `msg`, `input` (and `ctx` where
  pydantic gives one); `Invalid file: …` keeps its first line. The committed openapi.json is served.
  Accidental behaviours (logfile 403 for a non-UUID, upload without a file, …) are kept unless the
  CHANGELOG says otherwise.
- **State.** Same schema and formats; new migrations only after parity. Rollback to the Python backend
  must work on the same database. Jobs held as pickles are re-preprocessed from `job_upload_pool` at
  start. HDF5 files stay h5py-readable, attribute for attribute.
- **Processes.** Keep the supervisor and one process per worker, so a stuck stage is killed, not
  interrupted. Circuit work runs on threads with explicit large stacks, bounded in number, off the
  async runtime.
- **Behaviour may improve** where it is a fix (a 500, a crash, a race) or where the Python library
  forced a limit; each such change is listed in CHANGELOG.

## Parity and performance

- Every Python test is ported to Rust, test for test, with the same fixtures (`tests/fixtures`).
- A differential harness (`tests/parity/`) runs the Python and Rust servers side by side on the same
  env files with a mock MSS websocket server, replays a corpus of requests (every endpoint, every
  refusal in the Python tests, the 635-circuit rfqontrol corpus) and compares status, headers, bodies,
  MSS events, stored rows and result files.
- Performance: upload check, preprocessing, execution of the twin circuits, API start, RSS and request
  latency, measured against the Python baseline with `dev/perf`; no regression.

## Phases

1. **Foundation.** Workspace, CI (fmt, clippy, test), `bcc-config` and `bcc-db` with their tests
   (settings, device_parameters, example_configs, migrations, sql_db), the CLI skeleton.
2. **Device and circuits** (`bcc-device`), differential against Python: reading_circuits,
   rfqontrol_circuits, pulse_limits, schedule_snapshots, device_parameters, check_gate_level.
3. **MSS and API** (`bcc-mss`, `bcc-api`): auth, nonces, all 26 operations under `/` and `/{device}/`,
   error bodies, bookings, users, switch, logfiles, openapi; mock MSS server.
4. **Workers** (`bcc-results`, `bcc-executor`, `bcc-calibrator`, `bcc-scheduler`): dispatcher, stages,
   wake-ups, deadlines, supervisor, sd_notify, MSS events, execution, results, recalibration.
5. **Parity, performance, packaging.** The differential harness green, perf table, nfpm/macOS packages,
   provision, CI, docs; then the Python tree, pyproject and uv.lock removed.
