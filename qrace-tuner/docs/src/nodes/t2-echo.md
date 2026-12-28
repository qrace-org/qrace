# t2_echo

Measures how long each qubit keeps its phase with an echo, which undoes a dephasing that does not change
during the delay. It runs after `t2`.

## What it measures

S21 after a half pi pulse, half the delay, a pi pulse, half the delay and a half pi pulse:

```qasm
for int point in [0:points - 1] {
    for int element in [0:elements - 1] {
        barrier q;
        reset q[element];
        x90 q[element];
        delay[delays[element, point] / 2] q[element];
        x q[element];
        delay[delays[element, point] / 2] q[element];
        x90 q[element];
        measured[element * points + point] = measure q[element];
    }
}
```

The qubits run one at a time, as `t2`'s.

## Its settings

| Setting | Is | Default |
| --- | --- | --- |
| `delays` | The delays in seconds, as `t1`'s, each a whole number of 2 ns, as its halves are waited. | As `t2`'s. tergite-tuner's are 21, from 8 ns to 1.3 ms. |
| `repetitions` | How many times the program runs, in the `all` section. | 1024, tergite-tuner's. |

## What it finds

As `t1`: an exponential decay, fitted over the delays in microseconds.

| Fit | Is | Field |
| --- | --- | --- |
| `time` | `tau`, in microseconds. | `t2_echo_time` |

## How it fails

As `t1`.

## On the twin

The twin's dephasing is Markovian, so the echo undoes none of it: on each test chip, every qubit's T2 echo
is within 4 errors of its T2.
