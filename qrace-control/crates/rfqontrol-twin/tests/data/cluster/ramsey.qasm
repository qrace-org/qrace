OPENQASM 3;
defcalgrammar "openpulse";
bit[16] c;
cal {
    port q0_mw;
    port q0_res;
    frame q0_01 = newframe(q0_mw, 4.801e9, 0.0);
    frame q0_ro = newframe(q0_res, 6.4995e9, 0.0);
    @rfqontrol.clock q0.ro
    frame q0_acquire = newframe(q0_res, 6.4995e9, 0.0);
}
cal {
    for int i in [0:15] {
        delay[300us] q0_01, q0_ro, q0_acquire;
        barrier q0_01, q0_ro, q0_acquire;
        play(q0_01, constant(0.25, 40ns));
        delay[100ns * i + 4ns] q0_01;
        play(q0_01, constant(0.25, 40ns));
        barrier q0_01, q0_ro, q0_acquire;
        play(q0_ro, constant(0.05, 1200ns));
        delay[100ns] q0_acquire;
        c[i] = capture_v1(q0_acquire, 1us);
    }
}
