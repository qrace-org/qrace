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

//! Datasets read from and written to folders, and those refused.

use std::fs;
use std::path::Path;

use npyz::WriterBuilder;
use num_complex::Complex64;
use qrace_control::dataset::{self as dataset, Axis, Dataset, ErrorKind, Values, Variable};
use serde_json::json;

#[test]
fn a_dataset_numpy_wrote_is_read() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/written_by_numpy");

    let dataset = dataset::read(&folder).unwrap();

    assert_eq!(dataset.attributes["name"], json!("punchout"));
    assert_eq!(dataset.axes["frequency"].values, [1e9, 2e9]);
    assert_eq!(dataset.axes["frequency"].attributes["units"], json!("Hz"));
    let q0 = &dataset.variables["q0"];
    assert_eq!(q0.axes, ["amplitude", "frequency"]);
    let Values::Complex(values) = &q0.values else {
        panic!("q0 is complex");
    };
    for (index, value) in values.iter().enumerate() {
        let expected = Complex64::new(index as f64, index as f64 / 10.0);
        assert!(
            (value - expected).norm() < 1e-15,
            "{value} against {expected}"
        );
    }
    assert_eq!(
        dataset.variables["q1"].values,
        Values::Real(vec![0.0, 2.0, 4.0])
    );
}

#[test]
fn a_dataset_written_is_read_back_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let dataset = get_dataset();

    dataset::write(&dataset, &folder.path().join("run")).unwrap();

    assert_eq!(dataset::read(&folder.path().join("run")).unwrap(), dataset);
}

#[test]
fn a_dataset_written_to_one_file_is_read_back_the_same() {
    let folder = tempfile::tempdir().unwrap();
    let file = folder.path().join("run.npz");
    let dataset = get_dataset();

    dataset::write_npz(&dataset, &file).unwrap();

    assert_eq!(dataset::read_npz(&file).unwrap(), dataset);
    assert_eq!(
        dataset::from_npz(&fs::read(&file).unwrap()).unwrap(),
        dataset
    );
}

#[test]
fn a_variable_over_no_axis_holds_one_number() {
    let mut dataset = get_dataset();
    let mean = Variable {
        axes: Vec::new(),
        values: Values::Complex(vec![Complex64::new(0.5, -0.5)]),
        attributes: Default::default(),
    };
    dataset.variables.insert("mean".into(), mean);

    let bytes = dataset::to_npz(&dataset).unwrap();

    assert_eq!(dataset::from_npz(&bytes).unwrap(), dataset);
}

#[test]
fn a_file_that_is_no_dataset_is_invalid_input() {
    let whole = dataset::to_npz(&get_dataset()).unwrap();
    for bytes in [b"no archive".as_slice(), &whole[..whole.len() / 2], &[]] {
        let error = dataset::from_npz(bytes).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    }
}

#[test]
fn a_file_that_is_missing_is_an_io_error() {
    let error = dataset::read_npz(Path::new("nowhere.npz")).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Io);
    assert!(error.message.contains("nowhere.npz"), "{error}");
}

#[test]
fn a_folder_with_no_description_is_an_io_error() {
    let folder = tempfile::tempdir().unwrap();

    let error = dataset::read(folder.path()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::Io);
    assert!(error.message.contains("dataset.json"), "{}", error.message);
}

#[test]
fn a_description_with_an_unknown_field_is_invalid_input() {
    let folder = write_dataset();
    edit_description(folder.path(), |description| {
        description["units"] = json!("V")
    });

    let error = dataset::read(folder.path()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_variable_whose_axes_do_not_match_its_shape_is_invalid_input() {
    let folder = write_dataset();
    edit_description(folder.path(), |description| {
        description["variables"]["q0"]["axes"] = json!(["frequency", "amplitude"]);
    });

    let error = dataset::read(folder.path()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("shape"), "{}", error.message);
}

#[test]
fn a_variable_over_an_axis_that_is_missing_is_invalid_input() {
    let mut dataset = get_dataset();
    dataset.variables.get_mut("q0").unwrap().axes[1] = "flux".into();

    let error = dataset::check(&dataset).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("flux"), "{}", error.message);
}

#[test]
fn a_variable_with_too_few_values_is_not_written() {
    let folder = tempfile::tempdir().unwrap();
    let mut dataset = get_dataset();
    dataset.variables.get_mut("q1").unwrap().values = Values::Real(vec![1.0]);

    let error = dataset::write(&dataset, folder.path()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(fs::read_dir(folder.path()).unwrap().next().is_none());
}

#[test]
fn a_name_that_is_not_a_plain_file_name_is_refused() {
    for name in ["../q0", "a/b", "", ".hidden", "q 0"] {
        let mut dataset = get_dataset();
        let variable = dataset.variables.remove("q1").unwrap();
        dataset.variables.insert(name.into(), variable);

        let error = dataset::check(&dataset).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{name:?}");
    }
}

#[test]
fn a_name_of_both_an_axis_and_a_variable_is_refused() {
    let mut dataset = get_dataset();
    let variable = dataset.variables.remove("q1").unwrap();
    dataset.variables.insert("amplitude".into(), variable);

    let error = dataset::check(&dataset).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_complex_axis_is_invalid_input() {
    let folder = write_dataset();
    fs::copy(
        folder.path().join("q0.npy"),
        folder.path().join("amplitude.npy"),
    )
    .unwrap();

    let error = dataset::read(folder.path()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn a_file_of_other_numbers_than_float64_and_complex128_is_invalid_input() {
    let folder = write_dataset();
    let mut file = Vec::new();
    let mut writer = npyz::WriteOptions::new()
        .default_dtype()
        .shape(&[3])
        .writer(&mut file)
        .begin_nd()
        .unwrap();
    writer.extend([1_i32, 2, 3]).unwrap();
    writer.finish().unwrap();
    fs::write(folder.path().join("q1.npy"), file).unwrap();

    let error = dataset::read(folder.path()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("<i4"), "{}", error.message);
}

#[test]
fn an_axis_of_more_than_one_dimension_is_invalid_input() {
    let folder = write_dataset();
    let mut file = Vec::new();
    let mut writer = npyz::WriteOptions::new()
        .default_dtype()
        .shape(&[1, 2])
        .writer(&mut file)
        .begin_nd()
        .unwrap();
    writer.extend([1e9_f64, 2e9]).unwrap();
    writer.finish().unwrap();
    fs::write(folder.path().join("frequency.npy"), file).unwrap();

    let error = dataset::read(folder.path()).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("one dimension"), "{}", error.message);
}

#[test]
fn names_that_differ_only_in_case_are_refused() {
    let mut dataset = get_dataset();
    let variable = dataset.variables["q1"].clone();
    dataset.variables.insert("Q1".into(), variable);

    let error = dataset::check(&dataset).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

#[test]
fn the_axis_of_a_variable_over_a_missing_axis_is_invalid_input() {
    let mut dataset = get_dataset();
    dataset.axes.remove("amplitude");

    let error = dataset::get_axis(&dataset, &dataset.variables["q1"]).unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput);
}

fn get_dataset() -> Dataset {
    let mut dataset = Dataset::default();
    dataset.attributes.insert("name".into(), json!("punchout"));
    let amplitude = Axis {
        values: vec![0.1, 0.2, 0.3],
        ..Axis::default()
    };
    let frequency = Axis {
        values: vec![1e9, 2e9],
        attributes: [("units".to_string(), json!("Hz"))].into(),
    };
    dataset.axes.insert("amplitude".into(), amplitude);
    dataset.axes.insert("frequency".into(), frequency);
    let values = (0..6)
        .map(|index| Complex64::new(index as f64, -1.0))
        .collect();
    let q0 = Variable {
        axes: vec!["amplitude".into(), "frequency".into()],
        values: Values::Complex(values),
        attributes: [("qubit".to_string(), json!("q0"))].into(),
    };
    let q1 = Variable {
        axes: vec!["amplitude".into()],
        values: Values::Real(vec![0.5, 0.25, -1.0]),
        attributes: Default::default(),
    };
    dataset.variables.insert("q0".into(), q0);
    dataset.variables.insert("q1".into(), q1);
    dataset
}

fn write_dataset() -> tempfile::TempDir {
    let folder = tempfile::tempdir().unwrap();
    dataset::write(&get_dataset(), folder.path()).unwrap();
    folder
}

fn edit_description(folder: &Path, edit: impl Fn(&mut serde_json::Value)) {
    let path = folder.join("dataset.json");
    let mut description = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    edit(&mut description);
    fs::write(path, serde_json::to_string(&description).unwrap()).unwrap();
}
