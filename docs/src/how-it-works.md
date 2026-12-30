# How it works together

A quantum computer is a small chip in a very cold place. All that reaches it are microwave pulses and currents, and all
that comes back are weak microwaves. qrace is what stands between that chip and a line such as `circuit.h(0)`.

## The parts

![The parts of qrace and what they say to each other](drawings/system.svg)

- **qrace-sdk** is a library in your program. It builds circuits, draws them, simulates them and sends them away.
- **qrace-backend** is a server beside the instruments. It takes circuits as jobs, decides whose turn it is, runs them and
  keeps the results.
- **qrace-control** is a library that turns a circuit into pulses, has the instruments play them, and reads the answer.
- **qrace-tuner** is a library that finds out how the chip has to be played: how long, how loud and at which frequency.
- **qrace-twin** stands in for the instruments and the chip. The programs above cannot tell the difference, so all of
  qrace runs on a laptop.
- **qrace-cloud** is a server on the internet. It gives people accounts and projects, and passes their circuits on to the
  backends of several laboratories.

Each part knows only those below it. The SDK does not know the instruments, and the control library does not know who
sent a circuit. What the SDK and the backend say to each other is [OpenQASM 3](https://openqasm.com), the common language
of quantum circuits.

## The way of a circuit

![The way of a circuit from the SDK to the chip and back](drawings/circuit.svg)

1. **You build a circuit** with any gates between any qubits.
2. **The SDK fits it to the device.** A chip has a few gates of its own, and only some of its qubits are coupled, so the
   circuit is rewritten to one that does the same with what is there.
3. **The backend takes it as a job**, and gives it a place in the queue.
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

The tuner writes all it found into a **seed file**, from which a backend starts. (It has nothing to do
with the `--seed` of a simulation, which makes its chances fall alike each time.) From then on the backend has the tuner
calibrate again by itself: at set times, or when an administrator asks.

## Which computer runs what

![What runs on which computer, in three set-ups](drawings/machines.svg)

- **On a laptop**, the backend runs a simulated chip and answers that laptop only. [The tutorial](tutorial.md) sets this
  up.
- **In one laboratory**, the backend is a service on the computer beside the instruments. Colleagues send jobs over the
  network, each with [a key](#who-may-send-a-job).
- **With a cloud**, people have accounts at one address and choose among several backends, which can be in different places.
  Each backend connects to the cloud, so a laboratory opens no port to the internet.
  [Its tutorial](cloud/getting-started.md) sets one up on a laptop.

## Who may send a job

There are three ways in.

### Through a cloud

![A job on its way through a cloud](drawings/access-by-cloud.svg)

The cloud knows the people, and the backend knows its cloud. Circuits and results pass through the cloud, over a connection
that the backend has opened. The backend does only what its cloud has signed.

### With a key

![A job allowed in by a client's key](drawings/access-by-key.svg)

Without a cloud, a program makes a pair of keys. It gives the public one to the backend's administrator and signs every
request with the private one, which never leaves its computer. The backend checks that the request is signed by that key,
is recent, has not been sent before and comes from an allowed network.

### Through tergite-frontend

![A job allowed in by the token of tergite-frontend](drawings/access-by-token.svg)

A backend also works with [tergite-frontend](https://github.com/tergite/tergite-frontend), in place of a cloud. For each job
the backend gives it a token that is good for that job only. The circuits go straight to the backend, which must be reachable.

[Access](backend/auth.md) has the details of the last two.
