# How it works together

A quantum computer is a small chip in a very cold place. All that reaches it are microwave pulses and currents, and all
that comes back are weak microwaves. qrace is what stands between that chip and a line such as `circuit.h(0)`.

## The parts

![The parts of qrace and what they say to each other](drawings/system.svg)

- **qrace-sdk** is a library in your program. It builds circuits, draws them, simulates them and sends them away.
- **qrace-control** is a library that turns a circuit into pulses, has the instruments play them, and reads the answer.
- **qrace-tuner** is a library that finds out how the chip has to be played: how long, how loud and at which frequency.
- **qrace-twin** is a digital twin of the hardware: the Qblox clusters, the SPI racks, the wiring and the chip. The
  programs above cannot tell the difference, so all of qrace runs on a laptop.

To let others use a chip, there is the application [qrace-cloud](https://github.com/qrace-org/qrace-cloud), which is made with these libraries
and is installed on servers:

- **qrace-runner** runs beside the instruments. It takes circuits as jobs, decides whose turn it is, runs them and keeps the
  results.
- **qrace-cloud** runs on the internet. It gives people accounts and projects, and passes their circuits on to the runners of
  many chips.

Each part knows only those below it. The SDK does not know the instruments, and the control library does not know who
sent a circuit. What the SDK and a runner say to each other is [OpenQASM 3](https://openqasm.com), the common language
of quantum circuits.

## The way of a circuit

![The way of a circuit from the SDK to the chip and back](drawings/circuit.svg)

1. **You build a circuit** with any gates between any qubits.
2. **The SDK fits it to the device.** A chip has a few gates of its own, and only some of its qubits are coupled, so the
   circuit is rewritten to one that does the same with what is there.
3. **A runner takes it as a job**, and gives it a place in the queue. A program beside the instruments
   [needs none](sdk/running-on-hardware.md).
4. **The control library compiles it**, first to a schedule, then to pulses with exact times, and then to a small program
   for each sequencer, the part of an instrument that plays pulses and listens.
5. **The instruments play it** a thousand times or so. Each time, called a shot, each measured qubit answers with a signal,
   whose strength and phase make it a point in a plane.
6. **A line in that plane tells a 0 from a 1.** The bits of all shots are counted, and the SDK gives you the counts.

## Calibration

A chip is not born knowing its gates, and what was right yesterday has drifted today. So before it runs circuits, and
again now and then, it is calibrated.

![The tuner's loop, from rough values to a seed file](drawings/calibration.svg)

The tuner works through steps called **nodes**. Each plays a program that varies one thing, such as how strong a pulse is,
and looks for where the answer is best. The value it finds is used by the next node, so the calibration starts with rough
values and ends with fine ones. The same control library plays the tuner's programs and yours, so what is calibrated is
what your circuits play.

The tuner writes all it found into a **seed file**, from which a runner starts. (It has nothing to do
with the `--seed` of a simulation, which makes its chances fall alike each time.) From then on the runner has the tuner
calibrate again by itself: at set times, or when an administrator asks.

## Who may send a job

A program that runs beside the instruments needs to ask nobody. One that sends jobs over the network has a token of a cloud, or
a key that the administrator of a runner has registered.
[How qrace-cloud works](https://qrace-org.github.io/qrace-cloud/latest/how-it-works.html) has both, with a drawing each.
