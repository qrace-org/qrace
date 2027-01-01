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

//! What the value of an option is read as. A value that is refused here ends the command as
//! one that was typed wrongly does, with status 2.

/// What is between the name and the value of an option that has both.
const SEPARATOR: char = '=';

/// A value for an input of a program: `--input theta=0.5`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Input {
    pub(crate) name: String,
    pub(crate) value: f64,
}

/// `name=value`, as a name and a number.
pub(crate) fn parse_input(text: &str) -> Result<Input, String> {
    let wanted = format!("an input is a name and a number, as theta=0.5, and not '{text}'");
    let Some((name, value)) = text.split_once(SEPARATOR) else {
        return Err(wanted);
    };
    let name = name.trim();
    match value.trim().parse() {
        Ok(value) if !name.is_empty() => Ok(Input {
            name: name.to_owned(),
            value,
        }),
        _ => Err(wanted),
    }
}

/// A cluster and where it is: `--cluster cluster0=192.168.0.2`.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Cluster {
    pub(crate) name: String,
    pub(crate) address: String,
}

/// `name=address`, as two texts.
pub(crate) fn parse_cluster(text: &str) -> Result<Cluster, String> {
    match text.split_once(SEPARATOR) {
        Some((name, address)) if !name.is_empty() && !address.is_empty() => Ok(Cluster {
            name: name.to_owned(),
            address: address.to_owned(),
        }),
        _ => Err(format!(
            "a cluster is a name and an address, as cluster0=192.168.0.2, and not '{text}'"
        )),
    }
}

/// A chance: a number from 0 to 1.
pub(crate) fn parse_chance(text: &str) -> Result<f64, String> {
    match text.parse() {
        // A NaN is in no range, so it is refused here too.
        Ok(chance) if (0.0..=1.0).contains(&chance) => Ok(chance),
        _ => Err(format!("a chance is from 0 to 1, and not {text}")),
    }
}

/// A time a qubit keeps its state for: seconds above 0.
pub(crate) fn parse_lifetime(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(seconds) if seconds.is_finite() && seconds > 0.0 => Ok(seconds),
        _ => Err(format!("a time is in seconds above 0, and not {text}")),
    }
}

/// How long something lasts: seconds from 0 up.
pub(crate) fn parse_seconds(text: &str) -> Result<f64, String> {
    match text.parse::<f64>() {
        Ok(seconds) if seconds.is_finite() && seconds >= 0.0 => Ok(seconds),
        _ => Err(format!("a time is in seconds from 0 up, and not {text}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_input_is_a_name_and_a_number() {
        let input = Input {
            name: "theta".to_owned(),
            value: -0.5,
        };

        assert_eq!(parse_input("theta = -0.5"), Ok(input));
        assert!(parse_input("theta").is_err());
        assert!(parse_input("theta=half").is_err());
        assert!(parse_input("=5").is_err());
    }

    #[test]
    fn a_cluster_is_a_name_and_an_address() {
        let cluster = Cluster {
            name: "cluster0".to_owned(),
            address: "127.0.0.1:5025".to_owned(),
        };

        assert_eq!(parse_cluster("cluster0=127.0.0.1:5025"), Ok(cluster));
        assert!(parse_cluster("cluster0").is_err());
        assert!(parse_cluster("cluster0=").is_err());
    }

    #[test]
    fn a_chance_is_from_0_to_1_and_a_time_is_not_below_0() {
        assert_eq!(parse_chance("1"), Ok(1.0));
        assert!(parse_chance("1.5").is_err());
        assert!(parse_chance("NaN").is_err());
        assert_eq!(parse_lifetime("1e-6"), Ok(1e-6));
        assert!(parse_lifetime("0").is_err());
        assert_eq!(parse_seconds("0"), Ok(0.0));
        assert!(parse_seconds("inf").is_err());
    }
}
