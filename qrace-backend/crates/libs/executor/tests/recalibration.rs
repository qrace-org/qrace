// This code is part of Tergite
//
// (C) Copyright Chalmers Next Labs AB 2026
//
// This code is licensed under the Apache License, Version 2.0. You may
// obtain a copy of this license in the LICENSE.txt file in the root directory
// of this source tree or at http://www.apache.org/licenses/LICENSE-2.0.
//
// Any modifications or derivative works of this code must retain this
// copyright notice, and modified files need to carry a notice indicating
// that they have been altered from the originals.

//! rfqontrol-tuner's recalibration of the simulated chip on the executor's twin, and gate-level
//! jobs on what it finds. It takes long, more so unoptimised:
//!
//! ```sh
//! cargo test --release -p bcc-executor --test recalibration -- --ignored
//! ```

mod common;

use bcc_config::Calibrator;
use bcc_executor::{Cancellation, RfqontrolExecutor};
use common::{BELL_STATE, check_shares, chip_options, fixture, on_large_stack};

#[test]
#[ignore = "a full recalibration, which takes long: run it with --ignored"]
fn rfqontrol_tuner_calibrates_the_chip_from_rough_guesses() {
    on_large_stack(|| {
        // from the device config's guesses, each frequency 0.5 to 1.3 MHz off, through
        // every qubit's node and the CZ's, parking the coupler
        let folder = tempfile::tempdir().unwrap();
        let seed_file = folder.path().join("sim_2q.rough.seed.toml");
        std::fs::copy(fixture("sim_2q.rough.seed.toml"), &seed_file).unwrap();
        let options = chip_options(folder.path(), &seed_file, None, Calibrator::RfqontrolTuner);
        let chip = options.backend_config.simulator.clone().unwrap().chip;
        let mut executor = RfqontrolExecutor::new(options).unwrap();

        let calibration = executor
            .recalibrate(None, &Cancellation::default())
            .unwrap()
            .expect("a calibration");
        executor.keep_calibration(&calibration).unwrap();

        for qubit in &calibration.qubits {
            let name = format!("q{}", qubit.id.unwrap());
            let found = qubit.frequency.as_ref().unwrap().value;
            let truth = chip.qubits[&name].frequency;
            assert!(
                (found - truth).abs() <= 60e3,
                "{name}: {found}, not {truth}"
            );
        }
        assert_eq!(calibration.qubits.len(), 2);
        let couplers = calibration.couplers.as_ref().unwrap();
        assert_eq!(couplers.len(), 1);
        assert_eq!(couplers[0].full_name.as_deref(), Some("q12_q13"));
        assert!(
            couplers[0]
                .cz_pulse_duration_constant
                .as_ref()
                .unwrap()
                .value
                > 0.0
        );
        for (body, expected) in [
            ("x $0;", &[("10", 1.0)][..]),
            ("x $1;", &[("01", 1.0)]),
            ("sx $0;\nsx $0;\nx $1;", &[("11", 1.0)]),
            (BELL_STATE, &[("00", 0.5), ("11", 0.5)]),
        ] {
            check_shares(&executor, body, expected, 0.1);
        }
        assert!(
            folder
                .path()
                .join("sim_2q.rough.seed.rfqontrol-tuner.json")
                .exists()
        );
    });
}
