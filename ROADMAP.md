# Roadmap

What is left to do in all of qrace. The commit that finishes an item deletes it here, and one that finds or leaves a gap adds
it. How the parts work today is in the design of each: [SDK](./qrace-sdk/docs/src/design.md),
[control](./qrace-control/docs/src/design.md), [tuner](./qrace-tuner/docs/src/design.md).

## 1. After the first release

- JavaScript's packages on npm, as [the other languages' are on their registries](./CONTRIBUTING.md#registries-of-the-other-languages).

## 2. The languages and their packages

- Linux with musl, as Alpine has.

## 3. The SDK

- Durations in `dt`, `stretch` and `durationof`, which depend on the device, but for those of a gate or a `box`.
- Integers of more than 64 bits.
- A `for` over the bits of a register.

## Later

### The system

- Windows, then phones. Nothing is built for either.

### The SDK

- A build for the browser, and a page to try circuits on.
- An extension for VS Code, which starts `qrace lsp` and colours a program. Later it also signs in to a
  [qrace-cloud](https://github.com/qrace-org/qrace-cloud) and runs jobs there.
- Julia, MATLAB, PHP, Perl, Fortran and OCaml, each when someone needs it.
- Simulators on a GPU and by tensor networks, error mitigation, QIR, and the servers of others.

### The control library and the twin

- What the [Qblox compiler](./qrace-control/docs/src/reference/qblox-compiler.md#not-supported-yet) lists as not supported
  yet: the QRC, the QSM and optical modulators.
- A `ConditionalOperation` on a result acquired outside the loop it is in, a result to play on that is acquired in a
  conditional, and a loop in a conditional.
- A condition that is none of the six operators a cluster takes on a set of results, such as `a && !b`.
- The QTM in the emulator, which needs times finer than a nanosecond and an input that turns volts into triggers.
- Mixers in the twin that are not ideal, for the corrections of a sequencer and the offsets of an RF output to make up for.
- Other controllers with a published protocol and no private package. QICK fits, through a server on the board. Presto would
  if IMP published its protocol. Tabor Proteus does not: it has no phase or frequency set per pulse.

### The tuner

- Nodes as data: a node read from a text with its program, its sweeps and the name of its fit, in all languages, and the
  tuner's own written so too. Only Rust can add a node today. What such a text has in it is in
  `plans/calibration.md` of [qrace-cloud](https://github.com/qrace-org/qrace-cloud), under "Nodes as data".
- Limits on frequencies, amplitudes, currents and lengths, which each program of a session is held to before it is played.
- `coupler_dc_spectroscopy` stores no curve for about one coupler in 17 swept over ±3 mA with its qubits' pull, and one in
  11 if their peaks are off by up to two steps.
- `coupler_dc_spectroscopy` stores a wrong curve for a few couplers whose qubits' peaks are off by up to two steps: about
  one in 1500 swept over ±3 mA, and one in 300 over ±1.5 mA. Where its junctions are unequal by 0.3, about one in 60.
- A node that measures how far the currents of couplers reach each other's SQUIDs.
- Other elements than a fixed-frequency transmon with a tunable coupler.
