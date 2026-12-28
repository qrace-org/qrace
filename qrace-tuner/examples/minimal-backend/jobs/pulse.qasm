// Turns qubit 0 further and further with a pulse of its own, and no calibrated gate: a Rabi oscillation.
// Bit n is read after a pulse of n tenths of the full amplitude, so it is 1 most often for n = 5.
OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

defcal kick(float amplitude) $0 { play(q0_01, drag(amplitude, 56ns, 7ns, 0.0)); }

bit[10] c;
for int n in [0:9] {
    reset $0;
    kick(n * 0.1) $0;
    c[n] = measure $0;
}
