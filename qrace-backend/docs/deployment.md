# Deployment

How to install and run BCC on a machine that serves a device. To run it from a checkout
while developing, follow the [README's quick start](../README.md#quick-start) instead.

## Install as a service

Each release ships a deb (Linux amd64) and a macOS installer (arm64). Both run devices on
Qblox clusters and simulated devices.

1. Install the package. The deb asks for a first instance: its name (which becomes its
   `DEFAULT_PREFIX`), its device, port and MSS URL.

   ```shell
   sudo apt install ./tergite-backend_<version>_amd64.deb
   ```

2. Create any other instance (or the first one on macOS, whose installer asks nothing).
   `--device` is `cluster` (the default), `sim_1q` (one simulated transmon) or `sim_2q` (two
   and their coupler). `--port` and `--mss-url` override the defaults.

   ```shell
   sudo bcc-provision lab1
   sudo bcc-provision sim1 --device sim_2q --port 8001
   ```

   On macOS, `/usr/local/sbin` is not on the `PATH`, so give the full path:

   ```shell
   sudo /usr/local/sbin/bcc-provision sim1 --device sim_2q --port 8001
   ```

3. Configure the instance:
   - edit its configs in `/etc/bcc/<name>/`. Provisioning set `name` in its
     `backend_config.toml` to the instance's name; keep it so, as MSS refuses the events of a
     device whose name is not its backend's;
   - edit its starting calibration in `/var/lib/bcc/<name>/calibration.seed.toml`, which
     recalibrations rewrite;
   - copy MSS's `public-mss-key.pem` into `/etc/bcc/<name>/`, unless MSS runs on the same
     machine;
   - give MSS the `[[backends]]` entry and `public-bcc-key.pem` that provisioning printed.

4. Start it, now and on every boot, and follow its log:

   ```shell
   sudo systemctl enable --now bcc@lab1
   journalctl -u bcc@lab1 -f
   ```

   On macOS:

   ```shell
   sudo launchctl bootstrap system /Library/LaunchDaemons/se.chalmersnextlabs.bcc.lab1.plist
   sudo tail -f /usr/local/var/log/bcc/lab1.log
   ```

| Path (Linux) | Holds |
| --- | --- |
| `/etc/bcc/<name>/` | `backend.env`, the key pair, the device configs; read-only to the service |
| `/var/lib/bcc/<name>/` | the calibration seed, the database, jobs and results |

On macOS the same folders are under `/usr/local/`, and a LaunchDaemon runs each instance.

The deb needs glibc 2.39 or newer (Ubuntu 24.04, Debian 13).

## Build from source

Without the packages, build the `bcc` binary with [Rust](https://rustup.rs) (the version
`Cargo.toml` names, or newer), a C compiler and [cmake](https://cmake.org), which builds HDF5.
git needs access to Next Labs' copies of rfqontrol and rfqontrol-tuner. This runs BCC in the
foreground, not as a service.

```shell
CARGO_NET_GIT_FETCH_WITH_CLI=true cargo install --locked \
  --git https://github.com/tergite/tergite-backend --tag v<version> bcc
bcc start --env-file backend.env
```

`cargo uninstall bcc` removes it. In a checkout, `cargo build --release -p bcc` builds
`target/release/bcc`.

Installed outside a checkout, the default paths of the other files do not exist, so the env
file must give each of them as an absolute path, as `bcc-provision` writes them:
`BCC_STORAGE_ROOT`, `BCC_BOOKING_DB_URL`, `BCC_PRIVATE_KEY_FILE`, `BCC_MSS_PUBLIC_KEY_PATH`,
`BCC_BACKEND_SETTINGS`, `BCC_CALIBRATION_SEED`, `BCC_HARDWARE_CONFIG_FILE`,
`BCC_INSTRUMENTS_FILE` and the three `BCC_CALIBRATION_*_CONFIG_FILE`s.

## The `bcc` command

| Command | Runs |
| --- | --- |
| `bcc start` (the default) | the API, a heavy worker per device and `--light-workers` light workers (default 1); restarts a worker that stops alone, and stops them all if the API stops |
| `bcc serve` | the API alone |
| `bcc worker --kind heavy` / `--kind light` | one worker alone |
| `bcc check-gate-level <env files>` | a check of devices' configs for gate-level jobs, without their instruments |

`start` and `serve` take `--port`, `--host` and `--forwarded-allow-ips`. The API is one process
that serves requests on every processor: `--workers`, and `serve`'s `--reload`, are still
accepted, but have no effect, and `bcc` says so as it starts. Restart it to read a changed
config.

`bcc` reads the env file named by `--env-file` or `BCC_ENV_FILE`, or else the `.env` in the
folder it starts in.

## Serve several devices from one process

Give each device's env file:

```shell
bcc start --env-file loke.env --env-file thor.env
```

or name them in `BCC_ENV_FILE`:

```shell
BCC_ENV_FILE="$PWD/loke.env:$PWD/thor.env" bcc start
```

- Each device's API is under its `DEFAULT_PREFIX`: `http://localhost:8000/loke/bookings`. A
  path naming no device reaches the first one.
- Each device gets its own heavy worker; the light workers serve every device.
- In the environment, `BCC_<NAME>` (say `BCC_MAX_IDLE_TIME`) overrides every device's env
  file, and `BCC_<PREFIX>_<NAME>` (say `BCC_LOKE_MAX_IDLE_TIME`) overrides one device's.

## Build the packages

The deb and the macOS installer install the `bcc` binary, which `pkg/build.sh` builds into
`build/bcc` for the machine's own OS and architecture, in a few minutes. It needs what
[building from source](#build-from-source) needs; `pkg/build-linux.sh` installs that in a
container. `pkg/package.sh deb` makes the deb from it, with nfpm in docker, and
`VERSION=<version> pkg/macos/build.sh` the macOS installer.

```shell
pkg/build.sh
BCC_ENV_FILE="$PWD/.env" build/bcc/bcc start
```

CI builds both packages on every `v*` tag, installs each, smoke-tests a device on clusters
and simulated ones, and attaches them to the release. GitHub's builds read rfqontrol and
rfqontrol-tuner with the `RFQONTROL_DEPLOY_TOKEN` and `RFQONTROL_TUNER_DEPLOY_TOKEN` secrets,
deploy tokens of their projects with the `read_repository` scope and the username
`tergite-backend`; GitLab's, with their job token, which each project's CI/CD settings must
allow. The macOS runner gets Rust through rustup the first time, in its home folder.
