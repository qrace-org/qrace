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
use super::types::{get_function_name, get_local_name, get_to_native, get_type_name};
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
            file.text.starts_with("# Part of abc.\n#\n"),
            "{}",
            file.path
        );
        assert!(file.text.contains("by qrace-control-bindgen. Do not edit."));
        assert!(!file.text.contains("__STATUS__"), "{}", file.path);
        assert!(!file.text.ends_with("\n\n"), "{}", file.path);
    }
}

#[test]
fn a_failure_is_that_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "failure.py").contains("def __init__(self, status: Status,"));
    assert!(get_text(&abi, "api.py").contains("from .failure import Failure\n"));

    abi.error_classes.python = Some("..errors#make_error".to_owned());

    let api = get_text(&abi, "api.py");
    assert!(api.contains("from ..errors import make_error\n"));
    assert!(api.contains("        raise make_error(\n            Status(status),"));
    let files = generate(&abi).unwrap();
    assert!(files.iter().all(|file| file.path != "failure.py"));
}

#[test]
fn a_function_makes_its_call_with_the_handles_it_takes() {
    let api = get_text(&get_small_abi(), "api.py");

    assert!(api.contains(
        "def drawing_get_line(drawing: Drawing | None, index: int) -> Line:\n    \
         with runtime.use_handles((drawing, Drawing)) as (drawing_native,):\n"
    ));
    assert!(api.contains(
        "        check(native.abc_drawing_get_line(drawing_native, index_native, ctypes.byref(line_native)))\n"
    ));
    assert!(api.contains("        return structs.read_line(line_native)\n"));
}

#[test]
fn a_value_that_may_be_left_out_is_a_list_of_one_or_none() {
    let api = get_text(&get_small_abi(), "api.py");

    assert!(api.contains("scale: float | None) -> Drawing:"));
    assert!(
        api.contains("for value in runtime.check_array(runtime.list_optional(scale), \"scale\")]")
    );
}

#[test]
fn a_text_the_library_gives_away_is_freed() {
    let api = get_text(&get_small_abi(), "api.py");

    assert!(api.contains("svg_native = ctypes.c_void_p()"));
    assert!(api.contains("return take_text(svg_native.value)"));
    assert!(api.contains("    finally:\n        native.abc_free_string(address)\n"));
}

#[test]
fn several_results_are_a_record() {
    let api = get_text(&get_small_abi(), "api.py");

    assert!(api.contains("class DrawingGetSizeResult(NamedTuple):"));
    assert!(api.contains("    width: float\n    height: float\n"));
    assert!(api.contains("-> DrawingGetSizeResult:"));
    assert!(api.contains("width=width_native.value,"));
}

#[test]
fn a_result_does_not_take_the_name_of_a_method_of_a_tuple() {
    let mut abi = get_small_abi();
    let function = (abi.functions.iter_mut()).find(|item| item.name == "abc_drawing_get_size");
    let width = (function.unwrap().parameters.iter_mut()).find(|item| item.name == "width");
    width.unwrap().name = "count".to_owned();

    let api = get_text(&abi, "api.py");

    assert!(api.contains("    count_: float\n    height: float\n"));
    assert!(api.contains("count_=count_native.value,"));
}

#[test]
fn a_record_does_not_take_the_name_of_a_class_of_the_abi() {
    let mut abi = get_small_abi();
    abi.enums[0].name = "AbcDrawingGetSizeResult".to_owned();

    let error = generate(&abi).unwrap_err();

    assert!(error.message.contains("`abc_drawing_get_size`"), "{error}");
}

#[test]
fn many_numbers_are_an_array_and_no_list() {
    let api = get_text(&get_small_abi(), "api.py");

    assert!(
        api.contains("def drawing_get_weights(drawing: Drawing | None) -> array.array[float]:")
    );
    assert!(api.contains("runtime.read_numbers(weights_native, weight_count_native.value)"));
}

#[test]
fn a_handle_says_whether_several_threads_may_read_it() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "handles.py").contains("IS_SHARED = False"));

    abi.handles[0].is_shared = true;

    assert!(get_text(&abi, "handles.py").contains("IS_SHARED = True"));
}

#[test]
fn a_struct_crosses_to_c_and_back() {
    let structs = get_text(&get_small_abi(), "structs.py");

    assert!(structs.contains("    color: Color = Color.RED\n"));
    assert!(structs.contains(
        "points=runtime.copy_array(native.AbcPoint, [pack_point(value) for value in \
         runtime.check_array(item.points, \"points\")]),"
    ));
    assert!(structs.contains("point_count=runtime.get_length(\"point_count\", item.points),"));
    assert!(structs.contains("runtime.copy_in_place(ctypes.c_uint8, 2, "));
    assert!(
        structs.contains("points=runtime.read_array(item.points, item.point_count, read_point),")
    );
    assert!(structs.contains("weight=runtime.read_optional(item.weight),"));
    assert!(structs.contains("tags=runtime.read_array(item.tags, 2),"));
}

#[test]
fn a_struct_of_c_is_written_after_those_in_it() {
    let mut abi = get_small_abi();
    let point = abi.structs.iter_mut().find(|item| item.name == "AbcPoint");
    point.unwrap().name = "AbcSpot".to_owned();
    let line = abi.structs.iter_mut().find(|item| item.name == "AbcLine");
    line.unwrap().fields[0].value = ValueType::Struct("AbcSpot".to_owned());

    let native = get_text(&abi, "native.py");

    let spot = native.find("class AbcSpot(ctypes.Structure):").unwrap();
    assert!(spot < native.find("class AbcLine(ctypes.Structure):").unwrap());
}

#[test]
fn docs_cannot_end_the_docstring_they_are_in() {
    let mut abi = get_small_abi();
    abi.handles[0].docs = "A \\ and a \"text\"".to_owned();

    let handles = get_text(&abi, "handles.py");

    assert!(handles.contains(r#"    """A \\ and a \"text\"""""#));
}

#[test]
fn a_value_is_checked_before_c_reads_it() {
    let abi = get_small_abi();
    let convert = |value| get_to_native(&abi, &value, "given", "name", "");

    assert_eq!(
        convert(ValueType::Bool),
        "runtime.check_flag(given, \"name\")"
    );
    assert_eq!(
        convert(ValueType::U8),
        "runtime.check_integer(given, 0, 0xFF, \"name\")"
    );
}

#[test]
fn a_name_that_is_taken_is_escaped() {
    let abi = get_small_abi();

    assert_eq!(get_local_name("lambda"), "lambda_");
    assert_eq!(get_function_name(&abi, "abc_check"), "check_");
    assert_eq!(get_type_name(&abi, "AbcNativeHandle"), "NativeHandle_");
    assert_eq!(get_type_name(&abi, "AbcLine"), "Line");
}

#[test]
fn a_pointer_that_must_be_given_is_the_value_itself() {
    let abi = get_abi_with_required_scale();
    let api = get_text(&abi, "api.py");

    assert!(api.contains("lines: Sequence[Line], scale: float) -> Drawing:"));
    assert!(api.contains("runtime.check_array([scale], \"scale\")"));
}
