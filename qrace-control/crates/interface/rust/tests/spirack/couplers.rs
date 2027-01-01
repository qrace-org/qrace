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

//! The currents of couplers, which a configuration file gives a DAC each.

use qrace_control::ErrorKind;
use qrace_control::spirack::{ModuleType, Ramp, SpiConfig};

use crate::utils::{MemoryRack, S4G, assert_close};

/// Two couplers on one S4g, the first with a quick ramp.
const CONFIG: &str = r#"
[q0_q1]
spi_module_number = 2
dac_name = "dac0"
ramp_rate = 1.0
ramp_max_step = 1e-3
max_current = 2e-3

[q1_q2]
spi_module_number = 2
dac_name = "dac3"
"#;

#[test]
fn a_configuration_without_ramps_and_limits_has_the_usual_ones() {
    let text = r#"
[q06_q07]
spi_module_number = 4
dac_name = "dac1"
edge_group = 1

[q07_q08]
spi_module_number = 4
dac_name = "dac2"
ramp_rate = 1e-3
max_current = 2e-3
"#;
    let config = SpiConfig::from_toml(text).unwrap();

    let dac = &config.dacs["q06_q07"];
    assert_eq!((dac.module, dac.dac), (4, 1));
    assert_eq!(
        (dac.ramp_rate, dac.ramp_max_step, dac.max_current),
        (40e-6, 1e-6, 3.1e-3)
    );
    let dac = &config.dacs["q07_q08"];
    assert_eq!((dac.ramp_rate, dac.max_current), (1e-3, 2e-3));
}

#[test]
fn a_configuration_that_cannot_be_used_is_invalid_input() {
    for section in [
        "spi_module_number = 0\ndac_name = \"dac0\"",
        "spi_module_number = 16\ndac_name = \"dac0\"",
        "spi_module_number = 1\ndac_name = \"dac4\"",
        "spi_module_number = 1\ndac_name = \"0\"",
        "spi_module_number = 1\ndac_name = \"dac+1\"",
        "spi_module_number = 1\ndac_name = \"dac01\"",
        "spi_module_number = 1\ndac_name = \"dac0\"\nmax_current = 60e-3",
        "spi_module_number = 1\ndac_name = \"dac0\"\nmax_current = 1e-3\nramp_max_step = 2e-3",
        "spi_module_number = 1\ndac_name = \"dac0\"\nramp_rat = 1e-3",
        "spi_module_number = 1\ndac_name = \"dac0\"\nramp_rate = 0",
        "spi_module_number = 1\ndac_name = \"dac0\"\nmax_current = -1e-3",
        "dac_name = \"dac0\"",
    ] {
        let error = SpiConfig::from_toml(&format!("[c]\n{section}")).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput, "{section}: {error}");
    }
}

#[test]
fn a_coupler_is_set_and_read_by_its_name() {
    let mut rack = MemoryRack::new().connect();
    rack.add_couplers(&SpiConfig::from_toml(CONFIG).unwrap())
        .unwrap();

    // A whole number of the DAC's steps.
    let current = -50e-3 / 32.0;
    rack.set_coupler_current("q0_q1", current).unwrap();

    assert_close(rack.get_coupler_current("q0_q1").unwrap(), current);
    assert_close(rack.get_current(S4G, 0).unwrap(), current);
    assert_eq!(rack.get_coupler_current("q1_q2"), Ok(0.0));
    let usual = Ramp {
        rate: 40e-6,
        max_step: 1e-6,
    };
    assert_eq!(rack.get_ramp(S4G, 3), Ok(Some(usual)));
}

#[test]
fn a_current_beyond_a_couplers_limit_is_refused() {
    let mut rack = MemoryRack::new().connect();
    rack.add_couplers(&SpiConfig::from_toml(CONFIG).unwrap())
        .unwrap();

    for current in [2.1e-3, -2.1e-3, f64::NAN] {
        let error = rack.set_coupler_current("q0_q1", current).unwrap_err();
        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains("max_current of q0_q1"), "{error}");
    }
    let error = rack.set_coupler_current("q5_q6", 0.0).unwrap_err();
    assert!(error.message.contains("no coupler 'q5_q6'"), "{error}");
}

#[test]
fn couplers_take_a_module_that_was_added_if_it_gives_currents() {
    let config = SpiConfig::from_toml(CONFIG).unwrap();
    let mut rack = MemoryRack::new().connect_with_modules();
    rack.add_couplers(&config).unwrap();
    rack.add_couplers(&config).unwrap();
    assert_eq!(rack.get_modules()[&S4G], ModuleType::S4g);

    let on_voltages = CONFIG.replace("spi_module_number = 2", "spi_module_number = 4");
    let config = SpiConfig::from_toml(&on_voltages).unwrap();
    let error = MemoryRack::new()
        .connect_with_modules()
        .add_couplers(&config)
        .unwrap_err();
    assert!(error.message.contains("outputs voltages"), "{error}");
}

#[test]
fn no_coupler_is_added_if_one_cannot_be() {
    let second_on_voltages = CONFIG.replace("2\ndac_name = \"dac3\"", "4\ndac_name = \"dac3\"");
    let config = SpiConfig::from_toml(&second_on_voltages).unwrap();
    let mut rack = MemoryRack::new().connect_with_modules();

    rack.add_couplers(&config).unwrap_err();

    let error = rack.set_coupler_current("q0_q1", 0.0).unwrap_err();
    assert!(error.message.contains("no coupler 'q0_q1'"), "{error}");
}

#[test]
fn two_couplers_on_one_dac_are_refused() {
    let config = SpiConfig::from_toml(&CONFIG.replace("dac3", "dac0")).unwrap();

    let error = MemoryRack::new()
        .connect()
        .add_couplers(&config)
        .unwrap_err();

    assert!(
        error.message.contains("q1_q2 and q0_q1 are on one DAC"),
        "{error}"
    );
}
