<!-- Written by tools/check_capabilities.py from capabilities.toml: do not change it here. -->

Each of the ten languages does all of the following, and a test in each language shows it.

## qrace-sdk: circuits

- Build a circuit, and look at what it does
- Read a circuit from an OpenQASM file
- Leave angles open, and give them values later
- Format a program
- Convert OpenQASM 2 to 3
- Draw a circuit as text
- Draw a circuit as SVG
- Draw a circuit as LaTeX
- Draw counts as a histogram
- Simulate a circuit, with the same counts for the same seed
- Simulate noise on chosen gates and qubits
- Compute a circuit's state
- Find an observable's value in a state or in counts
- Estimate an observable on noisy qubits
- Compute gradients of a circuit's angles
- Estimate a phase
- Search with Grover's algorithm
- Add and multiply numbers
- Fit a circuit to a backend, run it there and count
- Get the bits of each shot of a job
- Get the points in the IQ plane that a job measured
- Get the raw signal that a job measured
- Save all that a job measured to a file, and read it
- Send jobs with a key of one's own

## qrace-control and qrace-twin: pulses

- Compile an OpenQASM 3 program for the clusters it runs on
- Convert an OpenQASM 3 program to a schedule
- Build a schedule in code
- Say where a mistake in a program is
- Run a program on a cluster, and get its results
- Work out a program's outputs from what was measured
- Upload a sequence to one sequencer and run it
- Change a sequencer's settings
- Set currents and voltages on an SPI rack
- Start a simulated chip behind emulated instruments

## qrace-tuner: calibration

- Tune a qubit, and follow each step as it runs
- Tune the CZ gate of two qubits, and write the seed file that qrace-backend starts from
- Run chosen steps in a chosen order
- Go on from what an earlier session found
- Analyse a recorded dataset without an instrument

## qrace-cloud: devices shared over the internet

- Ask a cloud for anything that its API does
- Have a device check circuits before there is a job of them
- Write what a cloud gives into a file, such as all that a job measured
- Say what a cloud refuses, and why
- List what a cloud can be asked
- Start a cloud of one's own, and stop it
- Make a token for someone without a login
