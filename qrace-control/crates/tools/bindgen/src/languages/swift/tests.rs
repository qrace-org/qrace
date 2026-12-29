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
use super::types::{get_function_name, get_local_name, get_type_name, get_variant_name};
use crate::abi::{Abi, ValueType};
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
        assert!(file.text.contains("by qrace-control-bindgen. Do not edit."));
        assert!(!file.text.contains("__"), "{}", file.path);
        assert!(!file.text.contains("public"), "{}", file.path);
    }
}

#[test]
fn a_failure_is_made_by_the_type_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "AbcApi.swift").contains("throw Failure.make("));

    abi.error_classes.swift = Some("AbcFailure".to_owned());

    assert!(get_text(&abi, "AbcApi.swift").contains("throw AbcFailure.make("));
    assert!(get_text(&abi, "AbcRuntime.swift").contains("throw AbcFailure.makeInvalidArgument("));
    let files = generate(&abi).unwrap();
    assert!(files.iter().all(|file| file.path != "AbcFailure.swift"));
}

#[test]
fn a_handle_is_a_class_that_frees_it() {
    let handles = get_text(&get_small_abi(), "AbcHandles.swift");

    assert!(handles.contains("final class Drawing {"));
    assert!(handles.contains("abc_drawing_free(pointer)"));
}

#[test]
fn a_function_checks_its_status_and_returns_its_result() {
    let functions = get_text(&get_small_abi(), "AbcApi.swift");

    assert!(functions.contains(
        "static func drawingNew(name: String?, lines: [Line], scale: Double?) throws -> Drawing {"
    ));
    assert!(
        functions.contains("let lineCountNative = try getLength(\"line_count\", [lines.count])")
    );
    assert!(functions.contains(
        "try check(abc_drawing_new(nameNative, linesNative, lineCountNative, scaleNative, \
         &drawingNative))"
    ));
    assert!(functions.contains("return Drawing(drawingNative)"));
}

#[test]
fn a_handle_is_kept_until_the_call_has_returned() {
    let functions = get_text(&get_small_abi(), "AbcApi.swift");

    let kept = functions.find("defer { withExtendedLifetime(drawing) {} }");
    let called = functions.find("abc_drawing_get_line(");
    assert!(kept.unwrap() < called.unwrap());
}

#[test]
fn several_results_are_returned_in_a_tuple() {
    let functions = get_text(&get_small_abi(), "AbcApi.swift");

    assert!(functions.contains(
        "static func drawingGetSize(drawing: Drawing?) throws -> (width: Double, height: Double) {"
    ));
    assert!(functions.contains("return (widthNative, heightNative)"));
}

#[test]
fn a_text_given_away_is_read_and_freed() {
    let functions = get_text(&get_small_abi(), "AbcApi.swift");

    assert!(functions.contains("return takeText(svgNative)"));
    assert!(functions.contains("defer { abc_free_string(text) }"));
}

#[test]
fn a_struct_crosses_to_c_and_back() {
    let structs = get_text(&get_small_abi(), "AbcStructs.swift");

    assert!(structs.contains("var points: [Point] = []"));
    assert!(structs.contains("var color: Color = .red"));
    assert!(structs.contains("var tags: [UInt8] = Array(repeating: 0, count: 2)"));
    assert!(
        structs.contains(
            "native.points = arena.copyArray(try points.map { try $0.makeNative(arena) })"
        )
    );
    assert!(structs.contains("try copyInPlace(tags, to: &native.tags, isWhole: true)"));
    assert!(structs.contains(
        "value.points = readArray(native.points, native.point_count).map { Point.read($0) }"
    ));
    assert!(structs.contains("value.weight = native.weight.map { $0.pointee }"));
}

#[test]
fn a_type_of_c_is_told_from_one_of_the_layer_by_its_module() {
    let enums = get_text(&get_small_abi(), "AbcEnums.swift");

    assert!(enums.contains("static func read(_ native: CAbc.AbcColor) -> Color {"));
    assert!(enums.contains("static func read(_ native: Int32) -> Status {"));
}

#[test]
fn a_name_that_is_taken_is_escaped() {
    let abi = get_small_abi();

    assert_eq!(get_function_name(&abi, "abc_get_line"), "getLine");
    assert_eq!(get_function_name(&abi, "abc_check"), "check_");
    assert_eq!(get_local_name("repeat"), "repeat_");
    assert_eq!(get_variant_name(&["default".to_owned()]), "default_");
    assert_eq!(get_type_name(&abi, "AbcLine"), "Line");
    assert_eq!(get_type_name(&abi, "AbcError"), "Error_");
    assert_eq!(get_type_name(&abi, "Other"), "Other");
}

#[test]
fn an_array_that_c_gives_has_the_type_of_c() {
    let mut abi = get_small_abi();
    let get_weights = (abi.functions.iter_mut())
        .find(|function| function.name == "abc_drawing_get_weights")
        .unwrap();
    get_weights.parameters[1].value = ValueType::Struct("AbcPoint".to_owned());

    let functions = get_text(&abi, "AbcApi.swift");

    assert!(functions.contains("var weightsNative: UnsafePointer<CAbc.AbcPoint>?"));
    assert!(functions.contains("throws -> [Point] {"));
}

#[test]
fn a_pointer_that_must_be_given_is_the_value_itself() {
    let abi = get_abi_with_required_scale();
    let api = get_text(&abi, "AbcApi.swift");

    assert!(api.contains("lines: [Line], scale: Double) throws -> Drawing"));
    assert!(api.contains("arena.copyOptional(Optional(scale))"));
}
