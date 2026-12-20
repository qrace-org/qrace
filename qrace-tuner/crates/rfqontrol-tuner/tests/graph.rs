// This code is part of rfqontrol-tuner.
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
//! A caller's own node, and a caller's change to what the nodes run after.

mod utils;

use num_complex::Complex64;
use rfqontrol_tuner::fit::{Dataset, Fit, Values};
use rfqontrol_tuner::nodes::{Element, Graph, Node, Points};
use rfqontrol_tuner::state::{Record, get_number};
use rfqontrol_tuner::{DeviceConfig, Error, ErrorKind, Fits, Session, Status};
use utils::start_chip;

const CHIP: &str = "two_transmons";

/// A drive at the sum of an outer offset and an inner amplitude: the readouts at equal sums are equal,
/// wherever the run that measured them.
const DRIVE_SUM: Node = Node {
    name: "drive_sum",
    program: r#"OPENQASM 3;
defcalgrammar "openpulse";
include "device.inc";

input int elements;
input int points;
input int offsets_points;
input int amplitudes_points;
input array[float, elements, offsets_points] offsets;
input array[float, elements, amplitudes_points] amplitudes;

qubit[elements] q;
bit[elements * points] measured;

for int row in [0:offsets_points - 1] {
    for int point in [0:amplitudes_points - 1] {
        for int element in [0:elements - 1] {
            reset q[element];
            drive(offsets[element, row] + amplitudes[element, point]) q[element];
            measured[element * points + row * amplitudes_points + point] = measure q[element];
        }
    }
}
"#,
    sweeps: &["offsets", "amplitudes"],
    outer_sweeps: 1,
    outer_fields: &[],
    reads_from: &[],
    depends_on: &["qubit_01_spectroscopy"],
    needs: &["clock_freqs:f01", "rxy:duration"],
    repetitions: 200,
    keeps_shots: false,
    element: Element::Qubit,
    keeps_fields: &[],
    get_inputs: None,
    settings: &[],
    get_points: get_drive_sums,
    analyse: get_swing,
    stored: &[("swing", "drive_sum_swing")],
};

fn get_drive_sums(_qubit: &str, _record: &Record, _device: &DeviceConfig) -> Result<Points, Error> {
    Ok(vec![vec![0.0, 0.1, 0.2], vec![0.0, 0.1, 0.2, 0.3]])
}

fn get_values<'a>(dataset: &'a Dataset, qubit: &str) -> &'a [Complex64] {
    match &dataset.variables[&format!("y{qubit}")].values {
        Values::Complex(values) => values,
        _ => panic!("S21 is complex"),
    }
}

/// `swing`: how far the readouts are apart, at the most.
fn get_swing(dataset: &Dataset, qubit: &str) -> Result<Fits, Error> {
    let values = get_values(dataset, qubit);
    let swing = (values.iter())
        .flat_map(|a| values.iter().map(move |b| (a - b).norm()))
        .fold(0.0, f64::max);
    Ok([(
        "swing".to_string(),
        Fit {
            value: swing,
            error: None,
        },
    )]
    .into())
}

#[test]
fn a_callers_own_node_runs_after_the_nodes_it_names_once_for_each_outer_point() {
    let chip = start_chip(CHIP);
    let mut graph = Graph::default();
    graph.add_node(&DRIVE_SUM).unwrap();
    let mut session = Session::open_with(chip.get_session_config(&["q06", "q07"]), graph).unwrap();

    let runs = session.tune("drive_sum").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(
        ran,
        [
            "resonator_spectroscopy",
            "qubit_01_spectroscopy",
            "drive_sum"
        ]
    );
    let (_, run) = runs.last().unwrap();
    for qubit in ["q06", "q07"] {
        assert_eq!(
            run.dataset.axes[&format!("offsets{qubit}")].values,
            [0.0, 0.1, 0.2]
        );
        let values = get_values(&run.dataset, qubit);
        assert_eq!(values.len(), 12);
        let at = |offset: usize, amplitude: usize| values[offset * 4 + amplitude];
        let swing = (at(2, 3) - at(0, 0)).norm();
        for [a, b] in [
            [(0, 1), (1, 0)],
            [(0, 3), (2, 1)],
            [(1, 2), (2, 1)],
            [(0, 2), (2, 0)],
        ] {
            let distance = (at(a.0, a.1) - at(b.0, b.1)).norm();
            assert!(
                distance < 0.15 * swing,
                "{qubit}: {a:?} and {b:?} are {distance} apart, the swing {swing}"
            );
        }
        let state = session.get_state();
        assert_eq!(state.cs[qubit]["drive_sum"], Status::Calibrated);
        let stored = get_number(&state.transmons[qubit], qubit, "drive_sum_swing").unwrap();
        assert!(stored >= swing);
    }
}

#[test]
fn a_callers_change_to_the_graph_runs_a_node_after_other_nodes() {
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    config.depends_on.insert(
        "rabi_oscillations".into(),
        vec!["resonator_spectroscopy".into()],
    );
    let mut session = Session::open(config).unwrap();

    let runs = session.tune("rabi_oscillations").unwrap();

    let ran: Vec<&str> = runs.iter().map(|(node, _)| node.as_str()).collect();
    assert_eq!(ran, ["resonator_spectroscopy", "rabi_oscillations"]);
}

#[test]
fn a_graph_in_a_circle_a_node_named_twice_or_one_that_depends_on_none_is_refused() {
    let mut graph = Graph::default();
    let error = graph
        .set_depends_on("resonator_spectroscopy", &["t1"])
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput);
    assert!(error.message.contains("circle"), "{error}");
    // A refused change leaves the graph as it was.
    assert_eq!(
        graph.get_depends_on("resonator_spectroscopy").unwrap(),
        [] as [&str; 0]
    );

    let error = graph
        .add_node(&rfqontrol_tuner::nodes::t1::NODE)
        .unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    const ORPHAN: Node = Node {
        name: "orphan",
        depends_on: &["no_such_node"],
        ..DRIVE_SUM
    };
    let error = graph.add_node(&ORPHAN).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(graph.get_node("orphan").is_err());
    const BADLY_NAMED: Node = Node {
        name: "drive sum/",
        ..DRIVE_SUM
    };
    let error = graph.add_node(&BADLY_NAMED).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    for reads_from in [
        &[("clock_freqs:readout", "no_such_field")][..],
        &[("no_such_field", "clock_freqs:f01")],
        &[
            ("clock_freqs:readout", "clock_freqs:f01"),
            ("clock_freqs:readout", "rxy:duration"),
        ],
        &[
            ("clock_freqs:f01", "clock_freqs:readout"),
            ("clock_freqs:readout", "clock_freqs:f01"),
        ],
        &[("clock_freqs:f01", "clock_freqs:f01")],
    ] {
        let node = Box::leak(Box::new(Node {
            name: "badly_read",
            reads_from,
            ..DRIVE_SUM
        }));
        let error = graph.add_node(node).unwrap_err();
        assert_eq!(
            error.kind,
            ErrorKind::InvalidInput,
            "{reads_from:?}: {error}"
        );
    }
    let node = Box::leak(Box::new(Node {
        name: "badly_kept",
        element: Element::Qubit,
        keeps_fields: &["clock_freqs:readout"],
        ..DRIVE_SUM
    }));
    let error = graph.add_node(node).unwrap_err();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    for sweeps in [&["points"][..], &["a b"], &["offsets_points"], &[""]] {
        let node = Box::leak(Box::new(Node {
            name: "badly_swept",
            sweeps,
            outer_sweeps: 0,
            outer_fields: &[],
            reads_from: &[],
            ..DRIVE_SUM
        }));
        let error = graph.add_node(node).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{sweeps:?}: {error}");
    }

    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    config
        .depends_on
        .insert("resonator_spectroscopy".into(), vec!["t1".into()]);
    let error = Session::open(config).err().unwrap();
    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
}

fn get_no_offsets(_qubit: &str, _record: &Record, _device: &DeviceConfig) -> Result<Points, Error> {
    Ok(vec![Vec::new(), vec![0.0, 0.1]])
}

#[test]
fn a_sweep_of_no_points_is_invalid_input() {
    const NO_OFFSETS: Node = Node {
        name: "no_offsets",
        get_points: get_no_offsets,
        ..DRIVE_SUM
    };
    let chip = start_chip(CHIP);
    let mut graph = Graph::default();
    graph.add_node(&NO_OFFSETS).unwrap();
    let mut session = Session::open_with(chip.get_session_config(&["q06"]), graph).unwrap();

    let error = session.run_node("no_offsets").unwrap_err();

    assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
    assert!(error.message.contains("offsets"), "{error}");
}

type Inputs = Result<Vec<(&'static str, Vec<f64>)>, Error>;

#[test]
fn an_input_whose_name_another_takes_is_invalid_input_and_a_programs_error_names_its_run() {
    const TAKEN: [Node; 4] = [
        Node {
            get_inputs: Some(|_, _, _| -> Inputs { Ok(vec![("offsets", vec![1.0])]) }),
            ..DRIVE_SUM
        },
        Node {
            get_inputs: Some(|_, _, _| -> Inputs { Ok(vec![("points", vec![1.0])]) }),
            ..DRIVE_SUM
        },
        Node {
            get_inputs: Some(|_, _, _| -> Inputs {
                Ok(vec![("extra", vec![1.0]), ("extra", vec![2.0])])
            }),
            ..DRIVE_SUM
        },
        Node {
            get_inputs: Some(|_, _, _| -> Inputs { Ok(vec![("an input", vec![1.0])]) }),
            ..DRIVE_SUM
        },
    ];
    const UNKNOWN: Node = Node {
        get_inputs: Some(|_, _, _| -> Inputs { Ok(vec![("unknown", vec![1.0])]) }),
        ..DRIVE_SUM
    };
    let chip = start_chip(CHIP);
    for node in TAKEN.iter().chain([&UNKNOWN]) {
        let mut graph = Graph::default();
        graph.add_node(node).unwrap();
        let mut session = Session::open_with(chip.get_session_config(&["q06"]), graph).unwrap();

        let error = session.run_node("drive_sum").unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput, "{error}");
        if std::ptr::eq(node, &UNKNOWN) {
            // A name no other takes reaches the program, which declares no such input: its run is named.
            assert!(
                error.message.contains("the run of offsets q06 0"),
                "{error}"
            );
        } else {
            assert!(error.message.contains("an input's name"), "{error}");
        }
    }
}

fn get_nothing(_dataset: &Dataset, _qubit: &str) -> Result<Fits, Error> {
    Ok(Fits::new())
}

#[test]
fn a_run_that_does_not_find_a_fit_removes_what_an_earlier_one_stored() {
    const NOTHING: Node = Node {
        analyse: get_nothing,
        ..DRIVE_SUM
    };
    let chip = start_chip(CHIP);
    let mut config = chip.get_session_config(&["q06"]);
    let mut graph = Graph::default();
    graph.add_node(&DRIVE_SUM).unwrap();
    let mut session = Session::open_with(config.clone(), graph).unwrap();
    session.tune("drive_sum").unwrap();
    let state = session.get_state().clone();
    assert!(get_number(&state.transmons["q06"], "q06", "drive_sum_swing").is_ok());
    config.start = Some(state);
    let mut graph = Graph::default();
    graph.add_node(&NOTHING).unwrap();
    let mut session = Session::open_with(config, graph).unwrap();

    session.run_node("drive_sum").unwrap();

    let state = session.get_state();
    assert!(get_number(&state.transmons["q06"], "q06", "drive_sum_swing").is_err());
    assert_eq!(state.cs["q06"]["drive_sum"], Status::Calibrated);
}
