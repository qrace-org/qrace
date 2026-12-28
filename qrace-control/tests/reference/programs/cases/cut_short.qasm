//// a_block_on_its_own
cal { a; { b; } c; }
//// a_gate_definition
cal { a; gate g q { } c; }
//// a_measurement_with_an_arrow
cal { a; measure $0 -> c; c; }
//// a_measurement_alone
defcal x $0 { a; measure $0; c; }
//// a_creg
cal { a; creg c[2]; d; }
//// a_qreg
cal { a; qreg q[2]; d; }
//// a_defcalgrammar
cal { a; defcalgrammar "openpulse"; c; }
//// a_cal_in_a_cal
cal { a; cal { } c; }
//// a_defcal_in_a_cal
cal { a; defcal x $0 { } c; }
//// a_cal_in_a_defcal
defcal x $0 { cal { } }
//// a_version
cal { a; OPENQASM 3; c; }
