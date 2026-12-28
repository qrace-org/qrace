//// no_semicolon
x q
//// two_semicolons
x q;;
//// a_gate_on_a_number
x 1;
//// an_unclosed_scope
{ x q;
//// a_stray_closing_brace
x q; }
//// an_unclosed_parenthesis
a = (b + c;
//// an_operator_without_a_right_side
a = b + ;
//// two_operators
a = b * / c;
//// an_unknown_character
a = b ? c;
//// a_string_that_is_not_bits
a = "abc";
//// an_empty_string_of_bits
a = "";
//// an_unterminated_comment
x q; /* no end
//// version_2
OPENQASM 2.0;
qreg q[1];
//// version_3_2
OPENQASM 3.2;
//// version_with_three_parts
OPENQASM 3.1.2;
//// version_without_a_semicolon
OPENQASM 3
x q;
//// version_after_a_statement
x q;
OPENQASM 3;
//// version_that_is_not_a_number
OPENQASM three;
//// an_empty_include
include "";
//// an_include_without_quotes
include stdgates;
//// an_include_over_two_lines
include "std
gates.inc";
//// an_include_in_a_block
if (a) { include "a.inc"; }
//// an_empty_pragma
pragma
x q;
//// a_pragma_in_a_block
if (a) { pragma here
}
//// a_pragma_in_a_gate
gate g q { pragma here
}
//// an_annotation_without_a_statement
@alone
//// an_annotation_before_a_scope
@a
{ x q; }
//// an_annotation_before_a_pragma
@a
pragma b
//// a_modifier_without_a_space
inv @x q;
//// a_modifier_without_at
inv x q;
//// pow_without_an_argument
pow @ x q;
//// inv_with_an_argument
inv(1) @ x q;
//// gphase_without_an_argument
gphase q;
//// gphase_with_two_arguments
gphase(1, 2);
//// gphase_with_a_duration
gphase[10ns](1) q;
//// a_modified_call_that_measures
inv @ mz q -> c;
//// a_timed_call_that_measures
mz[10ns] q -> c;
//// measure_without_a_qubit
measure;
//// measure_two_qubits
measure a, b;
//// measure_into_a_number
measure q -> 1;
//// measure_in_a_gate
gate g q { measure q; }
//// measure_assigned_in_a_gate
gate g q { c = measure q; }
//// a_call_that_measures_in_a_gate
gate g q { mz q -> c; }
//// reset_in_a_gate
gate g q { reset q; }
//// reset_without_a_qubit
reset;
//// reset_two_qubits
reset a, b;
//// an_assignment_in_a_gate
gate g q { a = 1; }
//// a_declaration_in_a_gate
gate g q { int a; }
//// a_gate_in_a_block
if (a) { gate g q { } }
//// a_gate_in_a_gate
gate g q { gate h r { } }
//// a_gate_without_qubits_defined
gate g { }
//// a_gate_without_a_body
gate g q;
//// a_gate_with_a_typed_parameter
gate g(int a) q { }
//// a_subroutine_in_a_block
while (a) { def f() { } }
//// a_subroutine_without_parentheses
def f { }
//// a_subroutine_with_an_untyped_argument
def f(a) { }
//// a_subroutine_returning_an_array
def f() -> array[int, 2] { }
//// return_outside_a_subroutine
return 1;
//// return_in_a_gate
gate g q { return; }
//// break_outside_a_loop
break;
//// continue_outside_a_loop
if (a) { continue; }
//// break_in_a_subroutine_called_from_a_loop
def f() { break; }
//// an_extern_in_a_block
{ if (a) { extern f(); } }
//// an_extern_with_named_arguments
extern f(int a);
//// qubits_in_a_block
if (a) { qubit q; }
//// qubits_in_a_subroutine
def f() { qubit q; }
//// a_qreg_in_a_loop
for int i in [0:1] { qreg q[2]; }
//// input_in_a_block
if (a) { input int b; }
//// output_in_a_subroutine
def f() { output int b; }
//// an_array_in_a_block
if (a) { array[int, 2] b; }
//// an_array_in_a_subroutine
def f() { array[int, 2] b; }
//// an_array_of_stretches
array[stretch, 2] a;
//// an_array_of_arrays
array[array[int, 2], 2] a;
//// an_array_with_a_negative_size
array[int, -1] a;
//// an_array_without_a_size
array[int] a;
//// an_int_of_no_bits
int[0] a;
//// an_int_of_negative_bits
int[-8] a;
//// a_uint_of_no_bits
uint[0] a;
//// an_angle_of_no_bits
angle[0] a;
//// a_qreg_of_no_qubits
qreg q[0];
//// a_creg_of_negative_bits
creg c[-1];
//// a_complex_of_ints
complex[int] a;
//// a_complex_of_complex
complex[complex[float]] a;
//// a_bool_with_a_size
bool[2] a;
//// a_constant_without_a_value
const int a;
//// a_constant_array
const array[int, 2] a = {1, 2};
//// an_input_with_a_value
input int a = 1;
//// a_declaration_without_a_name
int = 1;
//// a_keyword_as_a_name
int measure = 1;
//// im_as_a_name
int im = 1;
//// sizeof_without_arguments
a = sizeof();
//// sizeof_with_three_arguments
a = sizeof(b, 1, 2);
//// a_cast_without_a_value
a = int();
//// a_range_with_four_parts
a[0:1:2:3];
//// an_empty_index
a[];
//// an_empty_set
a[{}];
//// a_set_and_an_index
a[{0}, 1];
//// a_range_as_a_value
a = 0:1;
//// an_array_literal_as_an_operand
a = {1, 2} + 1;
//// an_array_literal_assigned
a = {1, 2};
//// a_concatenation_outside_an_alias
a = b ++ c;
//// an_alias_without_a_value
let a;
//// a_for_without_a_type
for i in [0:1] x q;
//// a_for_over_an_empty_set
for int i in {} x q;
//// a_for_over_an_empty_range
for int i in [] x q;
//// a_while_without_parentheses
while a { }
//// an_if_without_a_body
if (a)
//// an_else_alone
else x q;
//// a_case_after_the_default
switch (a) { default { } case 1 { } }
//// two_defaults
switch (a) { default { } default { } }
//// a_case_without_values
switch (a) { case { } }
//// a_case_without_braces
switch (a) { case 1 x q; }
//// a_switch_with_a_statement
switch (a) { x q; }
//// a_box_without_braces
box x q;
//// a_delay_without_a_duration
delay q;
//// a_durationof_without_braces
a = durationof(x q;);
//// a_cal_without_braces
cal x;
//// an_unclosed_cal
cal { a { b }
//// a_defcal_without_qubits
defcal x { }
//// a_defcal_without_a_body
defcal x $0;
//// a_defcal_with_a_duration_argument
defcal x(10ns) $0 { }
//// a_defcal_on_an_indexed_qubit
defcal x q[0] { }
//// a_defcalgrammar_in_a_block
if (a) { defcalgrammar "openpulse"; }
//// a_hardware_qubit_without_a_number
x $q;
//// a_number_with_two_underscores
a = 1__0;
//// a_number_ending_in_an_underscore
a = 1_;
//// an_exponent_without_digits
a = 1e;
//// a_unit_glued_to_a_name
delay[2 sx] q;
//// a_dot_between_names
a = b.c;
//// a_compound_tilde
a ~= 1;
//// an_assignment_to_a_call
f(1) = 2;
//// an_assignment_to_a_number
1 = a;
//// a_statement_after_a_modifier
ctrl @ if (a) x q;
//// a_call_on_a_call
a = f(1)(2);
//// a_duration_before_the_arguments
rx[10ns](pi) q;
//// a_defcal_of_a_timed_delay
defcal delay[d] $0 { }
//// keywords_as_gates
measure(1) q;
//// a_type_alone
int;
//// void_as_a_type
void a;
//// a_question_in_a_comment_is_fine_but_not_after
x q; // ?
?
//// an_extern_port
cal { extern port d0; }
//// a_variable_named_frame_in_a_cal
cal { int frame = 1; }
//// an_assignment_to_frame
cal { frame = 1; }
//// an_argument_named_frame
cal { play(frame, 1); }
//// a_return_in_a_cal
cal { return; }
//// a_continue_in_a_cal
cal { continue; }
//// a_break_in_a_defcal
defcal x $0 { break; }
//// a_frame_with_a_size
cal { frame[2] f; }
//// an_array_of_frames
cal { array[frame, 2] f; }
//// a_sizeof_a_type
cal { sizeof(frame); }
//// an_attribute_of_a_frame
cal { f.phase = 1; }
//// a_call_without_a_semicolon
cal { play(f, w) }
//// a_pragma_in_a_block_of_a_cal
cal { if (x) { pragma y
 } }
//// a_cal_in_a_block_of_a_cal
cal { a; if (x) { cal { } } c; }
//// words_in_a_cal
cal { anything { nested { deep } } goes ; here }
//// a_gate_definition_in_a_block_of_a_cal
cal { if (x) { gate g q { } } }
//// an_unclosed_block_in_a_defcal
defcal x $0 { if (x) { a; }
//// a_closing_brace_in_a_comment_of_a_cal
cal {
    // a comment with a } brace
    port p;
}
//// an_empty_list_in_a_cal
cal { waveform w = {}; }
//// an_empty_list_in_a_list_in_a_defcal
defcal x $0 { waveform w = {{}}; }
