# qrace

qrace, read */kreɪs/* to rhyme with "grace", is a toolkit for running a quantum computer, from a circuit in your program
to the pulses on the chip, and back to the counts. It is libraries, and each can be used without the others.

![The parts of qrace and what they say to each other](drawings/system.svg)

## What do you want to do?

| You want to | Use | Start at |
| --- | --- | --- |
| Write quantum programs, and run them on this computer or on a real device | `qrace-sdk` | [Getting started](sdk/getting-started.md) |
| Learn what quantum programs are, with no physics | `qrace-sdk` | [Five small programs](sdk/tutorial.md) |
| Try all of it on one computer | all of it | [The tutorial](tutorial.md) |
| Calibrate a chip | `qrace-tuner` | [A tuning session](tuner/reference/session.md) |
| Drive Qblox instruments from any language | `qrace-control` | [Its design](control/design.md) |
| Write software for a chip you do not have | `qrace-twin`, which simulates the instruments and the chip | [The twin](control/reference/twin.md) |
| Share a quantum computer with others | the application [qrace-cloud](https://github.com/qrace-org/qrace-cloud), which is made with qrace | [Its tutorial](https://qrace-org.github.io/qrace-cloud/latest/tutorial.html) |

[How it works together](how-it-works.md) explains the parts with a drawing each.

## In your language

The libraries work in Python, JavaScript and TypeScript, Java, C#, C++, Go, R, Swift, Dart and Ruby, and in Rust
and C. The functions have the same names in each. [What each can do](languages.md) compares them.

`qrace` is also a command: `qrace run bell.qasm` runs a circuit, and `qrace help` lists
the rest.

You need no quantum computer to try qrace: [the tutorial](tutorial.md) runs all of it on one computer, with a simulated chip.

## What comes next

[The roadmap](roadmap.md) has it.

qrace is made by Chalmers Next Labs AB, with [the work of many others](credits.md) in it, under the Apache License 2.0.
Write to contact@quantum.chalmersnextlabs.se.
