# Tergite Backend (formerly Tergite BCC)

![CI](https://github.com/tergite/tergite-backend/actions/workflows/ci.yml/badge.svg)

The Backend in the [Tergite software stack](https://tergite.github.io/) of the WACQT quantum computer.
It runs quantum jobs on devices controlled by Qblox clusters, or on simulated devices.

**This project is developed by a core group of collaborators.**    
**Chalmers Next Labs AB (CNL) takes on the role of managing and maintaining this project.**

## Version Control

The tergite stack is developed on a separate version control system and mirrored on Github.
If you are reading this on GitHub, then you are looking at a mirror. 

## Dependencies

To build it from a checkout:

- [Rust](https://rustup.rs), 1.94 or newer
- a C compiler and [cmake](https://cmake.org), which builds HDF5
- [git](https://git-scm.com/downloads), with access to Next Labs' copies of rfqontrol and
  rfqontrol-tuner, and OpenSSL, which macOS and most Linux distributions come with

## Quick Start

This starts the backend from a checkout with a simulated two-qubit device, `sim_2q`, so it needs
no hardware. To install it as a service instead, see [docs/deployment.md](./docs/deployment.md).

- Clone the repo, beside [tergite-frontend](https://github.com/tergite/tergite-frontend) if you
  run MSS from its Quick Start

```shell
git clone https://github.com/tergite/tergite-backend.git
cd tergite-backend
```

- Build `bcc`, which takes a few minutes the first time

```shell
cargo build --release --locked -p bcc
```

- Generate the backend's key pair. MSS checks the backend's events with its public key.

```shell
openssl genpkey -algorithm RSA -out private-bcc-key.pem -pkeyopt rsa_keygen_bits:4096
openssl rsa -pubout -in private-bcc-key.pem -out public-bcc-key.pem
```

- Put MSS's public key, `public-mss-key.pem`, in this folder. For an MSS run from
  tergite-frontend's Quick Start, beside this repo, make it from MSS's private key:

```shell
openssl rsa -pubout -in ../tergite-frontend/private-mss-key.pem -out public-mss-key.pem
```

  For an MSS elsewhere, copy its `public-mss-key.pem` from that machine. Without any MSS,
  generate a throwaway pair:

```shell
openssl genpkey -algorithm RSA -out private-mss-key.pem -pkeyopt rsa_keygen_bits:4096
openssl rsa -pubout -in private-mss-key.pem -out public-mss-key.pem
```

- Create the `.env` file. `BCC_DEFAULT_PREFIX` is the name MSS knows the backend by, and the
  backend expects MSS at `http://localhost:8002`; set `BCC_MSS_MACHINE_ROOT_URL` if yours is
  elsewhere. Every other setting, its default and what it does, is in `examples/env.example`.

```shell
cat > .env <<EOF
BCC_DEFAULT_PREFIX=sim_2q
BCC_JWT_SECRET=$(openssl rand -hex 32)
BCC_CALIBRATOR=rfqontrol-tuner
EOF
```

- Copy the configs of the simulated device

```shell
cp tests/fixtures/backend_config.simq2.toml backend_config.toml
cp tests/fixtures/sim_2q.seed.toml calibration.seed.toml
cp tests/fixtures/dummy-hardware-config.json hardware-config.json
cp tests/fixtures/dummy-instruments.yml instruments.yml
cp tests/fixtures/chip_calib_device_config.toml device_config.calib.toml
cp tests/fixtures/chip_node_config.toml node_config.calib.toml
cp tests/fixtures/dummy_spi_config.calib.toml spi_config.calib.toml
```

- Start the backend

```shell
./dev/start_bcc.sh
```

- Open [http://localhost:8000/docs](http://localhost:8000/docs) to see the interactive API docs.

Without MSS running, the backend still starts; it keeps its events and sends them once MSS is up.
MSS needs the backend's public key, `public-bcc-key.pem`, and a `[[backends]]` entry named
`sim_2q` at `http://127.0.0.1:8000`, which tergite-frontend's example config has: see its
[Quick Start](https://github.com/tergite/tergite-frontend#quick-start).
To run a real device on Qblox clusters, see [docs/configuration.md](./docs/configuration.md).

## Documentation

| Document | Read it to |
| --- | --- |
| [docs/design.md](./docs/design.md) | understand how the backend is built, before changing it |
| [docs/roadmap.md](./docs/roadmap.md) | see what is planned |
| [CONTRIBUTING.md](./CONTRIBUTING.md) | run the tests and follow the code conventions |
| [docs/rust_for_python_readers.md](./docs/rust_for_python_readers.md) | read the Rust here if you know Python |
| [docs/configuration.md](./docs/configuration.md) | configure a device, real or simulated |
| [docs/deployment.md](./docs/deployment.md) | install and run the backend as a service |
| [docs/how_circuits_run.md](./docs/how_circuits_run.md) | know what the backend does to a circuit that can change its results |
| [docs/booking_and_queuing.md](./docs/booking_and_queuing.md) | know how bookings decide which job runs |
| [docs/rewrite_gains_and_costs.md](./docs/rewrite_gains_and_costs.md) | know what rewriting the backend in Rust gained and cost |
| [docs/](./docs) | dig into the internals: the dispatcher, MSS events, auth, executors |

## Contribution Guidelines

If you would like to contribute, please have a look at our
[contribution guidelines](./CONTRIBUTING.md)

## Authors

This project is a work of
[many contributors](https://github.com/tergite/tergite-backend/graphs/contributors).

Special credit goes to the authors of this project as seen in the [CREDITS](./CREDITS.md) file.

## ChangeLog

To view the changelog for each version, have a look at
the [CHANGELOG.md](./CHANGELOG.md) file.

## License

[Apache 2.0 License](./LICENSE.txt)

## Acknowledgements

This project was sponsored by:

-   [Knut and Alice Wallenberg Foundation](https://kaw.wallenberg.org/en) under the [Wallenberg Center for Quantum Technology (WACQT)](https://www.chalmers.se/en/centres/wacqt/) project at [Chalmers University of Technology](https://www.chalmers.se)
-   [Nordic e-Infrastructure Collaboration (NeIC)](https://neic.no) and [NordForsk](https://www.nordforsk.org/sv) under the [NordIQuEst](https://neic.no/nordiquest/) project
-   [European Union's Horizon Europe](https://research-and-innovation.ec.europa.eu/funding/funding-opportunities/funding-programmes-and-open-calls/horizon-europe_en) under the [OpenSuperQ](https://cordis.europa.eu/project/id/820363) project
-   [European Union's Horizon Europe](https://research-and-innovation.ec.europa.eu/funding/funding-opportunities/funding-programmes-and-open-calls/horizon-europe_en) under the [OpenSuperQPlus](https://opensuperqplus.eu/) project
