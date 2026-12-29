// This code is part of qrace.
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

use super::generate;
use super::types::get_local_name;
use crate::abi::Abi;
use crate::languages::tests::{get_abi_with_required_scale, get_small_abi};

/// The text of one generated file.
fn get_text(abi: &Abi, name: &str) -> String {
    let files = generate(abi).unwrap();
    let file = files.iter().find(|file| file.path == name);
    file.unwrap_or_else(|| panic!("no {name}")).text.clone()
}

#[test]
fn every_file_starts_with_the_header_and_is_marked_as_generated() {
    let abi = get_small_abi();
    assert!(get_text(&abi, "abc_layer.c").starts_with("// Part of abc.\n//\n"));
    assert!(get_text(&abi, "abc_layer.R").starts_with("# Part of abc.\n#\n"));
    for file in generate(&abi).unwrap() {
        assert!(file.text.contains("by qrace-control-bindgen. Do not edit."));
        assert!(!file.text.contains("__"), "{}", file.path);
    }
}

#[test]
fn a_failure_is_made_by_the_function_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    assert!(
        get_text(&abi, "abc_layer.R")
            .contains("class = c(\"abc_failure\", \"error\", \"condition\")")
    );

    abi.error_classes.r = Some("abc_error".to_owned());

    assert!(get_text(&abi, "abc_layer.R").contains(
        "stop(abc_error(result$status, result$message, result$line, result$column, result$detail))"
    ));
}

#[test]
fn a_failure_is_copied_before_r_is_called() {
    let code = get_text(&get_small_abi(), "abc_layer.c");

    let copied = code.find("char *message = copy_text(abc_last_error_message());");
    let made = code.find("SEXP failure = PROTECT(");
    assert!(copied.unwrap() < made.unwrap());
}

#[test]
fn what_the_library_gives_away_has_an_owner_before_the_call() {
    let code = get_text(&get_small_abi(), "abc_layer.c");

    let owned =
        code.find("SEXP drawing_owner = PROTECT(make_owner(\"AbcDrawing\", free_AbcDrawing));");
    let called = code.find("AbcStatus status = abc_drawing_new(");
    assert!(owned.unwrap() < called.unwrap());
    assert!(code.contains("SEXP svg_owner = PROTECT(make_owner(\"text\", free_text));"));
    assert!(code.contains("free_text(svg_owner);"));
}

#[test]
fn a_function_checks_what_it_gets_and_returns_its_result() {
    let abi = get_small_abi();
    let code = get_text(&abi, "abc_layer.c");
    let script = get_text(&abi, "abc_layer.R");

    assert!(code.contains(
        "static SEXP C_abc_drawing_new(SEXP name_value, SEXP lines_value, SEXP scale_value) {"
    ));
    assert!(code.contains("line_count_native = (size_t)Rf_xlength(lines_value);"));
    assert!(code.contains("{\"C_abc_drawing_new\", (DL_FUNC)&C_abc_drawing_new, 3},"));
    assert!(script.contains(
        "abc_drawing_new <- function(name, lines, scale) {\n  abc_check(.Call(C_abc_drawing_new, name, lines, scale))\n}"
    ));
}

#[test]
fn several_results_are_a_named_list() {
    let code = get_text(&get_small_abi(), "abc_layer.c");

    assert!(code.contains("const char *names[] = {\"width\", \"height\", \"\"};"));
    assert!(code.contains("SET_VECTOR_ELT(result, 1, Rf_ScalarReal(height_native));"));
}

#[test]
fn a_struct_crosses_to_c_and_back() {
    let code = get_text(&get_small_abi(), "abc_layer.c");

    assert!(code.contains("native.points = read_AbcPoint_array(points_value, \"points\");"));
    assert!(code.contains("native.point_count = (size_t)Rf_xlength(points_value);"));
    assert!(code.contains("check_count(tags_value, 2, \"tags\");"));
    assert!(code.contains("make_AbcPoint_array(native->points, native->point_count)"));
    assert!(
        code.contains("native->weight == NULL ? R_NilValue : Rf_ScalarReal((*native->weight))")
    );
    assert!(code.contains("static const char *const choices[] = {\"red\", \"blue\"};"));
}

#[test]
fn an_array_that_is_null_is_empty() {
    let code = get_text(&get_small_abi(), "abc_layer.c");

    assert!(code.contains(
        "make_AbcPoint_array(const AbcPoint *values, size_t count) {\n    if (values == NULL) {\n        count = 0;"
    ));
}

#[test]
fn a_handle_can_be_freed_early() {
    let abi = get_small_abi();

    assert!(get_text(&abi, "abc_layer.R").contains(
        "abc_drawing_free <- function(handle) {\n  invisible(.Call(C_abc_drawing_free, handle))\n}"
    ));
    assert!(get_text(&abi, "abc_layer.c").contains("R_ClearExternalPtr(owner);"));
}

#[test]
fn a_name_that_r_keeps_is_escaped() {
    let mut abi = get_small_abi();
    let point = abi.structs.iter_mut().find(|item| item.name == "AbcPoint");
    point.unwrap().fields[0].name = "repeat".to_owned();
    assert!(get_text(&abi, "abc_layer.R").contains("list(`repeat` = repeat_, "));

    assert_eq!(get_local_name("repeat"), "repeat_");
    assert_eq!(get_local_name("function"), "function_");
    assert_eq!(get_local_name("register_"), "register");
}

#[test]
fn a_pointer_that_must_be_given_is_passed_as_one_that_may_be_left_out() {
    let required = generate(&get_abi_with_required_scale()).unwrap();
    let optional = generate(&get_small_abi()).unwrap();

    // R has no type to say it with, and the library refuses what is left out.
    assert_eq!(required, optional);
}
