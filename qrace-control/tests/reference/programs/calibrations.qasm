OPENQASM 3.0;
defcalgrammar "openpulse";

#pragma backend lab
pragma shots 1024   

cal {
    extern port d0;
    extern port r0;
    frame drive = newframe(d0, 5.1e9, 0.0);
    waveform flat = constant(0.2, 100ns);
}

defcal x $0 {
    play(drive, gaussian(0.5, 20ns, 5ns));
}

defcal rz(angle[20] theta) $0 {
    shift_phase(drive, -theta);
}

defcal rx(pi / 2) $0 { play(drive, flat); }

defcal cz $0, $1 {
    if (true) { barrier $0, $1; }
}

defcal measure $0 -> bit {
    play(readout, flat);
    return capture_v2(acquire, flat);
}

defcal measure_iq(float scale) q -> complex[float[32]] {}

defcal reset $0 { delay[300us] $0; }

@noise.profile depolarizing 0.01
@crosstalk
@binding(linear) q0 -> $0
x $0;

@keep
cal { set_frequency(drive, 5.2e9); }

qubit q;
bit c;
c = measure $0;
complex[float[32]] iq = measure_iq(0.5) q;
measure_iq(2.0) q -> iq;
iq = measure_iq q;
