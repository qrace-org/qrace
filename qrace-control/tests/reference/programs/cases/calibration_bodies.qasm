//// the_types_of_openpulse
cal { port p; frame f; waveform w; frame g = newframe(p, 5e9, 0.0); waveform v = gaussian(0.5, 20ns, 5ns); }
cal { waveform a = {1.0, 0.5 + 0.5im}; const frame h = g; input port i; }
//// calls_on_frames
defcal x $0 {
    play(f, w);
    play(f, gaussian(0.5 + 0.1im, 20ns, 5ns));
    shift_phase(f, pi / 2);
    set_phase(f, -theta);
    set_frequency(f, 5.2e9);
    shift_frequency(f, 1e6 * 2);
    capture_v1(f, 100ns);
}
//// a_defcal_that_returns
defcal measure $0 -> bit {
    play(f, w);
    return capture_v2(f, 100ns);
}
defcal x $0 { return; }
//// timing_on_frames
cal { delay[10ns] f; delay[10dt] f, g; barrier f; barrier f, g; barrier; delay[2 * d]; }
//// control_flow
cal {
    for int i in [0:2] { play(f, w); }
    for frame g in {a, b} play(g, w);
    while (n < 3) { if (n == 1) break; else continue; }
    if (x) { { b; } } else c;
    switch (i) { case 1 { b; } default { c; } }
    box { delay[1ns] f; }
    end;
}
//// declarations
cal {
    int n = 1; float[64] x; complex[float[32]] z = 1im; duration d = 10ns; stretch s; bit[2] b; bool t = true;
    const int m = 2; input int i; output float o; array[int, 2] r; let a = q[0:1]; qubit[2] q;
    def g(frame f, waveform w) -> port { return f; }
    extern h(frame, port) -> waveform;
    extern k(int);
}
//// gates_and_qubits
cal { x $0; ctrl @ x $0, $1; gphase(1); reset $0; c = measure $0; rz(pi) q[0]; }
//// what_belongs_at_the_top_of_a_program
cal { a; pragma x
 c; }
cal { include "x.inc"; }
defcal x $0 { @k
 b; @noise 1 2
 c; }
//// casts_to_the_types_of_openpulse
cal { waveform(x); f(frame(y)); }
//// nop_is_a_name
cal { nop; nop a; nop(1); }
//// comments_and_lines
cal {
    // a comment
    port p;   /* another
    over lines */ frame f = newframe(p, 1.0, 2.0);

    play(f, w);
}
x $0; cal { a; } defcal y $1 { b;
  c; } cal {d;}
//// names_outside_a_calibration
int frame = 1; float port; waveform = 2; port(frame); nop;
//// an_empty_body
cal { } cal {} cal {
} defcal x $0 { /* only a comment */ } cal { // a comment
}
//// an_annotation_with_dots_in_a_body
cal { @rfqontrol.port zz
 port p; @a.b.c d e
 port q; @k.
 port r; @k .x
 port s; }
defcal x $0 { @rfqontrol.clock q0.ro
 frame f = newframe(p, 1, 0); }
@a.b.c d e
qubit q;
