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

//! `connectivity`: which module channel is wired to which port of the device.

use qrace_control_error::{Error, ErrorKind, Result};
use serde::{Deserialize, Deserializer, Serialize};

const MODULE_PREFIX: &str = "module";

/// The wiring, as edges between two node names: `cluster0.module2.complex_output_0` to `q0:mw`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Connectivity {
    /// An edge to several ports is read as one edge per port.
    #[serde(deserialize_with = "deserialize_graph")]
    pub graph: Vec<(String, String)>,
}

/// A channel of a module, as an edge names it.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct Channel {
    pub cluster: String,
    pub slot: u32,
    /// The whole name, such as `complex_output_0`.
    pub name: String,
    pub kind: ChannelKind,
    /// The number the name ends in.
    pub index: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum ChannelKind {
    ComplexOutput,
    ComplexInput,
    RealOutput,
    RealInput,
    DigitalOutput,
    DigitalInput,
}

/// Reads a node name as a module channel, or `None` if it names something else, such as a port.
pub fn get_channel(node: &str) -> Result<Option<Channel>> {
    let parts: Vec<&str> = node.split('.').collect();
    let [cluster, module, name] = parts.as_slice() else {
        return Ok(None);
    };
    let Some(slot) = module.strip_prefix(MODULE_PREFIX) else {
        return Ok(None);
    };
    let slot = slot.parse().map_err(|_| get_node_error(node))?;
    let Some((kind_name, index)) = name.rsplit_once('_') else {
        return Err(get_node_error(node));
    };
    let Some(kind) = parse_kind(kind_name) else {
        return Err(get_node_error(node));
    };

    Ok(Some(Channel {
        cluster: (*cluster).to_owned(),
        slot,
        name: (*name).to_owned(),
        kind,
        index: index.parse().map_err(|_| get_node_error(node))?,
    }))
}

/// The kind of channel that a name starts with, such as `complex_output`.
fn parse_kind(kind_name: &str) -> Option<ChannelKind> {
    match kind_name {
        "complex_output" => Some(ChannelKind::ComplexOutput),
        "complex_input" => Some(ChannelKind::ComplexInput),
        "real_output" => Some(ChannelKind::RealOutput),
        "real_input" => Some(ChannelKind::RealInput),
        "digital_output" => Some(ChannelKind::DigitalOutput),
        "digital_input" => Some(ChannelKind::DigitalInput),
        _ => None,
    }
}

fn get_node_error(node: &str) -> Error {
    Error::new(
        ErrorKind::InvalidInput,
        format!(
            "'{node}' in the connectivity is not a module channel such as 'cluster0.module2.complex_output_0'"
        ),
    )
}

#[derive(Deserialize)]
#[serde(untagged)]
enum Targets {
    One(String),
    Many(Vec<String>),
}

fn deserialize_graph<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> std::result::Result<Vec<(String, String)>, D::Error> {
    let edges = Vec::<(String, Targets)>::deserialize(deserializer)?;
    let mut graph = Vec::new();
    for (source, targets) in edges {
        match targets {
            Targets::One(target) => graph.push((source, target)),
            Targets::Many(targets) => {
                for target in targets {
                    graph.push((source.clone(), target));
                }
            }
        }
    }
    Ok(graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_module_channel_is_read_from_its_node_name() {
        let channel = get_channel("cluster0.module12.real_output_3")
            .unwrap()
            .unwrap();

        assert_eq!(channel.cluster, "cluster0");
        assert_eq!(channel.slot, 12);
        assert_eq!(channel.name, "real_output_3");
        assert_eq!(channel.kind, ChannelKind::RealOutput);
        assert_eq!(channel.index, 3);
    }

    #[test]
    fn a_port_or_another_instruments_node_is_no_channel() {
        assert_eq!(get_channel("q0:mw").unwrap(), None);
        assert_eq!(get_channel("iq_mixer_lo0.if").unwrap(), None);
        assert_eq!(get_channel("lo0.output").unwrap(), None);
    }

    #[test]
    fn a_misspelt_channel_is_invalid_input() {
        for node in [
            "cluster0.module2.complex_outptu_0",
            "cluster0.modulex.real_output_0",
        ] {
            assert_eq!(get_channel(node).unwrap_err().kind, ErrorKind::InvalidInput);
        }
    }
}
