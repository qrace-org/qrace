//// an_empty_program
//// only_a_comment
// nothing here
//// only_blank_lines


//// a_creg_argument_with_a_size
def f(creg c[2]) { }
//// a_creg_argument_of_a_defcal
defcal f(creg c[2]) $0 { }
//// an_assignment_in_a_cal
cal { b = 1; }
//// a_compound_assignment_in_a_cal
cal { b += 1; }
//// an_assignment_to_an_element_in_a_cal
cal { b[0] = 1; }
//// an_assignment_of_a_frame_in_a_defcal
defcal x $0 { f = newframe(p, 5e9, 0.0); }
