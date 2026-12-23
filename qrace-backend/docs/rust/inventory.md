# tergite-backend (BCC): external contract and internals, as the spec for a Rust rewrite

Source: branch `feature/rfqontrol-only` at `1baeb24`,
version `v2027.01.0-rc.1`. Paths below are relative to that repo. `file:line` points at the definition.

Evidence: **[probed]** = observed by running the Python app in-process on the test fixtures (FastAPI 0.168.1,
Starlette 1.10.0, pydantic 2.14.4); everything else is read from source. Nothing in the repo was changed.

Contents: 0 overview · 1 HTTP · 2 processes · 3 configuration · 4 state and external services · 5 job lifecycle and
execution · 6 dependencies · 7 tests · 8 packaging · 9 performance and limits · 10 risks and open questions

---

## 0. Overview

A "BCC" serves one or more quantum devices. There is **no Redis and no RQ**: jobs are rows of a SQL table, workers
claim them, and a UDP datagram wakes a worker. Outbound events to MSS go over a websocket. Circuits are executed only
through `rfqontrol` (Rust, used through Python bindings) and recalibrated through `rfqontrol-tuner` (Rust, ditto).

```
MSS/SDK --HTTP--> API process --SQL--> [job table] <--claim-- heavy worker (1 per device): preprocess, execute, recalibrate
                                                   <--claim-- light worker(s): postprocess (discriminate, publish)
BCC --websocket (RSA-PSS signed)--> MSS            UDP 127.0.0.1 wake-ups between them
```

Approximate size: 12.7k lines of Python outside tests.

---

## 1. HTTP API

### 1.1 Application-wide behaviour (`api/__init__.py`, `api/middleware.py:21`, `api/device_routing.py:19`)

- Title `Backend Control Computer`, description `Interfaces Quantum processor via REST API`, version `v2027.01.0-rc.1`.
- **Device routing** (ASGI middleware, outermost; http and websocket). If the first path segment equals a configured
  device's `default_prefix`, `root_path` becomes `…/{device}` and that device serves the request; otherwise the default
  (first configured) device does. So every route exists as `/x` and `/{device}/x`. `/zzz/health` → 404 [probed].
- **X-Request-ID**: every response carries `x-request-id` = request's `x-mss-request-id`, else a fresh uuid4.
- **CORS**: only if the union of all devices' `cors_origins` is non-empty. Starlette `CORSMiddleware` with sorted
  origins, `allow_credentials=True`, methods `*`, headers `*`. [probed]: every response gets `vary: Origin`; allowed
  origin → `access-control-allow-origin: <origin>`, `access-control-allow-credentials: true`; disallowed preflight →
  400 `text/plain` body `Disallowed CORS origin`; preflight advertises `DELETE, GET, HEAD, OPTIONS, PATCH, POST, PUT, QUERY`,
  `access-control-max-age: 600`. Origins are compared as exact strings (`localhost` does not match `http://localhost`).
- **Unknown path** → 404 `{"detail":"Not Found"}`. **Wrong method** → 405 `{"detail":"Method Not Allowed"}` with
  `allow:` listing one route's methods (`/jobs` PUT → `allow: POST`). `HEAD` is not implicit (405). [probed]
- **Trailing slash**: Starlette `redirect_slashes`: `/health/` → 307, `location: http://<host>/health`, empty body;
  `/{device}/health/` → 307 keeps the prefix; `/{device}` → 307 to `/{device}/`. [probed]
- **FastAPI extras**: `GET /docs` (Swagger UI from jsdelivr, `url: '/openapi.json'`), `GET /docs/oauth2-redirect`,
  `GET /redoc`, `GET /openapi.json` (OpenAPI 3.1.0). All unauthenticated. `dev/perf/record.sh` uses `/docs` as the
  readiness probe. The committed contract is `dev/openapi/openapi.json` (sorted keys, indent 2, trailing newline;
  `dev/openapi/export.py`), checked by `tests/test_openapi.py`; MSS generates models from it. `get_openapi`
  (`api/__init__.py:101`) adds components `JobFile`, `DeviceEvent` (serialisation mode), `EventResponse`.
- No compression, no rate limiting, no body-size limit. uvicorn with `proxy_headers=True`, `--forwarded-allow-ips`.

### 1.2 Request parsing behaviour clients can observe (FastAPI/pydantic v2)

- Validation error: **422** `{"detail":[{"type","loc":[...],"msg","input",("ctx")}]}` (no `url`). Examples [probed]:
  - empty body: `[{"type":"missing","loc":["body"],"msg":"Field required","input":null}]`
  - bad JSON: `[{"type":"json_invalid","loc":["body",1],"msg":"JSON decode error","input":{},"ctx":{"error":"Expecting property name enclosed in double quotes"}}]`
    (position and message are CPython `json`'s)
  - **body without `content-type: application/json`** (none or text/plain) is *not* parsed: `type:"model_attributes_type"`,
    `msg:"Input should be a valid dictionary or object to extract fields from"`, `input` = the raw string.
  - `missing`, `string_type`, `int_parsing` ("Input should be a valid integer, unable to parse string as an integer"),
    `float_parsing`, `datetime_from_date_parsing` ("Input should be a valid datetime or date, input is too short",
    `ctx.error`), `enum` (`ctx.expected`), `greater_than_equal` (`ctx.ge`), `value_error`
    (`msg:"Value error, …"`, `ctx:{"error":{}}`). All errors are reported at once, but a failing field validator
    reports only its own.
- Lax coercions accepted: `is_admin: "yes"` → true; datetimes accept ISO strings (with `Z`/offset), unix numbers,
  and >6 fraction digits (truncated to µs); naive datetimes are taken as UTC [probed]. Extra fields are ignored unless
  stated (`JobFile`, `CircuitJobParams`, `QasmCircuit` forbid them).
- **Ordering**: an undecodable JSON body → 422 *before* auth; otherwise router-level dependencies run in declared order
  (online check → auth) and raise before body/query errors are reported (no auth + missing fields → 401) [probed].
  The online check comes before auth, so an offline device answers 503 to unauthenticated callers.

### 1.3 Error bodies (`api/errors.py:68`, `utils/exc.py`)

Body `{"detail": str(exception)}`; a custom exception with no message yields its class name. Every status 500 is
`{"detail":"Unexpected server error"}`.

| Exception | Status |
|---|---|
| NotAuthenticatedError | 401 |
| UnauthorizedError | 403 |
| ItemNotFoundError | 404 |
| JobAlreadyCompleteError, JobAlreadyCancelled | 406 |
| ConflictError | 409 |
| MaxBookingsError, InvalidRequestError, BookingAlreadyCompleteError, BookingAlreadyActiveError, InvalidJobIdInUploadedFileError | 400 |
| pydantic ValidationError, InvalidBookingError, InvalidCircuitError | 422 |
| ValueError, IndexError, TypeError, RuntimeError, TimeoutError | 500 |
| IsOfflineError | 503 |
| MssRejectedError | 502 |
| MssTimeoutError | 504 |

`InvalidCircuitError` detail is an object: `{"message": str, "circuit_index": int, "line": int|null, "column": int|null}`
(line 1-based, column 0-based).

### 1.4 Authentication (`api/dependencies.py`)

**(A) MSS signature** (`get_verified_mss_user_id:233`). Headers `x-mss-user-id` (may be empty), `x-mss-request-id`
(nonce), `x-mss-timestamp` (float seconds, as string), `x-mss-signature` (base64); optional `x-mss-is-admin`.
Signed message, exactly:

```
{user_id}|{request_id}|{timestamp}|{is_admin header verbatim, "" if absent}|{METHOD}|{request.url.path}
```
`url.path` is the decoded full path **including** any `/{device}` prefix, without query string (the query and body are
not signed). RSA-PSS, SHA-256, MGF1-SHA-256, **maximum salt length**, MSS public key (`mss_public_key_path`).
Then: age `now - timestamp` > `mss_nonce_ttl` or < 0 → reject; then the nonce is claimed in table `mss_nonce`
`(device_name, nonce)` — duplicate → reject. The nonce is claimed before the route runs (consumed even if the request
then fails). Any missing header, bad signature/base64/float, or replay → **401 `user not authenticated`**.

**(A-admin)** (`:193`): as (A), plus `x-mss-is-admin.lower().strip()=="true"` else **403 `Forbidden`**.

**(B) Job token.** `Authorization: Bearer <jwt>` (`:391`: token = text after `"Bearer "`, stripped; else 401
`user not authenticated`). JWT HS256 with `jwt_secret`; claims `job` (str), `sub` (user id), `exp` (int), `pulse`
(bool; only literal `true` counts). Any decode failure (signature, expiry, missing `job`/`sub`) → **401
`not authenticated`** (`services/booking/service.py:421`). The claim `job` must equal the request's job id else **403
`unexpected job id {id}`**. Factory `get_mss_token_claims_dep(should_job_exist, job_id_field)` (`:298`):
- job id from the path parameter, or for upload from the multipart field `upload_file` parsed as JSON (`:162`): not a
  canonical UUID4 → 400 `The job does not have a valid UUID4 job_id` (also when the file field is absent [probed]).
- then the job is looked up (`services/scheduler/service.py:263`): user (`sub`) not in the user table → 401
  `job {job_id} does not exist for current user`; job exists but should not → 409 `job {job_id} already exists`;
  missing but should → 404 `job {job_id} does not exist`.

**(C) MSS or job token** (cancel only, `get_verified_mss_details:420`): MSS headers if present, else Bearer; a token
whose `job` differs from the path → 403 `forbidden` (lower case).

**Online check** (`:120`): device in table `switched_off_device` → 503 `{prefix} is offline`.

**Upload validation** (`validate_job_file:363`, runs before the token dependency for bad JSON): `JobFile` parse error →
400 `Invalid file: {pydantic's multi-line error text}`, e.g. [probed]:
```
Invalid file: 3 validation errors for JobFile
job_id
  Field required [type=missing, input_value={'params': {}}, input_type=dict]
    For further information visit https://errors.pydantic.dev/2.14/v/missing
params.circuits
  ...
```
Invalid JSON: `Invalid file: 1 validation error for JobFile\n  Invalid JSON: key must be a string at line 1 column 2 [type=json_invalid, input_value=b'{x', input_type=bytes]\n…`.

### 1.5 Routes (26 operations)

Legend: M = MSS signature, A = MSS admin, T = job token, O = requires device online. All success codes are 200.

| # | Method, path | Auth | Request | Response | Errors (beyond auth/422) | Code |
|---|---|---|---|---|---|---|
|1| GET `/` | M | – | `{"message":"Welcome to BCC machine"}` | | api/__init__.py:70 |
|2| GET `/health` | none | – | `{"status":"ok"}` | | api/__init__.py:80 |
|3| POST `/jobs` | O, T (job must not exist) | multipart `upload_file` (JobFile JSON); query `force_normal_queue` (bool, optional; job is booking-excluded) | `Job` (all fields, nulls included) | 400, 403, 404, 409, 422 circuit (§1.6) | routers/jobs.py:64 |
|4| GET `/jobs/{job_id}` | O, M | is_admin read from header (covered by signature) | `Job` | 401 `user not found` (unknown non-admin); 404 `'{id}' not found`; 404 `Job {id} not found` (not owner) | jobs.py:92 |
|5| POST `/jobs/{job_id}/cancel` | O, C | JSON `{"reason": str|null}`, **body required** (`{}` ok) | `{"status":"success","detail":"Job of id {id} cancelled"}` | 404 `'{id}' not found`; 406 `job {id} is already {status}` | jobs.py:117 |
|6| DELETE `/jobs/{job_id}` | O, M | – | `…"detail":"Job of id {id} deleted"` | 401/404 as #4 | jobs.py:149 |
|7| GET `/jobs` | O, M | `status` ∈ pending/executing/failed/successful/cancelled; `skip`≥0 (0); `limit` 1..1000 (100) | `{"skip","limit","data":[Job with nulls omitted]}`; only the caller's jobs unless admin; ordered by updated_at asc | | jobs.py:176 |
|8| GET `/static-properties` | M | – | `Device` | 404 `'{backend_name}' not found` until published | routers/devices.py:23 |
|9| GET `/dynamic-properties` | M | – | `DeviceCalibration` | same | devices.py:38 |
|10| GET `/logfiles/{logfile_id}` | T (`job` must equal the path string; no online check) | UUID path | file (see §1.7) | 403 for any other id incl. non-UUID [probed]; 404 `logfile {id} not found` | routers/logfiles.py:26 |
|11| POST `/bookings` | O, M | `{"start_utc": datetime, "end_utc": datetime}` | `Booking` | §1.8 | routers/bookings.py:35 |
|12| POST `/bookings/{booking_id}/cancel` | O, M | – | `…"detail":"Booking of id {id} cancelled"` | 404 `the user of id {u} was not found`; 404 `the booking of id {b} was not found`; 400 `the booking of id {b} is already active` / `… is already complete` | bookings.py:56 |
|13| GET `/bookings` | M | `skip` int (0, unbounded); `limit` int (null); `sort` repeated, `-` prefix = desc; `min_start_utc`, `max_start_utc`; `user_id` | `{"skip","limit","data":[Booking]}` | 400 `field {f} does not exist`; `sort=metadata` → 500 [probed] | bookings.py:83 |
|14| GET `/bookings/config` | M | – | `{"max_time_slot_length":float,"min_time_slot_length":float,"max_slots_per_day":int,"max_idle_time":int}` (floats print `21600.0`) | | bookings.py:127 |
|15| GET `/me` | M | – | `{"id","name","email","is_admin"}` | 404 `user not found` | routers/users.py:37 |
|16| DELETE `/me` | O, M | – | `…"detail":"Profile deleted"` | | users.py:57 |
|17| POST `/token` | M (no online check) | `{"job_id":str,"user_id":str,"is_pulse_allowed":bool=false}` (job_id not validated) | `{"access_token": b64, "token_type":"bearer"}` | 403 `Forbidden` if body user ≠ header user | users.py:75 |
|18| POST `/users` | A | `{"id":str,"name":str,"email":str,"is_admin":bool=false}` (no email validation; extras ignored) | UserProfile | 409 `a user with the id {id} or the email {email} already exists` | users.py:121 |
|19| DELETE `/users/{user_id}` | A (works offline; idempotent) | – | `…"detail":"User deleted"` | | users.py:140 |
|20| GET `/users` | A | `skip`, `limit` ints (unbounded) | paginated UserProfile | | users.py:166 |
|21| POST `/switch/off` | A, O | – | `{"status":"success"}` | 502/504 `error sending switch off data: {reason}` (device stays off) | routers/switch.py:30 |
|22| POST `/switch/on` | A | – | `{"status":"success"}` | 502/504 `error sending switch on data: …` | switch.py:54 |
|23| GET `/switch/status` | M | – | `{"status":"ON"|"OFF"}` | | switch.py:73 |
|24| POST `/recalibration/init` | A, O | query `start_timestamp` datetime (opt, default now), `interval` float (opt, default `default_recalibration_interval`) | `{"status":"success"}` | | routers/recalibration.py:32 |
|25| GET `/recalibration/info` | A | – | RecalibrationInfo, all keys incl. nulls | | recalibration.py:61 |
|26| POST `/recalibration/cancel` | A, O | – | `{"status":"success"}` | | recalibration.py:78 |

Notes: `GeneralMessage` responses omit null fields (`{"status":"success"}`; `utils/messages.py`; statuses
`success|error|cancelled|failed`). The token route and `POST /bookings` create the user on first sight with name
`User-{id}`, email `{id}@{10 random lower-case}.com`. `access_token` = base64(RSA-OAEP(SHA-256, MGF1-SHA-256) of the
JWT) under **MSS's public key** (`services/external/mss/auth.py:87`); MSS decrypts it and hands the JWT to the SDK.
The JWT must therefore fit one RSA block.

### 1.6 `POST /jobs` semantics (`services/scheduler/service.py:153`)

Order: online check → file JSON/schema (400) → token + UUID4 + job/user check → already stored → 409
`job_id {id} already exists` → read every circuit (`InvalidCircuitError`, 422) → pulse permission → pulse limits →
late refusal → save file → create job.
- Any circuit with pulse-level content and token `pulse` false → **403** `the job's project may not send pulse-level jobs`.
- Pulse-limit violation at upload → **400** with the message of §5.6 (from the worker it is a job failure instead).
- The raw upload is saved unchanged to `job_upload_pool/{job_id}` (no extension).
- New job: `device` = `general_config.name`; `calibration_date` = published calibration's `last_calibrated`
  (404 `'{name}' not found` if none published); `stage` 2; `status` pending; `user_id` from token.

JobFile (`services/scheduler/dtos.py:60`, `libs/quantum_executor/base/circuits.py:23,38`); all three forbid extras:
```json
{"job_id": "<str>",
 "params": {"circuits": [{"name": str, "qasm": str, "num_clbits": int>=0|null, "metadata": {}}],   // >=1
            "shots": int>0,
            "meas_level": 1|2,            // default 2
            "meas_return": "single"|"avg" // default "single"; only meaningful at level 1; level 2 forces single
 }}
```
`params.qobj` present → value error `the backend takes OpenQASM 3 circuits only, not a qobj; upgrade the tergite SDK to send them`.

### 1.7 File response (`/logfiles`)

Starlette `FileResponse`: `content-type: application/octet-stream`, `content-length`, `accept-ranges: bytes`,
`last-modified`, `etag` (quoted md5 of `"{mtime}-{size}"`), supports `Range` (206 with `content-range`), no
`content-disposition` [probed]. File: `log_file_pool/{job_id}.hdf5`.

### 1.8 Bookings (`services/booking/dtos.py:81`, `services/booking/service.py:53,553`)

Checks, in order, with messages (datetimes render as Python `str(datetime)`):
1. body validator: `end_utc < start_utc` → 422 *array* form: `Value error, end_utc (2030-01-01 00:00:00+00:00) comes earlier than start_utc (…)`.
2. `start_utc < now - 1 s` → 422 `start_utc ({start}) is in the past`.
3. duration > max → 422 `duration is beyond the limit of {max_time_slot_length} seconds` (float, e.g. `3600.0`);
   < min → 422 `duration is too short compared to the minimum of {min} seconds`.
4. overlap (`start < other.end and end > other.start`, per device) → 409
   `booking conflicts with another booking at {start} to {end}` (values read from DB are naive: `2030-01-02 00:00:00.123000`).
5. ≥ `max_slots_per_day` bookings of this user overlapping the UTC day → 400
   `you have exceeded the maximum {n} bookings per day for {day_start}-{day_end}` (`2030-01-02 00:00:00+00:00-2030-01-03 00:00:00+00:00`).

`Booking` JSON: `{"id","device_name","user_id"|null,"start_utc":"2030-01-02T00:00:00.123000Z","end_utc","total_duration":600.000456}`.
Time formatting by pydantic: `Z` suffix, 6 fraction digits or none when zero. `BCC_CURRENT_DATE` (non-production) fakes
"now" for bookings only, not for JWT expiry or nonce age.

### 1.9 Response models (field order is emission order)

**Job** (`libs/queues/dtos.py:152`): `job_id, device, calibration_date, user_id, estimated_duration, timestamps, stage
(int), status, failure_reason, cancellation_reason, download_url, result, created_at, updated_at, actual_duration`
(computed: execution finished − started, seconds). Times are strings `YYYY-MM-DDTHH:MM:SS.ffffffZ`.
`timestamps` = `{registration, pre_processing, execution, post_processing, final}`, each null or
`{started, finished, start_timestamp, finish_timestamp}` (last two = the parsed datetimes, serialised the same way).
`result` = `{memory, shots, meas_level, meas_return: "avg"|"single", circuits:[{name, num_clbits}]}`.
`download_url` = `{machine_root_url}/logfiles/{job_id}`.
Stages: 0 REG_Q "registration queue", 1 REG_W, 2 PRE_PROC_Q, 3 PRE_PROC_W, 4 EXEC_Q, 5 EXEC_W, 6 PST_PROC_Q,
7 PST_PROC_W, 8 FINAL_Q, 9 FINAL_W "finalization worker" (verbose names are used in the supervisor log).

**RecalibrationInfo** (`services/scheduler/dtos.py:40`): `current_job_id, current_job_status, current_job_started_at,
previous_job_id, previous_job_status, previous_job_started_at, previous_job_ended_at, previous_job_error,
next_job_id, next_job_status, next_job_enqueued_at (= due time), interval`; statuses `scheduled|started|finished|failed`.
`interval` precedence: next > current > previous.

**Device** (`libs/device_parameters/dtos.py:63`; MSS keeps only declared fields): `name, version, number_of_qubits,
last_online (=online_date str), is_online (=is_active), basis_gates (["rz","sx","x","rx","measure","reset","delay"] + "cz"
if coupling_dict), coupling_map, coordinates, is_simulator, coupling_dict, characterized, open_pulse, meas_map,
description, number_of_couplers, number_of_resonators, dt, dtm, qubit_ids, meas_lo_freq (null), qubit_lo_freq (null),
gates (verbatim TOML [gates]), is_active, qubit_ids_coupler_map, pulse_limits (null or object)`.
`coupling_map`: indices into `qubit_ids`, all pairs then all reversed; with no couplers `[[i,i]…]`.
`qubit_ids_coupler_map`: `[[[q1,q2],c],…]` by numbers in ids, then reversed.

**DeviceCalibration** (`:419`): `name, version, qubits[], resonators[], couplers[], discriminators, frames, defcals,
last_calibrated (= time the object was built)`. Every calibrated value is `{"value":x,"unit":str,"date":null}` or null.
- qubit (`:162`): `t1_decoherence, t2_decoherence, frequency, anharmonicity, readout_assignment_error,
  pi_pulse_amplitude, pi_pulse_duration, pi_pulse_motzoi, pulse_type, pulse_sigma (default {value:0}), id (int from
  "q12"), index, x_position, y_position, xy_drive_line, z_drive_line, name ("q{id}", **unpadded**)`.
- resonator (`:229`): `acq_delay, acq_integration_time, frequency, pulse_amplitude, pulse_delay, pulse_duration,
  pulse_type, id, index, x_position, y_position, readout_line, name`.
- coupler (`:291`): `frequency, frequency_detuning, anharmonicity, coupling_strength_02, coupling_strength_12,
  cz_pulse_amplitude, cz_pulse_dc_bias, cz_pulse_phase_offset, cz_pulse_duration_before, cz_pulse_duration_rise,
  cz_pulse_duration_constant, control_rz_lambda, target_rz_lambda, pulse_type, id (int from "u0"), full_name
  ("q12_q13"), control_qubit, target_qubit (default: full_name split), short_name ("u{id}")`.
- `frames`: `{name, kind: drive|readout|coupler, qubits:[index in qubit_numbers], frequency}` sorted by name;
  `defcals`: `{gate, qubits:[int], program}`. Both null unless `[pulse_limits]` is configured.

---

## 2. Processes (`main.py`)

Command `bcc` (= `python -I -m main` in packages). Sub-commands, `start` is the default (`:388`):

| Command | Does | Options |
|---|---|---|
| `bcc start` (`:53`) | supervisor: one **heavy worker per device**, `--light-workers` N (default 1, ≥1) light workers for all devices, one API process, as `multiprocessing` children | `--env-file` (repeatable, one per device), `--host` (0.0.0.0), `--port` (default first device's `port`), `--forwarded-allow-ips`, `--workers` (uvicorn; `$WEB_CONCURRENCY` or 1), `--light-workers` |
| `bcc serve` (`:282`) | `uvicorn "api:app"` only, `proxy_headers=True` | plus `--reload` |
| `bcc worker` (`:303`) | one worker | `--kind heavy|light` (required), `--device` |

Only listeners: the API's TCP port, and per worker a UDP socket on 127.0.0.1 (ephemeral). Outbound: MSS websocket,
instrument TCP (SCPI 5025), SPI-rack serial.

Supervision (`main.py:133,425,507`): dead worker restarted with back-off 10 s doubling to 300 s; each worker reports a
deadline through shared memory (monotonic double, `services/scheduler/deadlines.py`), checked every 5 s; past it the
worker is killed and restarted; API health probed (`GET /health` on loopback, timeout 5 s, 3 misses after first success
→ the supervisor gives up). A process exiting ends with `bcc: the {name} process stopped with exit code {code}`. Workers
print `bcc: the {kind} worker is ready` (scripts grep it). SIGTERM: workers finish their current stage, then exit.
systemd: `WATCHDOG=1` over `$NOTIFY_SOCKET` when `WATCHDOG_USEC` set (`utils/systemd.py:22,62`; a lone `bcc worker`
starts its own watchdog thread, `main.py:350`).

Start-up (`api/dependencies.py:62` lifespan in the API; `api/worker.py:31` in workers): create device folders; under
file lock `{storage_root}/.start-up.lock` run SQL migrations; open resources. The API also initialises recalibration
(`:447`): first due = now if `should_recalibrate_at_start` else now + `default_recalibration_interval`, but no later
than an already scheduled one. The heavy worker additionally: marks `started` recalibrations as failed if the executor
lock is free, builds the executor (loads instruments/hardware configs, starts the twin), and **publishes device
parameters** (events `initialized` then `recalibrated`) which is when `/static-properties` starts to work. The API
never loads rfqontrol's executor.

Dev entry points: `dev/start_bcc.sh`, `python -m dev.check_gate_level <env>…` (offline config check, exit 1 on errors),
`dev/openapi/export.py`, `dev/perf/record.sh`.

**Dispatcher loop** (`services/scheduler/dispatcher.py:69`): round-robin over devices, one unit of work per pass,
starting after the device that last ran. Each pass per device: (1) sync MSS — send kept events with 0 reconnections;
heavy also `ensure_connected`; after a failure skip for `mss_max_reconnection_delay`; (2) fail overdue jobs;
(3) fail jobs queued too long; (4) delete expired nonces, jobs, recalibrations; (5) light: next postprocessing;
(6) heavy (skipped while the device is switched off): execution, else preprocessing, else due recalibration.
Idle wait = min(`max_worker_wait_time`, seconds to next booking-related change) or until a wake-up datagram.
Kill deadline = stage limit + `mss_response_timeout` + 60 s.

**Wake-ups** (`services/scheduler/wakeups.py`): each waiting worker binds UDP 127.0.0.1:0 and writes the port into
`{storage_root}/{prefix}/wakeups/{heavy|light}-{pid}.port`; a sender sends an empty datagram to each, deleting files of
dead pids. Upload wakes heavy, execution end wakes light, recalibration scheduling and switch on wake heavy.

---

## 3. Configuration

### 3.1 Sources and precedence (`settings.py`, `utils/config.py`)

- `BCC_ENV_FILE`: `os.pathsep`-separated env files (default `.env`), one per device, read at import; dotenv syntax.
  Devices are keyed by `default_prefix`; the first is the default.
- Precedence: env `BCC_<PREFIX>_<NAME>` > env `BCC_<NAME>` > env file `BCC_<NAME>`. `<PREFIX>` = default_prefix upper
  case with non-`[A-Z0-9]` → `_`. Names are case-insensitive; empty values count as unset. Unknown `BCC_*` keys ignored.
- Refusals: unprefixed key in an env file → `{env_file}: {keys} must be written BCC_<NAME>, as only BCC_ prefixed keys
  are read`; `BCC_QUANTIFY_CONFIG_FILE` → renamed `BCC_HARDWARE_CONFIG_FILE`; `BCC_QUANTIFY_METADATA_FILE` →
  `BCC_INSTRUMENTS_FILE` (`{key} is now {replacement}`); `BCC_EXECUTOR_TYPE` other than `rfqontrol` →
  `BCC_EXECUTOR_TYPE={t} is gone: rfqontrol is the one executor` (`utils/config.py:370,381`; prefixed with
  `{env_file} or the environment: `).
- Relative paths are made absolute at load (also the path of a `sqlite:///` URL).

### 3.2 Every setting (`utils/config.py:44`; variable = `BCC_` + upper-case name)

| name | default | notes |
|---|---|---|
| default_prefix | **required** | device key and URL prefix |
| app_settings | `production` | `test` etc. allows `current_date` |
| storage_root | `/tmp` | |
| storage_prefix_dirname | = default_prefix | |
| logfile_download_pool_dirname | `logfile_download_pool` | |
| job_upload_pool_dirname | `job_upload_pool` | |
| job_pre_proc_pool_dirname | `job_preproc_pool` | |
| job_supervisor_log_name | `job_supervisor.log` | variable is **`BCC_JOB_SUPERVISOR_LOG`** |
| job_supervisor_log_max_bytes / backup_count | 10485760 / 5 | ≥0; 0 = no rotation |
| executor_data_dirname | `executor_data` | |
| backend_settings | `<app root>/backend_config.toml` | |
| calibration_seed | `<root>/calibration.seed.toml` | rewritten by recalibration |
| calibrator | **`rfqontrol-tuner`** (`.env.example` says `none`) | `rfqontrol-tuner|none` |
| calibration_node_config_file / device_config_file / spi_config_file | `<root>/node_config.calib.toml`, `device_config.calib.toml`, `spi_config.calib.toml` | |
| mss_machine_root_url | `http://localhost:8002` | |
| mss_device_events_endpoint | `ws(s)://{host[:port]}/devices/ws/{prefix}` | any path of the MSS URL is dropped (`:447`) |
| mss_connection_timeout / max_attempts | 5 s / 5 | |
| mss_response_timeout | 120 | |
| mss_max_reconnection_delay | 60 | |
| machine_root_url | `http://localhost:8000` | used in download_url |
| port | 8000 | |
| mss_public_key_path | `<root>/public-mss-key.pem` | must exist: `{path} does not exist` |
| mss_nonce_ttl | 300 | |
| jobs_store_ttl | 1209600 | ended jobs deleted after |
| private_key_file | `<root>/private-bcc-key.pem` | must exist: `private key file '{path}' does not exist` |
| private_key_password | none | |
| hardware_config_file | `<root>/hardware-config.json` | |
| instruments_file | `<root>/instruments.yml` | |
| max_time_slot_length / min_time_slot_length | 21600 / 120 (float) | negative → 0 |
| max_slots_per_day | 1 | negative → 0 |
| max_idle_time | 900 (int) | negative → 0 |
| max_execution_time / preprocessing / postprocessing | 600 / 300 / 180 (int) | 0 = no limit |
| max_recalibration_queue_time | 5400 | limit on a recalibration run |
| max_execution_queue_time | 86400 | 0 = none |
| max_worker_start_time | 600 | |
| max_worker_wait_time | 5 | > 0 |
| default_recalibration_interval | 86400 (float) | |
| recalibrations_ttl | 1209600 | |
| should_recalibrate_at_start | false | |
| booking_db_url | `sqlite:///booking_db.db` | or PostgreSQL URL |
| jwt_secret | **required** | |
| jwt_ttl | 900 | negative → 0 |
| cors_origins | empty | comma-separated |
| log_level | `ERROR` | upper-cased |
| current_date | none | forced none when app_settings = production |

(Negative → 0 also for max_recalibration/execution_queue_time and max_worker_start_time, `:190`.)
Also read from the environment: `WEB_CONCURRENCY`, `NOTIFY_SOCKET`, `WATCHDOG_USEC`.

### 3.3 backend_config.toml (`libs/device_parameters/dtos.py:501-952`)

- `[general_config]`: `name, num_qubits, num_couplers, num_resonators, dt, dtm` required; `max_clbits` (1024, ≥1),
  `description` "", `is_active` true, `characterized` true, `open_pulse` true, `simulator` false, `version` "0.0.0",
  `online_date` now.
- `[device_config]`: `qubit_ids` (required, must be in numeric order: `qubit_ids {ids} are not in the order of their
  numbers`), `discriminators` (["lda","thresholded_acquisition"]), `coupling_dict` {u0=[q12,q13]}, `coordinates`,
  `meas_map`, `qubit_parameters`, `resonator_parameters`, `coupler_parameters`, `discriminator_parameters`,
  `fixed_duration_couplers`, `phase_directions` {q12="ahead"|"behind"} (unknown qubit → `phase_directions names qubits
  {…} the device lacks`), deprecated `reverse_phase_qubits` → "ahead" with a warning.
- `[gates.<name>]`: free tables, passed to `Device.gates`.
- `[pulse_limits]` (optional; extras forbidden; all required): `max_amplitude`, `max_energy_per_shot`,
  `max_energy_per_job` (tables by `drive|readout|coupler`, ≥0; a missing kind may not be played),
  `max_frequency_offset`, `max_pulse_duration`, `max_capture_duration` (≥0 s/Hz), `max_samples_per_waveform` (int ≥0).
- `[simulator.chip]` (simulated devices; extras forbidden): `readout_noise` (≥0, required),
  `should_simulate_static_zz` (true), `noise_seed` (opt), `flux_phase_bins` (64; 0 or ≥4, ≤2^20);
  `qubits.<id>`: `frequency>0, anharmonicity, rabi_frequency>0, t1>0, t2>0 (≤2·t1), phase_direction?`;
  `resonators.<id>`: `frequency, dispersive_shift, bare_frequency, critical_amplitude, internal_quality,
  coupling_quality` (`amplitude`/`phase` refused); `couplers.<q_q>`: `max_frequency, anharmonicity, asymmetry (0..1),
  t1?, t2?, couplings{2 qubits: Hz>0}, flux_offset, flux_per_current, flux_per_amplitude`. Cross-checks: every qubit has
  a resonator; a coupler is named after its two qubits, which exist. Retired keys refused: `simulator.readout_iq/readout_noise`,
  `simulator.seed` (messages at `:848-887`).
- `general_config.simulator=true` requires a calibration (`Calibration config is required for simulators.`).

### 3.4 Calibration seed (TOML; path `calibration_seed`)

`[calibration_config]` with arrays `qubit`, `readout_resonator`, `coupler` (flat scalar fields named as §1.9, `id` may
be a float such as `12.0`, extra `name`/`short_name` keys), `discriminators.lda.q12 = {coef_0, coef_1, intercept}`, and
`units.{qubit,readout_resonator,coupler,discriminators}` (field → unit). Missing file or section = uncalibrated device.
A coupler without `full_name` takes it from `coupling_dict` (`coupler {u} is in neither the seed's names nor the device
config's coupling_dict`). Recalibration rewrites the whole file (`base/calibrator.py:114`, `dtos.py:433`), and keeps the
tuner's device state beside it in `<seed stem>.rfqontrol-tuner.json`.

### 3.5 hardware-config.json

Qblox hardware compilation config, read by `rfqontrol.qblox.HardwareConfig`. Before that the backend converts a
networkx node-link `connectivity.graph` (`{"links":[{source,target}]}`) into a list of pairs
(`rfqontrol/executor.py:489`). It also reads `hardware_options.modulation_frequencies["{q}:mw-{q}.01"]`
(`lo_freq` / `interm_freq`) for phase direction (`device.py:204`), and ports `"{cluster}.module{slot}.complex_output_{n}"`
↔ `"{element}:{mw|fl|res}"` for the twin's wiring.

### 3.6 instruments.yml (`libs/quantum_executor/utils/instruments.py`)

Map name → `{instrument_type: Cluster|LocalOscillator|IQMixer|OpticalModulator|SPI-Rack, ref, modules: {slot:
{instrument_type: QCM|QRM|QCM_RF|QRM_RF|QTM}}, ip_address, is_dummy, port, experiment_delay (0)}`; extras allowed.
Cluster names match `^cluster[A-Za-z0-9]+$` (case-insensitive) and need `ip_address` (`:5025` appended if no port);
SPI-Rack needs `port`. `experiment_delay` (first cluster's) is slept before every circuit.

### 3.7 Calibration configs (tergite-tuner formats, parsed by rfqontrol-tuner)

`node_config.calib.toml` (`[node]` tables), `device_config.calib.toml` (`[device.qubit.*]`, `[device.resonator.*]`,
`[device.coupler.<q_q>]` with `control_qubit`,`target_qubit`), `spi_config.calib.toml`
(`[q12_q13] spi_module_number, dac_name = dac0..dac3, edge_group`; else `{coupler}'s dac_name {n} is not dac0 to dac3`).

---

## 4. Persistent state and external services

### 4.1 SQL (`booking_db_url`; SQLite or PostgreSQL; `utils/sql_db.py`)

SQLite: `journal_mode=WAL`, `synchronous=NORMAL`; claims use `BEGIN IMMEDIATE` (PostgreSQL:
`pg_advisory_xact_lock(0x6263635F696D6D65)` plus `FOR UPDATE SKIP LOCKED`). One database may hold several devices
(`device_name` columns). Migrations (Alembic, `migrations/versions`) run in-process at start; `alembic_version` = `0011`.

History: 0001 user(+password), booking(+RQ event ids), skipped if `user` exists; 0002 drop password; 0003 job; 0004
recalibration + job columns; 0005 drop RQ ids; 0006 device_parameters; 0007 switched_off_device; 0008 mss_nonce;
0009 mss_event; 0010 booking.device_name (backfilled with the migrating device); 0011 job.experiment_folder.

Head schema (SQLite DDL as observed):
```
alembic_version(version_num VARCHAR(32) PK)
"user"(id VARCHAR PK, name VARCHAR NN, email VARCHAR NN UNIQUE, is_admin BOOLEAN NN)
booking(id VARCHAR PK, user_id VARCHAR FK user ON DELETE SET NULL, start_utc DATETIME, end_utc DATETIME,
        total_duration FLOAT, device_name VARCHAR NN)
job(device_name, job_id PK(both), user_id, status NN, updated_at NN, data VARCHAR NN, stage VARCHAR NN DEFAULT '',
    estimated_duration FLOAT, created_at DATETIME, claimed_at DATETIME, executed_at DATETIME,
    is_booking_excluded BOOLEAN NN DEFAULT 0, results_file VARCHAR, experiment_folder VARCHAR)
recalibration(id PK, device_name, status, due_at DATETIME, interval FLOAT, started_at, ended_at, error)
device_parameters(backend_name PK, device_info VARCHAR(JSON Device), calibration_info VARCHAR(JSON DeviceCalibration))
switched_off_device(device_name PK)
mss_nonce(device_name, nonce PK(both), expires_at DATETIME)
mss_event(sequence INTEGER PK autoincrement, id VARCHAR UNIQUE, device_name, name, data VARCHAR, claimed_at)
```
Formats: DATETIME = **naive UTC** text `YYYY-MM-DD HH:MM:SS.ffffff`; `job.stage` = stage **name** (`EXEC_Q`),
`job.data` = the Job's JSON (stage as int, as §1.9, compact); `status`/recalibration status lower-case strings; ids =
36-char uuid strings. `data` is the source of truth for API output; columns are indexes.

Store semantics (`services/scheduler/store.py:74-330`): updates never change a terminal status; `mark_ended` → 406 if
terminal; expiry = terminal and `updated_at < now − jobs_store_ttl` (also removes files); `clear_user` nulls user_id in
column and JSON; lists ordered by `updated_at` ascending; claims ordered by `created_at`.

### 4.2 Files under `storage_root`

```
.start-up.lock
{prefix}/wakeups/{heavy|light}-{pid}.port
{prefix}/executor_data/.quantum-executor.lock                 (flock; serialises preprocess/execute/recalibrate)
{prefix}/executor_data/{YYYYMMDD}/{tuid}/log.txt, {job_id}.hdf5 (until postprocessing moves it)
{prefix}/executor_data/rfqontrol-tuner/{utc_now_str}/…        (tuner output)
{prefix}/job_preproc_pool/{job_id}-expt-metadata.pickle
{storage_root}/{storage_prefix_dirname}/job_upload_pool/{job_id}
{storage_root}/{storage_prefix_dirname}/logfile_download_pool/{job_id}.hdf5
{storage_root}/{storage_prefix_dirname}/job_supervisor.log[.1..5] (+ .lock)
```
(`utils/config.py:293-330`: executor_data and preproc pool are under `default_prefix`; the others under
`storage_prefix_dirname or default_prefix`.) tuid = `YYYYmmDD-HHMMSS-fff-xxxxxx` (local time, 6 hex)
(`utils/folders.py:21`).

- **Pickle** (`base/executor.py:179-253,300-372`): protocol-default pickle of
  `{"tuid", "params": CircuitJobParams dump, "native_config": {acq_return_type, protocol, bin_mode, meas_level,
  meas_return, meas_return_cols, n_qubits, shots}}` (contains Python enum objects). Internal, written at preprocess,
  read and deleted at execute.
- **Experiment log** lines: `%(asctime)s ▪ %(levelname)s ▪ %(message)s`; records preprocessing, each circuit's program,
  the results path, tracebacks.
- **Job supervisor log** (`services/scheduler/utils.py:53,123,207`):
  `[YYYY-MM-DDTHH:MM:SS.sssZ] ERROR: Job {id} failed at {stage verbose name} due to {reason}`.
- **Process log** (`utils/logging.py`): stdout, `%(asctime)s [%(levelname)-8s] %(name)s: %(message)s`.
- Deletion of a job removes upload, pickle, HDF5 in the pool, and its experiment folder only if inside
  `executor_data_dir` (`utils.py:150`).

### 4.3 HDF5 result file (the download; `libs/quantum_executor/base/quantum_job/__init__.py`)

Root attributes [probed]: `tuid` (vlen str), `job_id` (str), `meas_level` (int64 1|2), `meas_return` (int64: 0 appended/
single, 1 averaged), `meas_return_cols` (int64: level 1 avg → 1; otherwise = shots; 16384 for traces),
`n_qubits` (int64 = general_config.num_qubits), `memory_slot_size` (int64 100), `shots` (int64), `local` (h5py bool enum,
false).
Groups: `header/readouts` with string attribute `readouts` = JSON (Python `json.dumps`, `", "`/`": "` separators)
`[{"name": "...", "num_clbits": n, "measurements": [[qubit_id_number, clbit], …]}, …]` in circuit order;
`experiments` (created with track_order) / `{sanitised name}~{1-based index}` / `slot~{channel}` / dataset
`measurement`, complex128 (h5py compound `{r,i}` of float64), contiguous, unfiltered, shape `(shots,1)` or `(1,)` when
averaged. Sanitised name keeps alphanumerics and ` -_,.()` only (`my circ/#1` → `my circ1~1`). Readers must order
experiments by the numeric suffix. SDK users download and read this file.

### 4.4 MSS websocket (`services/external/mss/`, `docs/mss_events.md`)

- URL = `mss_device_events_endpoint`. Upgrade headers (`auth.py:29`): `x-request-id` (uuid4), `x-timestamp`
  (`time.time()` float string), `x-id` (device prefix), `x-signature` = base64 RSA-PSS-SHA256 (max salt) of
  `"{device}-{request_id}-{timestamp}"` with the BCC private key (PEM, usually AES-256-CBC encrypted).
- Text frame per event: `{"id": uuid, "name": "initialized"|"recalibrated"|"job_updated"|"switched_off"|"switched_on",
  "data": …}` where data is `Device` for initialized, `DeviceCalibration` for recalibrated, `Job` for job_updated,
  `{"date": datetime}` for switched_off/switched_on (`dtos.py:25-80`; `name` and the type of `data` must agree).
- Reply: `{"id": same, "status": "success"|"error"|…, "detail"?, "data"?}`; frames that are not JSON or carry another id
  are skipped. Non-success → `MssRejectedError("{error_prefix}{detail}")`.
- Retries (`service.py:35-275`): connect timeout `mss_connection_timeout`; reconnect delay 1 s doubling up to
  `mss_max_reconnection_delay`; attempts = reconnections + 1 (`mss_connection_max_attempts`); errors
  `response took longer than timeout {t}s`, `maximum connection attempts {n} exceeded`; websocket ping 20 s / timeout 20 s.
- Outbox (`events.py`): if an older event is kept, a new one is kept behind it (ordering); a timeout keeps the event in
  `mss_event`; a rejection logs and drops it; kept events are resent oldest first by workers, one claimant at a time
  (claim lapses after 2 × response_timeout). Switch on/off send directly and surface 502/504.
- Events sent: publish on heavy start (`initialized`, `recalibrated`); `job_updated` on cancel, failure, success
  (twice: at end of postprocessing and after marking final); `recalibrated` after recalibration; switch on/off.
  Contract rule: changes are additive only.
- There is **no MSS HTTP client**; BCC only dials the websocket. Inbound HTTP from MSS uses §1.4.

---

## 5. Job lifecycle and execution

### 5.1 Stages, statuses, timestamps (`services/scheduler/utils.py:55-80,176`)

| Enter stage | status | timestamp set |
|---|---|---|
| PRE_PROC_Q | pending | registration.finished |
| PRE_PROC_W | executing | pre_processing.started |
| EXEC_Q | pending | pre_processing.finished |
| EXEC_W | executing | execution.started |
| PST_PROC_Q | executing | execution.finished |
| PST_PROC_W | executing | post_processing.started |
| FINAL_Q | executing | post_processing.finished and final.started |
| FINAL_W | successful | final.finished |

Observed quirk: a claim moves only the `stage` column (and `claimed_at`) to `*_W`; the JSON stage/timestamps move when
the task calls `update_job_stage`. `registration` is null for new uploads [probed]. Failed/cancelled jobs keep the
stage they were at.

### 5.2 Steps

1. **Upload** (§1.6) → row at PRE_PROC_Q; wake heavy.
2. **Preprocess** (heavy; `tasks.py:69,206`; `base/executor.py:179`): read JobFile; executor lock; new tuid folder
   (recorded in the row first); re-check pulse limits; compile every circuit; refuse `circuits {a, b} measure no qubit`;
   `estimated_duration` = Σ round(shot_duration × shots, 12) s; write pickle. Then `mark_preprocessed`
   (`dispatcher.py:246`): if the active booking belongs to the job's user, the job is not booking-excluded, and duration
   > time left → fail `job too long for the time left in the booking`; else EXEC_Q.
3. **Execute** (heavy; `tasks.py:90`): lock; load pickle, **recompile**, run circuits sequentially, save
   `{experiment_folder}/{job_id}.hdf5`, delete pickle; if the job was cancelled meanwhile, discard. `mark_executed`
   sets `executed_at`, `results_file`, PST_PROC_Q; wake light. A running execution is not interrupted by cancel.
4. **Postprocess** (light; `tasks.py:119`): rename HDF5 into the download pool; read it; level 2 → discriminate with the
   **currently published** calibration; store `result`, `download_url`, status successful; send `job_updated`; then
   FINAL_Q → FINAL_W and send again. Any error → `error during post processing`.

Failure reasons: validation/unsupported-circuit → the message itself; other exception → `unexpected error during
execution`; time limit → `timed out`; EXEC_Q longer than `max_execution_queue_time` (by `updated_at`) →
`waited longer than {N} s to execute`; user cancel default reason `Cancelled by a user`; user deletion
`Cancelled on user deletion` (no MSS send). Terminal statuses: successful, failed, cancelled.

Timeouts (`dispatcher.py:600`): SIGALRM in the worker; also `fail_overdue_jobs` fails any job in PRE_PROC_W/EXEC_W/
PST_PROC_W whose `claimed_at` is older than its limit; the supervisor kills a worker past its deadline.

Delete (`service.py:231`): get (same 401/404 rules) → cancel (ignore already complete) → delete row and files.
Delete user (`:323`): cancel pending jobs, detach jobs (`user_id` null), delete user (bookings keep, user_id null).

### 5.3 Which job runs next (`dispatcher.py:754-825`)

Candidates: this device, stage EXEC_Q, non-terminal, oldest `created_at` first.
1. If a booking is active: the booker's oldest job that is not booking-excluded and has `estimated_duration ≤ seconds
   left`; if none and the booker has been idle < `max_idle_time`, run **nothing**; else fall through.
2. Otherwise the oldest candidate, restricted to `estimated_duration ≤ seconds until the next booking` if there is one.
Booker "active at": now if a job of theirs is executing; else max(booking start, `executed_at or updated_at` of their
jobs at EXEC_W or executed since the start). `force_normal_queue=true` marks the job booking-excluded.
Preprocessing and postprocessing are plain FIFO and ignore bookings.

### 5.4 Recalibration (`dispatcher.py:411-700`, `service.py:339-380`)

One `scheduled` row per device; scheduling deletes the scheduled row and nulls the interval of a running one.
A due row becomes `started`; if interval ≠ 0 the next is inserted immediately with due = now + interval. Runs only when
no execution/preprocessing is waiting. Limit `max_recalibration_queue_time`; end status `finished` or `failed` with
`error = repr(exception)` (Python repr text is visible in `/recalibration/info`). Abandoned `started` rows fail with
`the worker running it stopped before it ended`. Ended rows older than `recalibrations_ttl` are deleted except the
latest. Success: seed rewritten, new calibration published (with frames/defcals) and `recalibrated` sent.
`POST /recalibration/cancel` deletes the schedule; it does not interrupt a running one. With `calibrator=none`,
`recalibrate` returns nothing and nothing is published.

Calibrator (`rfqontrol/calibrator.py`): needs node and device configs
(`rfqontrol-tuner's config {file} not found`); couplers only if an SPI port and SPI config exist. Calls
`rfqontrol_tuner.Session.open(qubits, couplers, device_config, node_config, spi_config, spi_port, hardware_config,
clusters, start=<previous DeviceState json if present>, output=data_dir/rfqontrol-tuner/{now}, timeout=1800 for twin|None)`
then `run_nodes`: resonator_spectroscopy, qubit_01_spectroscopy, rabi_oscillations, ramsey_correction,
motzoi_parameter, n_rabi_oscillations, resonator_spectroscopy_1, ro_frequency_two_state_optimization,
ro_amplitude_two_state_optimization, qubit_12_spectroscopy, rabi_oscillations_12, ramsey_correction_12,
motzoi_12_parameter, resonator_spectroscopy_2, ro_frequency_three_state_optimization,
ro_amplitude_three_state_optimization, three_state_discrimination, [cz_chevron, cz_calibration, cz_local_phases, cz_rb],
randomized_benchmarking. Failures are logged per element. Mapping of the state into the calibration (`:186-303`):
qubit frequency `clock_freqs:f01` (Hz), `rxy:amp180`, `rxy:duration` (s), `rxy:motzoi`, pulse_type "Gaussian",
pulse_sigma = duration/8 (s), `t1_time`,`t2_echo_time` (unit "us"); resonator `measure:acq_delay`,
`measure:integration_time`, `extended_clock_freqs:readout_2state_opt`, `measure:ro_pulse_delay or 0`,
`measure:pulse_duration`, `measure_2state_opt:pulse_amp`, "Square"; lda `lda_coef_0/1, lda_intercept`; coupler
frequency = 4.4e9 − `cz_pulse_frequency`, amplitude, `parking_current` → cz_pulse_dc_bias, `cz_pulse_duration` →
duration_constant, `cz_dynamic_control/target` degrees → radians, pulse_type "wacqt_cz"; untuned couplers keep old values.

### 5.5 Reading/validating a circuit (`rfqontrol/circuits.py:141`; used at upload, preprocess and execute)

1. `rfqontrol.inspect_program(qasm)` → registers, frames, calibrations, externs. Errors: include/register-size/
   computation messages below; unknown value → `Identifier is not a number`; else
   `circuit {name} is not valid OpenQASM 3: line L, column C: {reason}` (C = rfqontrol's − 1; without position:
   `…OpenQASM 3: {reason}`).
2. Size: qubits = max(Σ global qubit registers, highest `$n`+1) ≤ device qubit count
   (`circuit {n} has {k} qubits, but the device has {m}`); classical bits ≤ max_clbits
   (`circuit {n} has {k} classical bits, but the device takes at most {m}`).
3. `a defcal of other than physical qubits, as $0, is not supported`; `a defcal with a result, as of measure, is not
   supported`; `a defcal of reset is not supported`; `extern capture_v0|v2|v3 is not supported`.
4. `convert_to_schedule(qasm, time_step=dt, device=<reading config>, loop_strategy=UNROLLED, max_operations=100000)`.
   The reading config (`configuration.py:97`) has stand-in pulses on `gate:*` ports and each calibrated frame; if an
   unknown but well-formed frame name appears, retry with 1 GHz placeholders. A negative frequency is deferred: refusal
   `rfqontrol refuses the circuit: {reason}` after the pulse limits had their say.
5. `a measurement that keeps no result is not supported`; `an assignment to a classical bit is not supported: a job's
   results are what is measured into its bits`; `circuit {n} declares {a} classical bits, but its OpenQASM has {b}`.
6. `compile_to_device`; walk the operations to collect needed gate pulses, frames, pulse plays
   (`a waveform has samples of a magnitude beyond 1`), captures (`only a capture, as capture_v1, may be assigned in a
   pulse-level block`; `capture_v1 takes a readout frame and a duration, as capture_v1(q12_readout, 2us)`), acquisitions
   (qubit number, classical bit). Classical bit index = position across global bit registers.

Refusal wording by rfqontrol `errors.Detail` variant (`:502-615`); unlisted → `rfqontrol refuses the circuit: {reason}`:

| Detail | Message |
|---|---|
| UncoupledQubits(a,b) / RepeatedQubit(q) | `qubits {a} and {b} have no coupler` / `qubits {q} and {q} have no coupler` |
| GateArity | `gate {g} takes {n parameter(s)} and {m qubit(s)}, but got {…[ and …]}` (only mismatching counts listed) |
| UnknownGate / NoCalibration | `gate {g} is not supported` |
| Computation(fault,gate=None) | `an expression cannot be computed: {division by zero|overflow|math domain error}` |
| Computation(fault,gate) | `gate {g} has a parameter that cannot be computed: {fault}` |
| NotANumber / UnknownValue(gate) / MeasuredValue(gate) | `gate {g} has a parameter that is not a number` |
| UnknownValue(is_duration) / NotADuration | `a duration of other than a number and a unit is not supported` |
| UnknownValue(function) | `Identifier is not a number` |
| NotAWaveform(found) | `waveform {node type} is not supported` (name→Identifier, integer→IntegerLiteral, float→FloatLiteral, imaginary→ImaginaryLiteral, duration→DurationLiteral, boolean→BooleanLiteral, bitstring→BitstringLiteral, unary→UnaryExpression, binary→BinaryExpression, index→IndexExpression, cast→Cast, concatenation→Concatenation, durationof→DurationOf, sizeof→SizeOf) |
| IndexOutOfRange/NotARegister/UndeclaredBit (of_capture), CaptureTarget | `a capture is assigned to one declared classical bit` |
| IndexOutOfRange/NotARegister(name) | `{classical bit|qubit} {name} is indexed by other than one number of its own` |
| UndeclaredBit | `classical bit {name} is not declared` |
| RegisterSizesDiffer | `a gate on registers of different sizes is not supported` |
| UndeclaredQubit | `qubit {name} is not declared` (if it is a frame name: treated as UnknownFrame) |
| MeasurementSize(q,b) | `a measurement of {q} qubits into {b} classical bits is not supported` |
| RegisterSize(w) | `a register's size must be a whole number, not {w}` |
| MissingInclude(f) | `include {f} is not supported` |
| MissingInput | `inputs and outputs are not supported` |
| UnknownGrammar / UnknownExtern | `calibration grammar {n} is not supported` / `extern {n} is not supported` |
| UnknownFrame | `{n} is not a frame the device publishes: they are named q12_drive, q12_readout and q12_q13_coupler` |
| FrameDeclaration | `frames other than the device's are not supported: play on q12_drive, q12_readout or q12_q13_coupler` |
| UnknownWaveform / EmptyWaveform | `waveform {n} is not supported` / `a waveform of no samples is not supported` |
| ArgumentCount | capture_v1: the capture_v1 message above; play/shift_phase/set_phase/shift_frequency/set_frequency: `{f} takes a frame and one argument`; else `waveform {f} takes {a or b} arguments` |
| UnknownFunction | `{n} in a pulse-level block is not supported` |
| DiscardedCapture | capture_v1: `a capture_v1 that keeps no result is not supported: assign it to a classical bit, as c[0] = capture_v1(q12_readout, 2us)`; else `{n} in a pulse-level block is not supported` |
| UnsupportedCapture / NotACapture | `only a capture, as capture_v1, may be assigned in a pulse-level block` |

### 5.6 Pulse limits (`base/pulse_limits.py`, `base/frames.py`)

Frame names: `^q(\d+)_(drive|readout)$|^q(\d+)_q(\d+)_(coupler)$`, canonical with 2-digit zero padding.
Calibrated frequencies: each qubit drive, resonator readout, coupler (CZ frequency).
No limits configured and a job has blocks → `the device takes no pulse-level jobs: its operators have set no pulse
limits`. Then per op: `frame {f} is not one of the device's`; `{kind} frames may not be played on this device`;
`{what}, {value} {unit}, is beyond the device's limit of {limit} {unit}` (values `%.6g`; no unit → no trailing space),
tolerance ×(1+1e-9). `what`: `the amplitude of a waveform on {f}`, `the samples of a waveform on {f}`,
`moving {f} from its calibrated frequency` (MHz), `a capture on {f}` (us), `the pulse-level blocks of a shot` (us),
`the energy on {f} in a shot`, `the energy on {f} over the job`. Energy = Σ|sample|²·dt; a square pulse uses
round(duration/dt) samples, a sampled one drops its last sample.

### 5.7 Execution (`rfqontrol/executor.py`)

Per circuit at compile (`:162`): refusal; calibration checks (`frame {f} is not one of the device's: {sorted names|none}`,
`qubit q{nn} is not calibrated`, `qubits {a} and {b} have no coupler`); if a block has plays and dt ≠ 1 ns:
`a block's samples are {dt} s apart, but rfqontrol plays one a nanosecond`; then
`convert_to_schedule(…, repetitions=shots, device=<device config>)` → `compile_to_device` → `qblox.compile`
(errors → `rfqontrol refuses the circuit: {exp}`). Circuit qubit i = i-th device qubit by number.
Run (`:197`): sleep `experiment_delay`; `Cluster.connect(addr, t)` (t = 10 s real, 300 s twin) for each cluster in the
program; `prepare` all, `start` all, `wait_done(duration + t)`, `get_results`, close. Each acquisition label = one
channel; averaged → mean over shots. Missing label → RuntimeError.

**Code that exists only in Python and shapes waveforms (must be ported exactly):**
- Device config document (`configuration.py:41-285`): JSON with `scheduling_strategy:"alap"`, per-qubit
  `BasicTransmonElement` (reset 300 µs; rz phase_direction, duration 4 ns; rxy = DRAG samples; measure params),
  `CompositeSquareEdge` CZ (phase corrections in degrees, flux samples), `program_rules` {shot_start_delay 500 µs,
  shot_end_delay/frame_grid/delay_grid/frame_update_duration/capture_grid 4 ns, capture_holds_frame, scalar_index,
  gates "cz_and_rotations", measurements "runs", acquisitions "numbered", waveforms "openpulse", frames with
  `negates_phase` on drives of "ahead" qubits}; ports `q06:mw|res`, `q06_q07:fl`, clocks `q06.01|ro`, `q06_q07.cz`.
  Complex samples as number or `[re,im]`.
- Calibration → pulses (`device.py:145-319`): durations rounded to 4 ns; beta = motzoi·duration/8; CZ duration =
  rise+constant, wait = before; frames of 0 Hz/NaN omitted; NaN phases → 0; phase direction = config, else "ahead" if
  `lo_freq < f` (or `interm_freq > 0`), default "behind".
- DRAG (`waveforms.py:24`): n = round(d/1ns), σ = d/8, t_k = k·1ns − d/2, g = A·exp(−t²/2σ²), dg = −β·t/σ²·g; subtract
  from each the mean of its first and last sample; sample = g + i·dg.
- Soft square (`:49`): amplitude×n convolved with a symmetric Hann window of width n//2
  (0.5−0.5cos(2πk/(w−1))), normalised by its sum, central n samples (start (w−1)//2).
- Defcals (`defcals.py`): per driven qubit `x`, `sx` (×0.5), `rz(angle theta)` = `shift_phase(qNN_drive, theta);`;
  `cz` in both orders (waveform, waits `delay[Ndt]`, play, barrier, two `shift_phase`, negated for ahead qubits).
  Program text: `defcal {sig} $a[, $b] {\n    stmt\n…}`; numbers are Python `repr(float)`, complex `a + bim`/`a - bim`,
  arrays `{…, …}`.
- Twin (`twin.py`, simulated devices): requires dummy instruments and exactly one cluster; errors `{names} is a dummy
  cluster, which plays on a simulated chip: add a [simulator.chip] section…`, `a simulated chip plays behind dummy
  instruments, but {names} is not one`, `…behind one cluster, but the instruments file lists {n}`. Coupler
  flux_per_amplitude ×2; CZ mixer 4.4 GHz; readout sink = module input 0; delay 0; `flux_phase_bins or None`. Parking
  currents are set on the emulated S4g rack at start.
  `check`/defaults are duplicated in `dev/check_gate_level.py`.

### 5.8 Results (`tasks.py:223-258`; `quantum_job/__init__.py`)

- Level 2: `memory` = per circuit a list of `shots` hex strings (Python `hex()`: `0x0`, `0x2`); bit i = classical bit
  i (bit 0 LSB); later measurement of a bit wins; unmeasured bits 0; width unlimited (up to max_clbits, i.e. big ints).
  State = `I·coef_0 + Q·coef_1 + intercept > 0` with `discriminators["lda"]["q{qubit_number}"]` — **unpadded** key
  (`utils.py:309`).
- Level 1: per circuit, per shot, per measured classical bit in ascending order, `[re, im]` (last measurement of the
  bit); non-finite → `[0,0]`; averaged → one "shot". [probed] `[[[[0.0276,0.0131]]]]`.
- `meas_return` in the result is `avg` or `single`.

---

## 6. Runtime dependencies

| Python | Used for | Rust replacement |
|---|---|---|
| fastapi, starlette, uvicorn | HTTP, routing, OpenAPI, /docs, CORS, multipart | axum + tower-http; utoipa or serve the committed openapi.json |
| pydantic, pydantic-settings, python-dotenv | validation, **error text/shape**, settings | serde + hand-written validation to reproduce 422/400 bodies; own env layering |
| sqlmodel / SQLAlchemy, alembic | tables, migrations | sqlx or rusqlite+postgres; own migration runner honouring `alembic_version` |
| pyjwt | HS256 tokens | jsonwebtoken (check leeway = 0) |
| cryptography | RSA-PSS max salt, OAEP, encrypted PEM | openssl or rsa crate (see risks) |
| websockets | sync MSS client | tokio-tungstenite |
| filelock | flock files | fd-lock / fs4 (same flock semantics for mixed deployments) |
| h5py, numpy, xarray | HDF5 results, IQ arrays, discrimination | hdf5-metno (libhdf5) or a pure writer; ndarray not really needed |
| pickle (stdlib) | preprocess→execute hand-over | serde JSON; or keep in memory in one process |
| toml | configs, seed rewrite | toml crate |
| pyyaml | instruments.yml | serde_yaml successor |
| rfqontrol (git a1d29361) | inspect, convert, compile, qblox compile, Cluster, Twin, SpiRack | the crates directly: rfqontrol-schedule (inspect_program, convert_to_schedule*, compile_to_device), -qblox, -error (Detail), -twin, -spirack, -emulator |
| rfqontrol-tuner (git e0011ec5) | recalibration | crate rfqontrol-tuner |

Not used at runtime: redis, rq, scipy, sklearn, qiskit, qutip; httpx only in tests and via fastapi[standard].
Stdlib pieces to replace: multiprocessing supervision, signals/SIGALRM, sd_notify, UDP, rotating log with lock.
Python 3.13 only. Dev: pytest (+xdist, timeout, mock, lazy-fixtures), time-machine, ruff.

---

## 7. Tests (`tests/`, 1161 collected)

Test functions (before parametrisation) per file:
- `api/`: app 12, bookings 19, devices 7, gate_level_jobs 27, jobs 61, logfiles 3, recalibration 14, switch 7,
  users 18 = **168, all HTTP-level**
- `services/`: circuit_results 8, dispatcher 7, job_log 3, jobs_store 3, pulse_limits 7, quantum_executor 10,
  quantum_job 3, reading_circuits 27, rfqontrol_calibrator 5, rfqontrol_circuits 13, rfqontrol_executor 22,
  schedule_snapshots 3, tasks 2 = 113, internal
- root: bookings 1, check_gate_level 10, device_parameters 14, devices 16, example_configs 2, logging 1, main 12,
  migrations 4, mss_client 8, mss_events 4, mss_nonces 3, openapi 3, packaging 4, settings 11, sql_db 2, styleguide 12,
  systemd 5, wakeups 5.

Harness: `tests/utils/env.py` sets all `BCC_*` for three devices (`system_test` on a twin of its clusters, `sim_1q`,
`sim_2q`) in a temp dir; `tests/utils/clients.py` = in-process `TestClient` (+ mocked durations/calibrator);
`tests/utils/api.py` = MSS signing helpers and token decryption; `tests/utils/mss.py` = `MockMss` patching
`websockets connect`; `tests/utils/workers.py` = `TestWorker`, the dispatcher run in-process (`run(is_burst=True)`),
with `time_machine` for bookings; keys and configs in `tests/fixtures/`. Markers: `real_time`, `full_recalibration`.

**Black-box reuse.** Only about 30 of the 168 API tests use neither mocks, the in-process worker, the fake clock nor
direct store/DB access (by a name-based scan: app 8, bookings 11, users 8, devices 2, jobs 3). The rest are reusable if
the harness is replaced:
1. a real mock MSS websocket server (records events, can refuse/stall) instead of patching `connect`;
2. an HTTP client with the same signing hook pointed at `bcc start` (the signed path comes from the URL);
3. drive the worker by running real processes and polling (no `run(is_burst)`); booking/idle tests need short limits
   (`BCC_MAX_IDLE_TIME`, …) since nonce age and JWT use the real clock and `BCC_CURRENT_DATE` only affects bookings;
4. seed state through the API or by writing the SQL schema of §4.1 (`tests/utils/jobs.py` writes the store directly);
5. replace `mocker` patches of durations/failures with configs that produce them.
Directly valuable as differential tests (run both implementations, compare output): `reading_circuits` (refusal
texts), `pulse_limits`, `circuit_results`, `rfqontrol_circuits`, `schedule_snapshots` (committed snapshots),
`device_parameters`, `settings` (env precedence), `migrations`. A recorded-probe harness comparing status/headers/body
between the Python and Rust servers is recommended for §1.

---

## 8. Packaging, deployment, CI, docs

- `pkg/`: `build.sh` (uv-managed Python + wheels into `build/bcc`; launcher runs `python -I -m main`),
  `build-rfqontrol.sh` (builds the Rust wheels), `build-linux.sh`, `package.sh` (nfpm 2.48.0, pinned sha256),
  `nfpm.yaml` (deb; rpm config kept, not built: `/usr/lib/tergite-backend`, `/usr/bin/bcc` symlink, `bcc@.service`,
  `/usr/sbin/bcc-provision`, `/usr/share/tergite-backend/{env.example,examples/}`, `/etc/bcc` 0750 root:bcc, depends
  openssl), debconf files, pre/post install/remove scripts, `macos/` (pkg, `launchd.plist` label
  `se.chalmersnextlabs.bcc.<name>`, logs `/usr/local/var/log/bcc/<name>.log`), `render.sh`, `publish.sh`, `release.sh`,
  `smoke-test.sh`.
- `bcc@.service`: `Type=exec`, user/group `bcc` (+`dialout`), `BCC_ENV_FILE=/etc/bcc/%i/backend.env`,
  `ExecStart=/usr/bin/%p start`, `WatchdogSec=60s`, `NotifyAccess=main`, `Restart=on-failure`, `TimeoutStopSec=5min`,
  `StateDirectory=bcc/%i`, sandboxing incl. `ProtectSystem=strict`, `SystemCallFilter=@system-service`,
  `RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6 AF_NETLINK`.
- `bcc-provision <name> [--device cluster|sim_1q|sim_2q] [--port] [--mss-url]` (name `[A-Za-z0-9_-]+`): writes
  `backend.env` (keys: DEFAULT_PREFIX, APP_SETTINGS, PORT, MACHINE_ROOT_URL, MSS_MACHINE_ROOT_URL, STORAGE_ROOT,
  BOOKING_DB_URL `sqlite:///{data}/booking.db`, JWT_SECRET, PRIVATE_KEY_FILE, PRIVATE_KEY_PASSWORD,
  MSS_PUBLIC_KEY_PATH, BACKEND_SETTINGS, CALIBRATION_SEED (in data dir), HARDWARE_CONFIG_FILE, INSTRUMENTS_FILE, three
  CALIBRATION_*_CONFIG_FILE), RSA-4096 AES-256-CBC key pair, copies examples; never overwrites an instance.
- CI: `.gitlab-ci.yml` stages tests (`ruff format --check`, `ruff check`, `pytest tests -n 4 --dist=worksteal -m "not
  real_time"`, `pytest tests -m real_time`; manual `full-recalibration`, 3 h), package (linux deb on debian:trixie,
  macOS), release; needs Rust and job-token access to the rfqontrol repos. `.github/workflows/{ci,release}.yml` mirror it.
- Behaviour docs: `docs/{auth,booking_and_queuing,configuration,deployment,dispatcher,executors,how_circuits_run,
  mss_events}.md`, `docs/schema/device_v1..v3.json` (not reviewed in detail), `.env.example`, `*.example.*` configs,
  `CHANGELOG.md`.

---

## 9. Performance and limits

**Baseline** (`dev/perf/baselines`, recorded on one machine with the *execution stubbed*, simulated 1-qubit device,
10 Locust users for 2 min; comparable only on the same machine; they predate some of the latest changes):

| Request | count | median ms | p95 | p99 | max |
|---|---|---|---|---|---|
| POST /jobs | 150 | 8 | 17 | 21 | 25 |
| POST /token | 150 | 4 | 15 | 51 | 51 |
| GET /jobs | 371 | 7 | 20 | 34 | 148 |
| GET /bookings (~36 kB) | 343 | 14 | 27 | 59 | 76 |
| GET / | 203 | 3 | 12 | 22 | 50 |

| Stage (150 jobs) | queued median / p95 ms | running median / p95 ms |
|---|---|---|
| preprocessing | 13.7 / 24 (max 1042) | 6.8 / 9.5 |
| execution (stub) | 3.9 / 5.1 | 20 / 25 (first 1010) |
| postprocessing | 6.4 / 12 (max 274) | 10 / 13 (first 268) |

RSS (MiB, median/max): API 139/141; heavy 360/361; light 320/324. CHANGELOG: API start ≈2 s and 80 MB (from 10 s,
330 MB). Probed on the twin (in-process, x + measure, 3 shots): preprocess 5-7 ms, execute 16-24 ms, post 4-6 ms.
Loading the encrypted RSA-4096 key ≈0.3 s (cached). Twin: 20 CZs ≈15 ms a shot at 64 flux bins (≈100 ms exact).
Reproduce with `dev/perf/record.sh <dir>` + `dev/perf/compare.py` (it starts `main.py`; needs adapting to a binary, and
`stub_worker.py`/`seed.py`/`stage_times.py` import Python internals).

Hot paths: upload check (reads every circuit, i.e. conversion + compile_to_device, up to 100k operations; synchronous in
the request on the API's event loop for `POST /jobs`), preprocess and execute each compile again (the circuit is read
and compiled ~3 times plus at upload), per-request nonce commit, list endpoints deserialise every row's JSON.

Hard limits: MAX_OPERATIONS 100 000 per circuit (~few hundred MB); max_clbits 1024 default; jobs list limit 1000
(default 100); bookings/users lists unbounded; Q1 sequencer 16384 instructions; waveforms |s| ≤ 1; loops unrolled;
reading-config cache 16; timing grid 4 ns; reset 300 µs, shot start delay 500 µs; idle poll 5 s; dispatcher margin 60 s;
restart back-off 10-300 s; health 5 s ×3; instrument timeouts 10/300/1800 s. No upload size limit.

---

## 10. Risks and open questions for the rewrite

**Contract fidelity**
1. **Pydantic-shaped error bodies.** 422 arrays (with `input`, `ctx`, CPython JSON messages) and the 400 `Invalid
   file: …` multi-line pydantic text with `errors.pydantic.dev/2.14` URLs cannot come for free. *Decide* what is
   contractual (probably status + `loc`/`type`/`msg`; check the MSS, dashboard and SDK for anything matching text).
2. **Lax parsing** (bool/int/datetime coercions, extra fields ignored, strict content-type, repeated `sort`,
   negative `skip`/`limit` accepted on bookings/users) is observable; serde defaults differ.
3. **Framework behaviours**: 307 slash redirects, 404/405 bodies, `vary: Origin`, CORS 400 text, `x-request-id`,
   FileResponse range/etag, `/docs`, `/openapi.json` (serve the committed file, but it then no longer self-checks).
4. **Accidental behaviours to keep or fix knowingly**: `sort=metadata` → 500; upload without a file → 400 "valid
   UUID4"; logfile with wrong/non-UUID id → 403; datetimes in booking messages in two formats; job_updated sent twice.
5. **Float/text formatting**: `21600.0`, `%.6g`, Python `repr(float)` in defcals, `json.dumps` spacing, `hex()`,
   `1e-9` vs `1e-09` in stored JSON, Python `repr(exception)` in recalibration errors.

**Crypto**
6. RSA-PSS with **maximum salt length** both ways (MSS signs/verifies with it): `aws-lc-rs`/`ring` only do
   salt = digest length; use openssl, or `rsa` with an explicitly computed salt length, and interop-test against the
   Python library, plus OAEP-SHA256 and AES-256-CBC-encrypted PKCS#8/traditional PEM from LibreSSL and OpenSSL.

**State and upgrade**
7. Existing databases must keep working: same schema, `alembic_version` 0001–0011 upgrade paths (including
   pre-alembic DBs skipped by 0001), naive-UTC text datetimes (SQLAlchemy format), `stage` names in the column vs ints
   in `job.data`, kept `mss_event.data` JSON and `device_parameters` JSON. Decide whether downgrade/rollback to Python
   must be possible (then do not add columns or change formats).
8. **Pickle** metadata of jobs preprocessed but not executed cannot sensibly be read by Rust: drain before upgrade, or
   re-preprocess from `job_upload_pool/{id}` (preferred), requeueing at PRE_PROC_Q.
9. **HDF5** must stay h5py-readable with the same attribute types, compound complex, bool enum, group order. libhdf5
   becomes a build/runtime dependency (deb, macOS pkg).
10. Mixed-process locking (flock, SQLite write locks) only matters if Python and Rust run side by side.

**Behaviour that lives only in Python and must be ported bit-exactly**
11. DRAG and soft-square samples, device-config document construction, phase-direction rules, pulse energy/limit
    rules, defcal text, readout→register mapping, LDA discrimination. Use `schedule_snapshots` and differential Q1ASM
    comparison as the gate; libm differences can change last bits of `exp`/`cos`.
12. **rfqontrol Rust API vs Python bindings**: confirm every binding used exists in the crates (DeviceConfig from a
    JSON document, HardwareConfig from the converted dict, ProgramSummary fields, `Detail` variants and their
    `Display`/`reason`, Cluster prepare/start/wait_done/get_results, Twin.start/rack_addresses, SpiRack). Some logic may
    live in `rfqontrol-ffi`/python glue rather than the crates. The pinned revision must match the one used in parity
    tests. Likewise rfqontrol-tuner: `Session.open/run_nodes/device_state`, `DeviceState` JSON, config loaders.
13. **Timeouts without SIGALRM**: Python interrupts a task inside the worker; Rust cannot interrupt a blocking compile
    or cluster wait safely — keep process-per-worker with supervisor kill, or add cooperative cancellation.
14. Rust stack depth: deep recursion in circuit reading now runs inside a server thread (rfqontrol recently had a stack
    overflow on recursive subroutines) — give compile threads explicit, large stacks and keep the API from aborting on a
    hostile circuit (the Python API survives only `RfqontrolError`s, not aborts, too).

**Questions / oddities to decide**
15. `.env.example` says calibrator default `none`; code default is `rfqontrol-tuner`.
16. LDA key is `q{n}` unpadded, frame names are `q{nn}`: a single-digit qubit id written `q06` in the seed's
    discriminators would not be found (likely latent bug).
17. `Job.calibration_date` is the *published* calibration at upload, discrimination uses the published calibration at
    postprocessing, while compilation uses the heavy worker's in-memory one. Keep?
18. Recalibration is not interruptible and blocks job execution for up to 90 min; `cancel` only stops the schedule.
19. Who else reads the storage files (job supervisor log, experiment log.txt, seed, tuner JSON)? Treat their formats as
    contract only if operators parse them.
20. A `POST /jobs` with a large upload is compiled synchronously in the API; in Rust move it to a blocking pool with a
    concurrency bound (behaviour improvement, not a contract change).
21. Python-only items with no replacement needed: GIL-driven multiprocessing for the API (`--workers`,
    `WEB_CONCURRENCY`, `--reload`) — accept and ignore, or keep flags for CLI compatibility (units call only `bcc start`).
22. Packaging must keep the names `bcc`, `bcc@.service`, `bcc-provision`, config paths and the `ready` log lines.
