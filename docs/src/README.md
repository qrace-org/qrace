# qrace

qrace is software for running a quantum computer, from a circuit in your program to the pulses on the chip, and back to
the counts. It is one system in parts, and each part can be used without the others.

![The parts of qrace and what they say to each other](drawings/system.svg)

## What do you want to do?

| You want to | Use | Start at |
| --- | --- | --- |
| Write quantum programs, and run them on this computer or on a real device | `qrace-sdk` | [Getting started](sdk/getting-started.md) |
| Learn what quantum programs are, with no physics | `qrace-sdk` | [Five small programs](sdk/tutorial.md) |
| Try the whole system on one computer | all of it | [The tutorial](tutorial.md) |
| Let others send jobs to your quantum computer | `qrace-backend` | [Deployment](backend/deployment.md) |
| Share quantum computers over the internet, among people with accounts | `qrace-cloud` | [Its tutorial](cloud/getting-started.md) |
| Calibrate a chip | `qrace-tuner` | [A tuning session](tuner/reference/session.md) |
| Drive Qblox instruments from any language | `qrace-control` | [Its design](control/design.md) |
| Write software for a chip you do not have | `qrace-twin`, a simulated one | [The twin](control/reference/twin.md) |

[How it works together](how-it-works.md) explains the parts with a drawing each.

## In your language

The libraries work in Python, JavaScript and TypeScript, Java, C#, C++, Go, R, Swift, Dart and Ruby, and in Rust
and C. The functions have the same names in each. [What each can do](languages.md) compares them.

`qrace` is also a command: `qrace run bell.qasm` runs a circuit, `qrace backend start` a backend, and `qrace help` lists
the rest.

You need no quantum computer to try qrace: [the tutorial](tutorial.md) runs all of it on one computer, with a simulated chip.

## What comes next

[The roadmap](roadmap.md) has it.

qrace is made by Chalmers Next Labs AB, with [the work of many others](credits.md) in it, under the Apache License 2.0.
Write to contact@quantum.chalmersnextlabs.se.
