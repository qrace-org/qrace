// This code is part of rfqontrol.
//
// (C) Copyright Chalmers Next Labs 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

use super::generate;
use super::types::{get_function_name, get_local_name, get_type_name, get_variant_name};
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
    for file in generate(&get_small_abi()).unwrap() {
        assert!(
            file.text.starts_with("// Part of abc.\n//\n"),
            "{}",
            file.path
        );
        assert!(file.text.contains("by rfqontrol-bindgen. Do not edit."));
        assert!(file.text.contains("namespace abc::generated {"));
    }
}

#[test]
fn a_failure_is_thrown_as_the_class_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "api.hpp").contains("throw Error("));

    abi.error_classes.cpp = Some("abc/error.hpp#abc::Error".to_owned());

    let functions = get_text(&abi, "api.hpp");
    assert!(functions.contains("#include <abc/error.hpp>"));
    assert!(functions.contains("throw ::abc::Error("));
    let files = generate(&abi).unwrap();
    assert!(files.iter().all(|file| file.path != "error.hpp"));
}

#[test]
fn a_handle_is_a_pointer_that_its_own_function_frees() {
    let handles = get_text(&get_small_abi(), "handles.hpp");

    assert!(handles.contains("::abc_drawing_free(pointer);"));
    assert!(handles.contains("using Drawing = std::unique_ptr<::AbcDrawing, FreeDrawing>;"));
}

#[test]
fn a_function_checks_its_status_and_returns_its_result() {
    let functions = get_text(&get_small_abi(), "api.hpp");

    assert!(functions.contains(
        "inline Drawing drawing_new(\n    const std::optional<std::string>& name,\n    \
         const std::vector<Line>& lines,\n    const std::optional<double>& scale\n) {"
    ));
    assert!(functions.contains(
        "const std::size_t line_count_native = get_length(\"line_count\", {lines.size()});"
    ));
    assert!(functions.contains(
        "check(::abc_drawing_new(name_native, lines_native, line_count_native, scale_native, \
         &drawing_native));"
    ));
    assert!(functions.contains("return Drawing(drawing_native);"));
}

#[test]
fn several_results_are_returned_in_a_struct() {
    let functions = get_text(&get_small_abi(), "api.hpp");

    assert!(functions.contains("struct DrawingGetSizeResult {"));
    assert!(functions.contains("inline DrawingGetSizeResult drawing_get_size("));
    assert!(
        functions
            .contains("{from_native<double>(width_native), from_native<double>(height_native)};")
    );
}

#[test]
fn a_text_given_away_is_read_and_freed() {
    let functions = get_text(&get_small_abi(), "api.hpp");

    assert!(functions.contains("return take_text(svg_native);"));
    assert!(functions.contains("owner(text, ::abc_free_string);"));
}

#[test]
fn a_struct_crosses_to_c_and_back() {
    let structs = get_text(&get_small_abi(), "structs.hpp");

    assert!(structs.contains("std::vector<Point> points{};"));
    assert!(structs.contains("std::array<std::uint8_t, 2> tags{};"));
    assert!(structs.contains("native.points = copy_array(value.points, arena);"));
    assert!(structs.contains("copy_in_place(value.tags, native.tags, arena);"));
    assert!(
        structs.contains("value.points = read_array<Point>(native.points, native.point_count);")
    );
}

#[test]
fn a_struct_comes_after_those_it_is_made_of() {
    let structs = get_text(&get_small_abi(), "structs.hpp");

    let point = structs.find("struct Point {").unwrap();
    let line = structs.find("struct Line {").unwrap();
    assert!(point < line);
}

#[test]
fn a_value_no_enum_has_is_refused() {
    let enums = get_text(&get_small_abi(), "enums.hpp");

    assert!(enums.contains("enum class Color {"));
    assert!(enums.contains("case Color::red:\n            return ::ABC_COLOR_RED;"));
    assert!(enums.contains("throw std::invalid_argument(\"no value of Color is \""));
}

#[test]
fn a_name_that_is_taken_is_escaped() {
    let abi = get_small_abi();

    assert_eq!(get_function_name(&abi, "abc_new"), "new_");
    assert_eq!(get_function_name(&abi, "abc_check"), "check_");
    assert_eq!(get_local_name("register"), "register_");
    assert_eq!(get_variant_name(&["float".to_owned()]), "float_");
    assert_eq!(get_type_name(&abi, "AbcLine"), "Line");
    assert_eq!(get_type_name(&abi, "AbcError"), "Error_");
    assert_eq!(get_type_name(&abi, "Other"), "Other");
}

#[test]
fn a_pointer_that_must_be_given_is_the_value_itself() {
    let abi = get_abi_with_required_scale();
    let api = get_text(&abi, "api.hpp");

    assert!(api.contains("    const double& scale\n"));
    assert!(api.contains("copy_optional(std::make_optional(scale), arena);"));
}
