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
//! The searches that measure a part of a coupler node's grid find what the whole grid finds.

mod utils;

use std::thread;
use std::time::Instant;

use qrace_tuner::{NodeRun, Session, SessionConfig};
use serde_json::json;
use utils::{TestChip, start_chip_with};

/// A run of `node` by the whole grid, and by each strategy of its search.
struct Compared {
    grid: NodeRun,
    searches: Vec<(&'static str, NodeRun)>,
}

/// The strategies each comparison runs, besides the grid.
const STRATEGIES: [&str; 3] = ["coarse", "adaptive", "fit"];

fn get_config(chip: &TestChip, qubits: &[&str], couplers: &[&str]) -> SessionConfig {
    let mut config = chip.get_session_config(qubits);
    config.couplers = couplers.iter().map(|coupler| coupler.to_string()).collect();
    config
}

/// Runs `node` by the whole grid and by each strategy, all side by side, each from the state `after`, its
/// dependency, leaves, and prints how many points of `axis` each measured and how long it took. Each runs on a
/// twin of its own, which has cached nothing.
fn compare(
    chip: &str,
    qubits: &[&str],
    couplers: &[&str],
    after: &str,
    node: &str,
    axis: &str,
) -> Compared {
    compare_with(chip, qubits, couplers, after, node, axis, &|_| {}, |chip| {
        chip
    })
}

/// `compare`, with the configuration changed by `change`, and the chip by `edit`.
#[allow(clippy::too_many_arguments)]
fn compare_with(
    chip: &str,
    qubits: &[&str],
    couplers: &[&str],
    after: &str,
    node: &str,
    axis: &str,
    change: &(dyn Fn(&mut SessionConfig) + Sync),
    edit: fn(String) -> String,
) -> Compared {
    let name = chip;
    let first = start_chip_with(chip, edit);
    let get_config = |chip: &TestChip| {
        let mut config = get_config(chip, qubits, couplers);
        change(&mut config);
        config
    };
    let mut session = Session::open(get_config(&first)).unwrap();
    session.tune(after).unwrap();
    let start = session.get_state().clone();
    drop(session);
    drop(first);
    let run = &|strategy: &str| {
        let chip = start_chip_with(name, edit);
        let mut config = get_config(&chip);
        config.start = Some(start.clone());
        for coupler in couplers {
            let section = (config.nodes.nodes)
                .entry(node.to_string())
                .or_default()
                .entry(coupler.to_string())
                .or_default();
            section.insert("search".into(), json!(strategy));
        }
        let mut session = Session::open(config).unwrap();
        let started = Instant::now();
        let run = session.run_node(node).unwrap();
        let elapsed = started.elapsed();
        let count = (run.dataset.axes.iter())
            .filter(|(name, _)| name.starts_with(axis))
            .map(|(_, axis)| axis.values.len())
            .max()
            .unwrap();
        eprintln!("{name}, {node}, {strategy}: {count} points in {elapsed:.1?}");
        run
    };
    thread::scope(|scope| {
        let grid = scope.spawn(|| run("grid"));
        let searches = STRATEGIES.map(|strategy| (strategy, scope.spawn(move || run(strategy))));
        Compared {
            grid: grid.join().unwrap(),
            searches: searches
                .map(|(strategy, search)| (strategy, search.join().unwrap()))
                .into(),
        }
    })
}

/// Each strategy's fits of each coupler are the grid's, each number within its `tolerance`, and each fails
/// where the grid's does. A score is the measurement's, and a qubit's frequency at each current measured is
/// of the currents a search measures, fewer than the grid's, so neither is compared.
fn check_same(compared: &Compared, tolerance: &dyn Fn(&str) -> f64) {
    let is_compared = |name: &&String| {
        name.as_str() != "score"
            && !name.contains("_qubit_currents")
            && !name.contains("_qubit_frequencies")
    };
    let mut differences = Vec::new();
    for (strategy, search) in &compared.searches {
        for (coupler, grid) in &compared.grid.fits {
            let found = &search.fits[coupler];
            let same = match (grid, found) {
                (Ok(grid), Ok(found)) => {
                    grid.keys()
                        .filter(is_compared)
                        .eq(found.keys().filter(is_compared))
                        && (grid.iter())
                            .filter(|(name, _)| is_compared(name))
                            .all(|(name, fit)| {
                                (fit.value - found[name].value).abs() <= tolerance(name)
                            })
                }
                (Err(grid), Err(found)) => grid.kind == found.kind,
                _ => false,
            };
            if !same {
                differences.push(format!(
                    "{strategy}, {coupler}: the grid's {grid:?}, the search's {found:?}"
                ));
            }
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn a_resonator_search_finds_the_grid_s_crossings_of_a_strongly_coupled_pair() {
    let compared = compare(
        "two_transmons",
        &["q06", "q07"],
        &["q06_q07"],
        "resonator_spectroscopy",
        "resonator_spectroscopy_vs_current",
        "dc_currents",
    );
    check_same(&compared, &|_| 0.11e-3);
}

#[test]
fn a_resonator_search_finds_the_grid_s_crossings_of_a_coupler_above_the_resonators() {
    let compared = compare(
        "tergite_v8a",
        &["q06", "q07"],
        &["q06_q07"],
        "resonator_spectroscopy",
        "resonator_spectroscopy_vs_current",
        "dc_currents",
    );
    check_same(&compared, &|_| 0.11e-3);
}

/// A coupler whose top, 6.65 GHz, is between its resonators, swept over the DAC's ±3 mA: it crosses q07's
/// resonator nowhere, and moves it only where it crosses q07, which the `fit` search's prediction may miss.
#[test]
fn a_resonator_search_finds_the_grid_s_crossings_of_a_coupler_between_the_resonators() {
    let compared = compare_with(
        "two_transmons",
        &["q06", "q07"],
        &["q06_q07"],
        "resonator_spectroscopy",
        "resonator_spectroscopy_vs_current",
        "dc_currents",
        &|config| {
            let section = (config.nodes.nodes)
                .entry("resonator_spectroscopy_vs_current".into())
                .or_default()
                .entry("q06_q07".into())
                .or_default();
            section.insert("current_start".into(), json!(-3e-3));
            section.insert("current_stop".into(), json!(3e-3));
            section.insert("current_points".into(), json!(61));
        },
        |chip| {
            assert!(chip.contains("max_frequency = 6.2e9"));
            chip.replace("max_frequency = 6.2e9", "max_frequency = 6.65e9")
        },
    );
    check_same(&compared, &|_| 0.11e-3);
}

/// At tergite-tuner's ramp of 40 µA/s in steps of 1 µA, where the test chips' 10 mA/s hides the ramp: a
/// search that went back over the currents would cost more than it saves. Minutes a run, so ignored unless
/// asked for.
#[test]
#[ignore]
fn a_resonator_search_at_tergite_tuner_s_ramp_costs_no_more_than_the_grid() {
    let compared = compare_with(
        "two_transmons",
        &["q06", "q07"],
        &["q06_q07"],
        "resonator_spectroscopy",
        "resonator_spectroscopy_vs_current",
        "dc_currents",
        &|config| {
            let dac = config
                .spi
                .as_mut()
                .unwrap()
                .dacs
                .get_mut("q06_q07")
                .unwrap();
            (dac.ramp_rate, dac.ramp_max_step) = (40e-6, 1e-6);
        },
        |chip| chip,
    );
    check_same(&compared, &|_| 0.11e-3);
}

/// Over tergite-tuner's 50 currents from -2 mA to 1.92 mA, where the chain's own test sweeps a few around
/// each crossing.
#[test]
fn a_qubit_search_finds_the_grid_s_crossings_over_tergite_tuner_s_currents() {
    let compared = compare_with(
        "three_transmons",
        &["q1", "q2", "q3"],
        &["q1_q2", "q2_q3"],
        "qubit_01_spectroscopy",
        "coupler_anticrossing",
        "dc_currents",
        &|config| {
            let sections = config.nodes.nodes.get_mut("coupler_anticrossing").unwrap();
            for coupler in ["q1_q2", "q2_q3"] {
                let section = sections.get_mut(coupler).unwrap();
                for setting in ["current_start", "current_stop", "current_points"] {
                    section.remove(setting);
                }
            }
        },
        |chip| chip,
    );
    check_same(&compared, &|_| 0.11e-3);
}

/// two_transmons' coupling pushes each qubit out of tergite-tuner's 6 MHz before its crossing: a search finds
/// no crossing where the grid finds none. With fewer frequencies and shots than its test's, which take 18
/// minutes a run.
#[test]
fn a_qubit_search_finds_no_crossing_where_the_grid_finds_none() {
    let compared = compare_with(
        "two_transmons",
        &["q06", "q07"],
        &["q06_q07"],
        "qubit_01_spectroscopy",
        "coupler_anticrossing",
        "dc_currents",
        &|config| {
            let sections = config.nodes.nodes.get_mut("coupler_anticrossing").unwrap();
            let all = sections.entry("all".into()).or_default();
            all.insert("frequency_points".into(), json!(31));
            all.insert("repetitions".into(), json!(200));
        },
        |chip| chip,
    );
    check_same(&compared, &|_| 0.11e-3);
}

#[test]
fn a_parametrization_search_finds_the_grid_s_point_of_closer_qubits() {
    let compared = compare(
        "two_transmons",
        &["q06", "q07"],
        &["q06_q07"],
        "three_state_discrimination",
        "cz_parametrization",
        "cz_frequencies",
    );
    check_same(&compared, &get_parametrization_tolerance(1e6));
}

#[test]
fn a_parametrization_search_finds_the_grid_s_point_of_a_chalmers_coupler() {
    let compared = compare(
        "tergite_v8a",
        &["q06", "q07"],
        &["q06_q07"],
        "three_state_discrimination",
        "cz_parametrization",
        "cz_frequencies",
    );
    check_same(&compared, &get_parametrization_tolerance(0.5e6));
}

/// The parametrization's amplitude is the grid's, and its frequency within two steps of the grid's, `step`
/// apart: the grid's own choice moves by about that from one run to the next, on 64 shots a point, and
/// `cz_chevron` sweeps 6 MHz around it.
fn get_parametrization_tolerance(step: f64) -> impl Fn(&str) -> f64 {
    move |name: &str| match name {
        "cz_pulse_frequency" => 2.0 * step + 1.0,
        _ => 0.0,
    }
}

/// Over tergite-autocalibration's broad sweep, 14 currents over about 90 µA, 40 µA off the coupler's design: a search
/// measures 5 of the currents at its frequencies, and parks the coupler where the CZ scores as well.
#[test]
fn a_broad_parametrization_search_scores_as_the_grid_over_fewer_currents() {
    let compared = compare_with(
        "two_transmons",
        &["q06", "q07"],
        &["q06_q07"],
        "three_state_discrimination",
        "cz_parametrization",
        "cz_frequencies",
        &|config| {
            let coupler = config.device.couplers.get_mut("q06_q07").unwrap();
            coupler.insert("parking_current".into(), json!(40e-6));
            let section = (config.nodes.nodes)
                .entry("cz_parametrization".into())
                .or_default()
                .entry("q06_q07".into())
                .or_default();
            section.insert("current_span".into(), json!(91e-6));
            section.insert("current_points".into(), json!(14));
        },
        |chip| chip,
    );

    let get_score = |run: &NodeRun| run.fits["q06_q07"].as_ref().unwrap()["score"].value;
    let count_currents = |run: &NodeRun| {
        (run.dataset.axes.iter())
            .find(|(name, _)| name.starts_with("dc_currents"))
            .map(|(_, axis)| axis.values.len())
    };
    assert_eq!(count_currents(&compared.grid), Some(14));
    for (strategy, search) in &compared.searches {
        assert_eq!(count_currents(search), Some(5), "{strategy}");
        let (score, grid) = (get_score(search), get_score(&compared.grid));
        assert!(score > grid - 0.1, "{strategy}: {score}, the grid's {grid}");
    }
}
