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
use super::types::{get_local_name, get_type_name};
use crate::abi::{Abi, Parameter, Pass, ValueType};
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
        assert!(!file.text.contains("__"), "{}", file.path);
    }
}

#[test]
fn a_failure_is_that_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    assert!(
        get_text(&abi, "failure.dart").contains("final class AbcException implements Exception {")
    );
    assert!(get_text(&abi, "api.dart").contains("import 'failure.dart' show AbcException;"));

    abi.error_classes.dart = Some("../../errors.dart#makeError".to_owned());

    let api = get_text(&abi, "api.dart");
    assert!(api.contains("import '../../errors.dart' show makeError;"));
    assert!(api.contains("throw makeError("));
    assert!(
        generate(&abi)
            .unwrap()
            .iter()
            .all(|file| file.path != "failure.dart")
    );
}

#[test]
fn a_long_function_runs_apart_and_a_short_one_here() {
    let api = get_text(&get_small_abi(), "api.dart");

    assert!(api.contains("Future<String?> drawingRender(Drawing? drawing, bool isDark) async {"));
    assert!(api.contains(
        "return await runApart([drawing], () => _drawingRender(drawingAddress, isDark));"
    ));
    assert!(api.contains("Line drawingGetLine(Drawing? drawing, int index_) {"));
    assert!(
        api.contains("return runNow([drawing], () => _drawingGetLine(drawingAddress, index_));")
    );
}

#[test]
fn a_handle_crosses_to_an_isolate_as_its_address() {
    let api = get_text(&get_small_abi(), "api.dart");

    assert!(api.contains("return Drawing(runNow([], () => _drawingNew(name, lines, scale)));"));
    assert!(api.contains("int _drawingNew(String? name, List<Line> lines, double? scale) {"));
    assert!(api.contains("return drawingNative.value.address;"));
}

#[test]
fn a_handle_among_several_results_is_refused() {
    let mut abi = get_small_abi();
    let function = (abi.functions.iter_mut()).find(|item| item.name == "abc_drawing_get_size");
    function.unwrap().parameters.push(Parameter {
        name: "copy".to_owned(),
        value: ValueType::Handle("AbcDrawing".to_owned()),
        pass: Pass::Out,
    });

    let error = generate(&abi).unwrap_err();

    assert!(
        error
            .message
            .contains("abc_drawing_get_size: a handle among several results")
    );
}

#[test]
fn a_handle_says_whether_several_threads_may_read_it() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "handles.dart").contains("native.drawingFree, isShared: false);"));

    abi.handles[0].is_shared = true;

    assert!(get_text(&abi, "handles.dart").contains("native.drawingFree, isShared: true);"));
}

#[test]
fn a_struct_crosses_to_c_and_back() {
    let abi = get_small_abi();
    let structs = get_text(&abi, "structs.dart");
    let native = get_text(&abi, "native.dart");

    assert!(structs.contains("target.points = Point.copyAll(this.points, arena);"));
    assert!(
        structs.contains("target.pointCount = getLength('point_count', [this.points.length]);")
    );
    assert!(structs.contains("checkFits(this.tags.length, 2, 'tags', isWhole: true);"));
    assert!(structs.contains("weight: source.weight == nullptr ? null : source.weight[0],"));
    assert!(native.contains("  @Array(2)\n  external Array<Uint8> tags;"));
    assert!(native.contains("  @Int32()\n  external int color;"));
}

#[test]
fn several_results_are_a_record() {
    let api = get_text(&get_small_abi(), "api.dart");

    assert!(api.contains("({double width, double height}) drawingGetSize(Drawing? drawing) {"));
    assert!(api.contains("return (width: widthNative.value, height: heightNative.value);"));
}

#[test]
fn a_name_that_is_taken_is_escaped() {
    let abi = get_small_abi();

    assert_eq!(get_local_name("default"), "default_");
    assert_eq!(get_local_name("rel_time"), "relTime");
    assert_eq!(get_type_name(&abi, "AbcSize"), "Size_");
    assert_eq!(get_type_name(&abi, "AbcLine"), "Line");
}

#[test]
fn enums_are_imported_only_for_a_struct_that_has_one() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "structs.dart").contains("import 'enums.dart';"));

    for item in &mut abi.structs {
        item.fields
            .retain(|field| !matches!(field.value, ValueType::Enum(_)));
    }

    assert!(!get_text(&abi, "structs.dart").contains("import 'enums.dart';"));
}

#[test]
fn a_pointer_that_must_be_given_is_the_value_itself() {
    let abi = get_abi_with_required_scale();
    let api = get_text(&abi, "api.dart");

    assert!(api.contains("Drawing drawingNew(String? name, List<Line> lines, double scale) {"));
    assert!(api.contains("arena.copyDoubles([scale]);"));
}
