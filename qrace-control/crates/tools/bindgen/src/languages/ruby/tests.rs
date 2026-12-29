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
use super::types::{get_enum_name, get_function_name, get_local_name, get_type_name};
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
            file.text.starts_with("# Part of abc.\n#\n"),
            "{}",
            file.path
        );
        assert!(file.text.contains("by qrace-control-bindgen. Do not edit."));
        assert!(!file.text.contains("__LAYER__"), "{}", file.path);
        assert!(!file.text.contains("\n\nend\n"), "{}", file.path);
    }
}

#[test]
fn a_failure_is_that_of_the_wrapper_if_it_has_one() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "failure.rb").contains("class Failure < StandardError"));
    assert!(get_text(&abi, "api.rb").contains("raise Failure.new("));

    abi.error_classes.ruby = Some("Abc::Error".to_owned());

    assert!(get_text(&abi, "api.rb").contains("raise Abc::Error.new("));
    assert!(!get_text(&abi, "api.rb").contains("require_relative 'failure'"));
    assert!(
        generate(&abi)
            .unwrap()
            .iter()
            .all(|file| file.path != "failure.rb")
    );
}

#[test]
fn a_function_makes_its_call_with_the_handles_it_takes() {
    let api = get_text(&get_small_abi(), "api.rb");

    assert!(api.contains("def self.drawing_get_line(drawing, index)"));
    assert!(api.contains("call([check_handle(drawing, Drawing)]) do |arena|"));
    assert!(api.contains("check(Native::DRAWING_GET_LINE.call("));
}

#[test]
fn a_text_the_library_gives_away_is_freed() {
    let api = get_text(&get_small_abi(), "api.rb");

    assert!(api.contains("take_text(read_numbers("));
    assert!(api.contains("  ensure\n    Native::FREE_STRING.call(address)"));
}

#[test]
fn several_results_are_a_hash() {
    let api = get_text(&get_small_abi(), "api.rb");

    assert!(api.contains("width: read_numbers(width_native, 1, 8, 'd').first,"));
    assert!(api.contains("height: read_numbers(height_native, 1, 8, 'd').first,"));
}

#[test]
fn a_handle_says_whether_several_threads_may_read_it() {
    let mut abi = get_small_abi();
    assert!(get_text(&abi, "handles.rb").contains("IS_SHARED = false"));

    abi.handles[0].is_shared = true;

    assert!(get_text(&abi, "handles.rb").contains("IS_SHARED = true"));
}

#[test]
fn a_struct_crosses_to_c_and_back() {
    let structs = get_text(&get_small_abi(), "structs.rb");

    assert!(
        structs.contains(
            "arena.copy_structs((item.points || [])) { |value| pack_point(value, arena) },"
        )
    );
    assert!(structs.contains("get_length('point_count', item.points),"));
    assert!(structs.contains("pack_in_place(item.tags, 2, 'C', 'tags', is_whole: true)"));
    // points, point_count, color, tags, is_closed, and a byte that aligns the next
    assert!(structs.contains("].pack('JJla2Cx1')"));
    assert!(structs.contains("bytes.unpack('JJla2Cx1')"));
}

#[test]
fn structs_that_are_in_place_in_a_struct_cross_as_their_bytes() {
    let mut abi = get_small_abi();
    let line = abi.structs.iter_mut().find(|item| item.name == "AbcLine");
    let tags = (line.unwrap().fields.iter_mut()).find(|field| field.name == "tags");
    tags.unwrap().value = ValueType::Struct("AbcPoint".to_owned());

    let structs = get_text(&abi, "structs.rb");

    assert!(structs.contains(
        "pack_in_place(item.tags, 2, 'a24', 'tags', is_whole: true) { |value| pack_point(value, arena) }"
    ));
    assert!(structs.contains("tags.unpack('a24' * 2).map { |value| read_point(value) }"));
}

#[test]
fn a_struct_by_value_that_fiddle_could_not_pass_is_refused() {
    let mut abi = get_small_abi();
    let function = (abi.functions.iter_mut()).find(|item| item.name == "abc_drawing_get_size");
    function.unwrap().parameters.push(Parameter {
        name: "line".to_owned(),
        value: ValueType::Struct("AbcLine".to_owned()),
        pass: Pass::Value,
    });

    let error = generate(&abi).unwrap_err();

    assert!(
        error
            .message
            .contains("abc_drawing_get_size: a `AbcLine` passed by value")
    );
}

#[test]
fn doubles_of_all_structs_by_value_count_towards_the_registers() {
    let mut abi = get_small_abi();
    let point = abi.structs.iter_mut().find(|item| item.name == "AbcPoint");
    let fields = &mut point.unwrap().fields;
    fields.truncate(2);
    for field in fields {
        (field.pass, field.value) = (Pass::Value, ValueType::F64);
    }
    let point = ValueType::Struct("AbcPoint".to_owned());
    let function = (abi.functions.iter_mut()).find(|item| item.name == "abc_drawing_get_size");
    let parameters = &mut function.unwrap().parameters;
    for (index, value) in [vec![ValueType::F64; 5], vec![point; 2]]
        .concat()
        .into_iter()
        .enumerate()
    {
        parameters.push(Parameter {
            name: format!("value{index}"),
            value,
            pass: Pass::Value,
        });
    }

    let error = generate(&abi).unwrap_err();

    assert!(error.message.contains("a `AbcPoint` passed by value"));
}

#[test]
fn a_name_that_is_taken_is_escaped() {
    let abi = get_small_abi();

    assert_eq!(get_local_name("end"), "end_");
    assert_eq!(get_function_name(&abi, "abc_check"), "check_");
    assert_eq!(get_type_name(&abi, "AbcStruct"), "Struct_");
    assert_eq!(get_type_name(&abi, "AbcLine"), "Line");
    assert_eq!(get_enum_name(&abi, "AbcRunState"), "RUN_STATE");
}

#[test]
fn a_pointer_that_must_be_given_is_passed_as_one_that_may_be_left_out() {
    let required = generate(&get_abi_with_required_scale()).unwrap();
    let optional = generate(&get_small_abi()).unwrap();

    // Ruby has no type to say it with, and the library refuses what is left out.
    assert_eq!(required, optional);
}
