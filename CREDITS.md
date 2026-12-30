# Credits

qrace is by Chalmers Next Labs AB. Martin Ahindura is its architect and wrote it in Rust. Much of it is a port of
earlier projects, and the people below made those what they are.

## qrace-sdk

It comes from the [tergite](https://github.com/tergite/tergite) SDK.

### Miroslav Dobsicek

- The first version of the tergite SDK, on Qiskit
- Demonstrations of quantum computing with high-performance computing

### Axel Andersson

- Support for OpenPulse
- Demonstrations of quantum computing with high-performance computing

### Stefan Hill

- Demonstrations of quantum computing with high-performance computing

### Martin Ahindura

- Authentication by bearer token
- Unit and integration tests, and the CI/CD pipelines
- The end-to-end test suite
- Implementation of the CZ gate

### Adilet Tuleuov

- Implementation of the CZ gate

### Pontus Vikstål

- Implementation of the CZ gate

### Raiyan Yahya

- The end-to-end test suite

## qrace-tuner

It is a port of [tergite-tuner](https://github.com/tergite/tergite-tuner), which was
[tergite-autocalibration](https://github.com/tergite/tergite-autocalibration) before.

### Gustav Grännsjö

- The first version of tergite-autocalibration

### Johan Blomberg

- The first version of tergite-autocalibration

### Eleftherios Moschandreou

- The revised second version of tergite-autocalibration
- The first full proof of concept of a chip's full calibration

### Liangyu Chen

- Improvements on the automatic tune-up of the CZ gate

### Tong Liu

- Demodulation channels
- Recalibration

### Michele Faucci Giannelli

- The automated scan for the CZ gate's starting parameters: bias current, amplitude, frequency, and time if not fixed

### Stefan Hill

- The command-line interface and infrastructural components
- Work on turning the application into a library

### Amr Osman

- Improvements on the automatic tune-up of the CZ gate

### Damien Crielaard

- The dataset browser

### Joel Sandås

- Documentation of the first nodes that calibrate a single qubit

### Martin Ahindura

- The simpler interface of tergite-tuner, made to be used as a library

## qrace-control

Its twin of a chip is a port of [tergite-twin](https://github.com/tergite/tergite-twin).

### Martin Ahindura

- Architect of tergite-twin: its first simulator, of a single transmon and the Q1 sequencers, and the integrated twin

### Adilet Tuleuov

- Architect of [tergite-chipcal](https://github.com/tergite/tergite-chipcal), whose model of transmons, flux-tunable
  couplers and their CZ tergite-twin ports

### Eleftherios Moschandreou

- Architect of tergite-autocalibration, which tergite-chipcal was developed with a lot of help from

What it takes from qblox-scheduler is in its [NOTICE](./NOTICE).

## qrace-runner

It was made here as `qrace-backend`, and is a part of [qrace-cloud](https://github.com/qrace-org/qrace-cloud) now.
It is a rewrite of [tergite-backend](https://github.com/tergite/tergite-backend), whose history it continues.

### Miroslav Dobsicek

- The first version of the tergite-backend
- Support for [Labber](https://www.keysight.com/us/en/products/software/application-sw/labber-software.html)
- Original FIFO queueing

### Axel Andersson

- Support for [quantify-scheduler](https://quantify-os.org/docs/quantify-scheduler)

### David Wahlstedt

- Device configuration setup
- Data storage in redis

### Abdullah-Al Amin

- Integration of Bachelors students' project on data visualization
- Data storage in redis

### Martin Ahindura

- Authenticated and authorized requests to/from clients including 
  [MSS](https://github.com/tergite/tergite-mss) and the general internet.
- Tracking of execution time of jobs
- Hardware configuration clean up with YAML and TOML
- integration test suite plus CI/CD
- Simplification of data storage in redis
- Advanced queue supporting both booked time slots and FIFO (first in, first out)

### Nicklas Botö

- Integration of Bachelors students' project on data visualization
- Support for simulator backend

### Fabian Forslund

- Integration of Bachelors students' project on data visualization
- Support for simulator backend

### Pontus Vikstål

- Implemented the Qiskit pulse simulator

### Stefan Hill

- Implemented the Qiskit pulse simulator

### Adilet Tuleuov

- Implemented the Qiskit pulse simulator
- Hardware configuration cleanup with TOML

### qpi-driver

- The translation of gate-level circuits into native gates, their quantify schedules and the
  coupler's CZ follow [qpi-driver](https://github.com/sopherapps/qpi)'s, by Martin Ahindura,
  under the MIT License
