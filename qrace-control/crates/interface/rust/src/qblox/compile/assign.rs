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

//! Which sequencer of which module drives each port and clock.

use std::collections::BTreeMap;

use crate::error::{Error, ErrorKind, Result};

use crate::qblox::config::{
    Channel, ChannelKind, ClusterDescription, HardwareConfig, InstrumentDescription,
    ModuleDescription, ModuleType, get_channel,
};

/// A module has this many sequencers; a QTM, one for each of its channels.
const SEQUENCER_COUNT: usize = 6;
/// A QTM has eight connectors, each a digital input or a digital output.
const QTM_CHANNEL_COUNT: u32 = 8;

/// The sequencer that drives one port and clock.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Sequencer {
    pub(crate) cluster: String,
    pub(crate) slot: u32,
    pub(crate) index: u32,
    pub(crate) module_type: ModuleType,
    pub(crate) port: String,
    pub(crate) clock: String,
    /// The output, or the input if only that is wired.
    pub(crate) channel: Channel,
    /// The input, if an output is wired too.
    pub(crate) channel_measure: Option<Channel>,
    /// The local oscillator outside the cluster that the port is wired through, if it is.
    pub(crate) local_oscillator: Option<String>,
    /// What the description of the output's channel says of its local oscillator.
    pub(crate) mix_lo: bool,
    /// Hertz.
    pub(crate) downconverter_freq: Option<f64>,
}

/// Gives each port and clock in use a sequencer, as qblox-scheduler numbers them: within a
/// module, those that also acquire first, then by `port-clock`.
pub(crate) fn assign_sequencers(
    port_clocks: &[(String, String)],
    config: &HardwareConfig,
) -> Result<Vec<Sequencer>> {
    // By cluster and slot.
    let mut by_module: BTreeMap<(String, u32), Vec<Sequencer>> = BTreeMap::new();
    for (port, clock) in port_clocks {
        let sequencer = get_sequencer(port, clock, config)?;
        by_module
            .entry((sequencer.cluster.clone(), sequencer.slot))
            .or_default()
            .push(sequencer);
    }

    let mut sequencers = Vec::new();
    for ((cluster, slot), module_sequencers) in by_module {
        let numbered = number_sequencers(module_sequencers, &cluster, slot)?;
        sequencers.extend(numbered);
    }
    Ok(sequencers)
}

/// The sequencer of a port and clock as its wiring gives it, which has no index yet.
fn get_sequencer(port: &str, clock: &str, config: &HardwareConfig) -> Result<Sequencer> {
    let (channel, channel_measure, local_oscillator) = get_channels(port, config)?;
    let module = get_module(config, &channel)?;
    let module_type = module.instrument_type;
    if let Some(oscillator) = &local_oscillator
        && is_rf(module_type)
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the port '{port}' is wired through the local oscillator '{oscillator}' to \
                 a {module_type}, which has local oscillators and mixers of its own; a \
                 mixer outside the cluster is for a baseband module"
            ),
        ));
    }
    check_channels(module_type, &channel, channel_measure.as_ref())?;
    check_module_options(module, &channel, channel_measure.as_ref())?;
    // A channel may be listed with nothing said of it.
    let description = module.channels.get(&channel.name).and_then(Option::as_ref);
    let mix_lo = description.is_none_or(|description| description.mix_lo);
    let downconverter_freq = description.and_then(|description| description.downconverter_freq);
    Ok(Sequencer {
        cluster: channel.cluster.clone(),
        slot: channel.slot,
        index: 0,
        module_type,
        port: port.to_owned(),
        clock: clock.to_owned(),
        channel,
        channel_measure,
        local_oscillator,
        mix_lo,
        downconverter_freq,
    })
}

/// The sequencers of one module with their indices, in the order of those.
fn number_sequencers(
    mut module_sequencers: Vec<Sequencer>,
    cluster: &str,
    slot: u32,
) -> Result<Vec<Sequencer>> {
    add_implied_inputs(&mut module_sequencers);
    module_sequencers.sort_by_key(|sequencer| {
        (
            sequencer.channel_measure.is_none(),
            get_port_clock(&sequencer.port, &sequencer.clock),
        )
    });
    // A channel of a QTM has the sequencer of its number, and nothing else has it.
    let is_timetag = module_sequencers
        .first()
        .is_some_and(|sequencer| sequencer.module_type == ModuleType::Qtm);
    let sequencer_count = if is_timetag {
        QTM_CHANNEL_COUNT as usize
    } else {
        SEQUENCER_COUNT
    };
    if module_sequencers.len() > sequencer_count {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the module in slot {slot} of '{cluster}' is given {} ports and clocks; it has \
                 {sequencer_count} sequencers, one for each port and clock",
                module_sequencers.len()
            ),
        ));
    }
    if is_timetag {
        module_sequencers.sort_by_key(|sequencer| sequencer.channel.index);
        check_connectors_are_apart(&module_sequencers, cluster, slot)?;
    }
    for (index, sequencer) in (0..).zip(&mut module_sequencers) {
        sequencer.index = if is_timetag {
            sequencer.channel.index
        } else {
            index
        };
    }
    Ok(module_sequencers)
}

/// Checks that no two sequencers of a QTM, sorted by channel, are on one connector.
fn check_connectors_are_apart(sequencers: &[Sequencer], cluster: &str, slot: u32) -> Result<()> {
    for pair in sequencers.windows(2) {
        let (first, second) = (&pair[0], &pair[1]);
        if first.channel.index == second.channel.index {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the ports and clocks '{}' and '{}' are on '{}' and '{}' of the QTM in \
                     slot {slot} of '{cluster}', which are one connector; a channel of a \
                     QTM is an input or an output, of one port and clock",
                    get_port_clock(&first.port, &first.clock),
                    get_port_clock(&second.port, &second.clock),
                    first.channel.name,
                    second.channel.name
                ),
            ));
        }
    }
    Ok(())
}

/// The number of the channel that a port is wired to on the module of a sequencer.
pub(crate) fn get_channel_of_port(
    config: &HardwareConfig,
    port: &str,
    sequencer: &Sequencer,
) -> Result<u32> {
    let mut channels = Vec::new();
    for node in get_neighbours(config, port) {
        if let Some(channel) = get_channel(node)?
            && channel.cluster == sequencer.cluster
            && channel.slot == sequencer.slot
        {
            channels.push(channel.index);
        }
    }
    match channels.as_slice() {
        [channel] => Ok(*channel),
        [] => Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the 'time_ref_port' '{port}' is wired to no channel of the module in slot {}, \
                 which the port that counts its times from it is on",
                sequencer.slot
            ),
        )),
        _ => Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the 'time_ref_port' '{port}' is wired to {} channels of the module in slot {}; \
                 times are counted from one",
                channels.len(),
                sequencer.slot
            ),
        )),
    }
}

/// The key hardware options are given under.
pub(crate) fn get_port_clock(port: &str, clock: &str) -> String {
    format!("{port}-{clock}")
}

/// The outputs of the module a sequencer plays on: two for a complex output, one for a real
/// one, and the marker of a digital one.
pub(crate) fn get_connected_output_indices(sequencer: &Sequencer) -> Vec<u32> {
    match sequencer.channel.kind {
        ChannelKind::ComplexOutput => get_pair(sequencer.channel.index),
        ChannelKind::RealOutput | ChannelKind::DigitalOutput => vec![sequencer.channel.index],
        _ => Vec::new(),
    }
}

/// Whether the sequencer's port is wired to a digital output, whose marker it sets.
pub(crate) fn is_digital(sequencer: &Sequencer) -> bool {
    sequencer.channel.kind == ChannelKind::DigitalOutput
}

/// The inputs of the module a sequencer acquires from.
pub(crate) fn get_connected_input_indices(sequencer: &Sequencer) -> Vec<u32> {
    let input = sequencer
        .channel_measure
        .as_ref()
        .unwrap_or(&sequencer.channel);
    match input.kind {
        ChannelKind::ComplexInput => get_pair(input.index),
        ChannelKind::RealInput | ChannelKind::DigitalInput => vec![input.index],
        _ => Vec::new(),
    }
}

/// The input a sequencer acquires from, if its port is wired to one.
pub(crate) fn get_input(sequencer: &Sequencer) -> Option<&Channel> {
    [sequencer.channel_measure.as_ref(), Some(&sequencer.channel)]
        .into_iter()
        .flatten()
        .find(|channel| !is_output(channel))
}

pub(crate) fn is_rf(module_type: ModuleType) -> bool {
    matches!(module_type, ModuleType::QcmRf | ModuleType::QrmRf)
}

pub(crate) fn has_acquisitions(module_type: ModuleType) -> bool {
    matches!(module_type, ModuleType::Qrm | ModuleType::QrmRf)
}

// `'a`: the cluster returned is borrowed from the configuration.
pub(crate) fn get_cluster<'a>(
    config: &'a HardwareConfig,
    name: &str,
) -> Result<&'a ClusterDescription> {
    match config.hardware_description.get(name) {
        Some(InstrumentDescription::Cluster(cluster)) => Ok(cluster),
        Some(_) => Err(Error::new(
            ErrorKind::InvalidInput,
            format!("'{name}' in the connectivity is not a cluster in the hardware description"),
        )),
        None => Err(Error::new(
            ErrorKind::InvalidInput,
            format!("'{name}' in the connectivity is not in the hardware description"),
        )),
    }
}

/// Reads a readout module's ports through its first complex input where none of the ports in
/// use is wired to an input alone, as qblox-scheduler does for hardware configs that wire only
/// a readout's output: every port on a complex output gets that input, whether it acquires
/// or not.
fn add_implied_inputs(module_sequencers: &mut [Sequencer]) {
    let Some(first) = module_sequencers.first() else {
        return;
    };
    let is_readout = matches!(first.module_type, ModuleType::Qrm | ModuleType::QrmRf);
    let is_input_wired = module_sequencers
        .iter()
        .any(|sequencer| !is_output(&sequencer.channel));
    if !is_readout || is_input_wired {
        return;
    }
    for sequencer in module_sequencers {
        if sequencer.channel_measure.is_none()
            && sequencer.channel.kind == ChannelKind::ComplexOutput
        {
            sequencer.channel_measure = Some(Channel {
                cluster: sequencer.channel.cluster.clone(),
                slot: sequencer.channel.slot,
                name: "complex_input_0".to_owned(),
                kind: ChannelKind::ComplexInput,
                index: 0,
            });
        }
    }
}

fn is_output(channel: &Channel) -> bool {
    matches!(
        channel.kind,
        ChannelKind::ComplexOutput | ChannelKind::RealOutput
    )
}

fn get_pair(index: u32) -> Vec<u32> {
    vec![2 * index, 2 * index + 1]
}

/// The nodes that the connectivity wires a node to.
// `'a`: the names are borrowed from `config`, not copied.
fn get_neighbours<'a>(config: &'a HardwareConfig, node: &str) -> Vec<&'a str> {
    let graph = &config.connectivity.graph;
    let neighbours = graph.iter().filter_map(|(source, target)| {
        if source == node {
            Some(target.as_str())
        } else if target == node {
            Some(source.as_str())
        } else {
            None
        }
    });
    neighbours.collect()
}

/// The IQ mixer of the hardware description whose `rf` a node is, if it is one.
// `'a`: the mixer's name is a slice of `node`, not a copy.
fn get_mixer<'a>(config: &HardwareConfig, node: &'a str) -> Option<&'a str> {
    let name = node.strip_suffix(".rf")?;
    let description = config.hardware_description.get(name)?;
    matches!(description, InstrumentDescription::IqMixer(_)).then_some(name)
}

/// The channels on the `if` of a mixer, and the local oscillator on its `lo`.
fn get_mixer_wiring(config: &HardwareConfig, mixer: &str) -> Result<(Vec<Channel>, String)> {
    let channels = get_mixed_channels(config, mixer)?;
    let oscillator = get_oscillator(config, mixer)?;
    Ok((channels, oscillator))
}

/// The channels on the `if` of a mixer.
fn get_mixed_channels(config: &HardwareConfig, mixer: &str) -> Result<Vec<Channel>> {
    let mut channels = Vec::new();
    for node in get_neighbours(config, &format!("{mixer}.if")) {
        let Some(channel) = get_channel(node)? else {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the 'if' of the mixer '{mixer}' is wired to '{node}', which is not a \
                     channel of a cluster module"
                ),
            ));
        };
        channels.push(channel);
    }
    if channels.is_empty() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the 'if' of the mixer '{mixer}' is wired to nothing; it takes a channel of a \
                 cluster module"
            ),
        ));
    }
    Ok(channels)
}

/// The local oscillator on the `lo` of a mixer.
fn get_oscillator(config: &HardwareConfig, mixer: &str) -> Result<String> {
    let get_error = |message: String| Error::new(ErrorKind::InvalidInput, message);
    let oscillators = get_neighbours(config, &format!("{mixer}.lo"));
    let [node] = oscillators.as_slice() else {
        return Err(get_error(format!(
            "the 'lo' of the mixer '{mixer}' is wired to {} nodes; it takes the 'output' of \
             one local oscillator",
            oscillators.len()
        )));
    };
    let oscillator = node.strip_suffix(".output").filter(|name| {
        let description = config.hardware_description.get(*name);
        matches!(description, Some(InstrumentDescription::LocalOscillator(_)))
    });
    let Some(oscillator) = oscillator else {
        return Err(get_error(format!(
            "the 'lo' of the mixer '{mixer}' is wired to '{node}', which is not the 'output' \
             of a LocalOscillator of the hardware description"
        )));
    };
    Ok(oscillator.to_owned())
}

/// The channels a port is wired to, straight or through an IQ mixer: the output first, or the
/// only one. With them, the local oscillator of the mixer, if there is one.
fn get_channels(
    port: &str,
    config: &HardwareConfig,
) -> Result<(Channel, Option<Channel>, Option<String>)> {
    let (mut channels, mut oscillators) = get_wired_channels(port, config)?;
    if let [first, second, ..] = oscillators.as_slice() {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the port '{port}' is wired through the local oscillators '{first}' and \
                 '{second}'; a port takes one"
            ),
        ));
    }
    // The output first: a stable sort keeps the order of the others.
    channels.sort_by_key(|channel| !is_output(channel));
    check_channels_of_one_module(port, &channels)?;
    let mut channels = channels.into_iter();
    let Some(channel) = channels.next() else {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!("the port '{port}' was not found in the connectivity"),
        ));
    };
    Ok((channel, channels.next(), oscillators.pop()))
}

/// Every channel a port is wired to, and every local oscillator it is wired through.
fn get_wired_channels(port: &str, config: &HardwareConfig) -> Result<(Vec<Channel>, Vec<String>)> {
    let mut channels = Vec::new();
    let mut oscillators: Vec<String> = Vec::new();
    for neighbour in get_neighbours(config, port) {
        if let Some(mixer) = get_mixer(config, neighbour) {
            let (mixed, oscillator) = get_mixer_wiring(config, mixer)?;
            channels.extend(mixed);
            if !oscillators.contains(&oscillator) {
                oscillators.push(oscillator);
            }
            continue;
        }
        let Some(channel) = get_channel(neighbour)? else {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "the port '{port}' is wired to '{neighbour}', which is neither a channel \
                     of a cluster module nor the 'rf' of an IQMixer of the hardware \
                     description; only ports wired to a module, straight or through an IQ \
                     mixer, are supported"
                ),
            ));
        };
        channels.push(channel);
    }
    Ok((channels, oscillators))
}

/// Refuses channels of more than one module, and more than two of one.
fn check_channels_of_one_module(port: &str, channels: &[Channel]) -> Result<()> {
    let [first, .., last] = channels else {
        return Ok(());
    };
    let elsewhere = channels
        .iter()
        .find(|other| other.cluster != first.cluster || other.slot != first.slot);
    // Where all are of one module, a third channel is one too many.
    let other = match elsewhere {
        Some(other) => other,
        None if channels.len() > 2 => last,
        None => return Ok(()),
    };
    Err(Error::new(
        ErrorKind::InvalidInput,
        format!(
            "the port '{port}' is wired to '{}' of the module in slot {} and to '{}' of the one \
             in slot {}, among {} channels; a port takes one output and one input of one module",
            first.name,
            first.slot,
            other.name,
            other.slot,
            channels.len()
        ),
    ))
}

// `'a`: the module returned is borrowed from the configuration, not from the channel.
fn get_module<'a>(config: &'a HardwareConfig, channel: &Channel) -> Result<&'a ModuleDescription> {
    let cluster = get_cluster(config, &channel.cluster)?;
    cluster.modules.get(&channel.slot).ok_or_else(|| {
        Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the connectivity names module {} of '{}', which the hardware description does \
                 not have",
                channel.slot, channel.cluster
            ),
        )
    })
}

/// How many channels of each kind a module has, its digital ones aside.
struct ChannelCounts {
    complex_outputs: u32,
    real_outputs: u32,
    complex_inputs: u32,
    real_inputs: u32,
}

/// Checks that a module of this type has the channels, and that they can share a sequencer.
fn check_channels(
    module_type: ModuleType,
    channel: &Channel,
    channel_measure: Option<&Channel>,
) -> Result<()> {
    let counts = get_channel_counts(module_type, channel.slot)?;
    if module_type == ModuleType::Qtm
        && let Some(measure) = channel_measure
    {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a port is wired to both '{}' and '{}' of the QTM in slot {}; a port on a QTM \
                 is wired to one channel, which is an input or an output",
                channel.name, measure.name, channel.slot
            ),
        ));
    }
    check_has_channel(module_type, &counts, channel)?;
    if let Some(measure) = channel_measure {
        check_has_channel(module_type, &counts, measure)?;
        check_can_share_a_sequencer(channel, measure)?;
    }
    Ok(())
}

/// The channels of a module of this type, which is in `slot`.
fn get_channel_counts(module_type: ModuleType, slot: u32) -> Result<ChannelCounts> {
    // A baseband module's outputs and inputs are also real ones, one each; an RF module has
    // none.
    let (complex_outputs, real_outputs, complex_inputs, real_inputs) = match module_type {
        ModuleType::Qcm => (2, 4, 0, 0),
        ModuleType::QcmRf => (2, 0, 0, 0),
        ModuleType::Qrm => (1, 2, 1, 2),
        ModuleType::QrmRf => (1, 0, 1, 0),
        // Its eight channels are digital, each an input or an output.
        ModuleType::Qtm => (0, 0, 0, 0),
        ModuleType::Qrc | ModuleType::Qsm => {
            return Err(Error::new(
                ErrorKind::Unsupported,
                format!(
                    "the module in slot {slot} is a {module_type}; only QCM, QRM, QCM_RF, \
                     QRM_RF and QTM modules are supported"
                ),
            ));
        }
    };
    Ok(ChannelCounts {
        complex_outputs,
        real_outputs,
        complex_inputs,
        real_inputs,
    })
}

/// Checks that a module of this type, with `counts` channels, has this one.
fn check_has_channel(
    module_type: ModuleType,
    counts: &ChannelCounts,
    channel: &Channel,
) -> Result<()> {
    let count = match channel.kind {
        ChannelKind::ComplexOutput => counts.complex_outputs,
        ChannelKind::RealOutput => counts.real_outputs,
        ChannelKind::ComplexInput => counts.complex_inputs,
        ChannelKind::RealInput => counts.real_inputs,
        ChannelKind::DigitalOutput | ChannelKind::DigitalInput
            if module_type == ModuleType::Qtm =>
        {
            QTM_CHANNEL_COUNT
        }
        // A baseband module has four markers, and an RF module two that are not its switches.
        ChannelKind::DigitalOutput if is_rf(module_type) => 2,
        ChannelKind::DigitalOutput => 4,
        ChannelKind::DigitalInput => {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "'{}' is a digital input, which a QTM has; the module in slot {} is a \
                     {module_type}",
                    channel.name, channel.slot
                ),
            ));
        }
    };
    if channel.index >= count {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "the module in slot {} is a {module_type}, which has no channel '{}'",
                channel.slot, channel.name
            ),
        ));
    }
    Ok(())
}

/// Checks that two channels of a module are an output and an input, which one sequencer takes.
fn check_can_share_a_sequencer(channel: &Channel, measure: &Channel) -> Result<()> {
    let digital = [channel, measure]
        .into_iter()
        .find(|channel| channel.kind == ChannelKind::DigitalOutput);
    if let Some(digital) = digital {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a port is wired to both '{}' and '{}'; a port on '{}' is wired to nothing else",
                channel.name, measure.name, digital.name
            ),
        ));
    }
    if is_output(measure) == is_output(channel) {
        return Err(Error::new(
            ErrorKind::InvalidInput,
            format!(
                "a port is wired to both '{}' and '{}', directly or through a mixer; it takes one \
                 output and one input at most",
                channel.name, measure.name
            ),
        ));
    }
    Ok(())
}

/// Refuses the options of a module and its channels that are not implemented.
fn check_module_options(
    module: &ModuleDescription,
    channel: &Channel,
    channel_measure: Option<&Channel>,
) -> Result<()> {
    let get_unsupported = |option: &str| {
        Error::new(
            ErrorKind::Unsupported,
            format!(
                "the module in slot {} sets '{option}', which is not supported",
                channel.slot
            ),
        )
    };
    for channel in [Some(channel), channel_measure].into_iter().flatten() {
        let Some(Some(description)) = module.channels.get(&channel.name) else {
            continue;
        };
        if description.marker_debug_mode_enable {
            return Err(get_unsupported("marker_debug_mode_enable"));
        }
        if description.downconverter_freq.is_some()
            && !matches!(
                channel.kind,
                ChannelKind::ComplexOutput | ChannelKind::ComplexInput
            )
        {
            return Err(Error::new(
                ErrorKind::InvalidInput,
                format!(
                    "the channel '{}' of the module in slot {} sets 'downconverter_freq', which \
                     is of a complex channel",
                    channel.name, channel.slot
                ),
            ));
        }
        if description.distortion_correction_latency_compensation != 0 {
            return Err(get_unsupported(
                "distortion_correction_latency_compensation",
            ));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn get_config(graph: &str) -> HardwareConfig {
        let json = format!(
            r#"{{
                "hardware_description": {{
                    "cluster0": {{
                        "instrument_type": "Cluster",
                        "ref": "internal",
                        "modules": {{
                            "2": {{"instrument_type": "QCM"}},
                            "4": {{"instrument_type": "QRM"}},
                            "9": {{"instrument_type": "QTM"}}
                        }}
                    }},
                    "lo0": {{"instrument_type": "LocalOscillator", "power": 1}}
                }},
                "connectivity": {{"graph": {graph}}}
            }}"#
        );
        HardwareConfig::from_json(&json).unwrap()
    }

    fn get_port_clocks(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(port, clock)| ((*port).to_owned(), (*clock).to_owned()))
            .collect()
    }

    #[test]
    fn a_port_wired_to_an_output_and_an_input_gets_one_sequencer_for_both() {
        let config = get_config(
            r#"[["cluster0.module2.complex_output_0", "q0:mw"],
                ["cluster0.module4.complex_input_0", "q0:res"],
                ["q0:res", "cluster0.module4.complex_output_0"]]"#,
        );
        let port_clocks = get_port_clocks(&[("q0:mw", "q0.01"), ("q0:res", "q0.ro")]);

        let sequencers = assign_sequencers(&port_clocks, &config).unwrap();

        assert_eq!(sequencers.len(), 2);
        assert_eq!((sequencers[0].slot, sequencers[0].index), (2, 0));
        assert_eq!(get_connected_output_indices(&sequencers[0]), [0, 1]);
        assert_eq!(get_connected_input_indices(&sequencers[0]), [] as [u32; 0]);
        assert_eq!(sequencers[1].channel.name, "complex_output_0");
        assert_eq!(
            sequencers[1].channel_measure.as_ref().unwrap().name,
            "complex_input_0"
        );
        assert_eq!(get_connected_input_indices(&sequencers[1]), [0, 1]);
    }

    #[test]
    fn a_readout_module_with_no_input_wired_reads_through_its_first_as_qblox_scheduler_does() {
        // q1:res neither acquires nor is wired to an input, and gets it all the same
        let wired_out = r#"[["cluster0.module4.complex_output_0", ["q0:res", "q1:res"]],
            ["cluster0.module2.complex_output_0", "q0:mw"]]"#;
        let port_clocks =
            get_port_clocks(&[("q0:mw", "q0.01"), ("q1:res", "q1.ro"), ("q0:res", "q0.ro")]);

        let sequencers = assign_sequencers(&port_clocks, &get_config(wired_out)).unwrap();

        let read: Vec<(&str, Option<&str>, Vec<u32>)> = sequencers
            .iter()
            .map(|sequencer| {
                (
                    sequencer.port.as_str(),
                    sequencer.channel_measure.as_ref().map(|c| c.name.as_str()),
                    get_connected_input_indices(sequencer),
                )
            })
            .collect();
        assert_eq!(
            read,
            [
                ("q0:mw", None, vec![]),
                ("q0:res", Some("complex_input_0"), vec![0, 1]),
                ("q1:res", Some("complex_input_0"), vec![0, 1]),
            ]
        );

        // a port wired to the input alone leaves the others' unwired
        let wired_in = r#"[["cluster0.module4.complex_output_0", "q0:res"],
            ["cluster0.module4.complex_input_0", "q1:res"]]"#;
        let port_clocks = get_port_clocks(&[("q0:res", "q0.ro"), ("q1:res", "q1.ro")]);

        let sequencers = assign_sequencers(&port_clocks, &get_config(wired_in)).unwrap();

        assert!(sequencers.iter().all(|s| s.channel_measure.is_none()));
    }

    #[test]
    fn sequencers_of_a_module_are_numbered_by_port_and_clock() {
        let config = get_config(
            r#"[["cluster0.module2.complex_output_0", ["q1:mw", "q0:mw"]],
                ["cluster0.module2.complex_output_1", "q0:fl"]]"#,
        );
        let port_clocks = get_port_clocks(&[
            ("q1:mw", "q1.01"),
            ("q0:mw", "q0.12"),
            ("q0:mw", "q0.01"),
            ("q0:fl", "cl0.baseband"),
        ]);

        let sequencers = assign_sequencers(&port_clocks, &config).unwrap();

        let order: Vec<(u32, &str, &str)> = sequencers
            .iter()
            .map(|sequencer| {
                (
                    sequencer.index,
                    sequencer.port.as_str(),
                    sequencer.clock.as_str(),
                )
            })
            .collect();
        assert_eq!(
            order,
            [
                (0, "q0:fl", "cl0.baseband"),
                (1, "q0:mw", "q0.01"),
                (2, "q0:mw", "q0.12"),
                (3, "q1:mw", "q1.01")
            ]
        );
        assert_eq!(get_connected_output_indices(&sequencers[0]), [2, 3]);
    }

    #[test]
    fn a_port_that_is_not_wired_is_invalid_input() {
        let config = get_config(r#"[["cluster0.module2.complex_output_0", "q0:mw"]]"#);

        let error =
            assign_sequencers(&get_port_clocks(&[("q9:mw", "q9.01")]), &config).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
        assert!(error.message.contains("q9:mw"), "{}", error.message);
    }

    #[test]
    fn wiring_that_cannot_be_is_invalid_input() {
        let graphs = [
            // No module in the slot.
            r#"[["cluster0.module3.complex_output_0", "q0:mw"]]"#,
            // A control module has no input, and a readout module one output.
            r#"[["cluster0.module2.complex_input_0", "q0:mw"]]"#,
            r#"[["cluster0.module2.real_input_0", "q0:mw"]]"#,
            r#"[["cluster0.module4.real_input_2", "q0:mw"]]"#,
            r#"[["cluster0.module4.real_input_0", "q0:mw"], ["cluster0.module4.real_input_1", "q0:mw"]]"#,
            r#"[["cluster0.module4.complex_output_1", "q0:mw"]]"#,
            // Two modules, and two outputs, for one port.
            r#"[["cluster0.module2.complex_output_0", "q0:mw"], ["cluster0.module4.complex_input_0", "q0:mw"]]"#,
            r#"[["cluster0.module2.complex_output_0", "q0:mw"], ["cluster0.module2.complex_output_1", "q0:mw"]]"#,
            // No such cluster.
            r#"[["cluster1.module2.complex_output_0", "q0:mw"]]"#,
            // A digital input is of a QTM.
            r#"[["cluster0.module4.digital_input_0", "q0:mw"]]"#,
        ];
        for graph in graphs {
            let error =
                assign_sequencers(&get_port_clocks(&[("q0:mw", "q0.01")]), &get_config(graph))
                    .unwrap_err();

            assert_eq!(
                error.kind,
                ErrorKind::InvalidInput,
                "{graph}: {}",
                error.message
            );
        }
    }

    #[test]
    fn wiring_that_is_not_implemented_is_unsupported() {
        let graphs = [r#"[["lo0.output", "q0:mw"]]"#];
        for graph in graphs {
            let error =
                assign_sequencers(&get_port_clocks(&[("q0:mw", "q0.01")]), &get_config(graph))
                    .unwrap_err();

            assert_eq!(
                error.kind,
                ErrorKind::Unsupported,
                "{graph}: {}",
                error.message
            );
        }
    }

    #[test]
    fn a_seventh_port_and_clock_on_a_module_is_invalid_input() {
        let config = get_config(r#"[["cluster0.module2.complex_output_0", "q0:mw"]]"#);
        let clocks: Vec<String> = (0..7).map(|index| format!("q0.{index}")).collect();
        let port_clocks: Vec<(String, String)> = clocks
            .iter()
            .map(|clock| ("q0:mw".to_owned(), clock.clone()))
            .collect();

        let error = assign_sequencers(&port_clocks, &config).unwrap_err();

        assert_eq!(error.kind, ErrorKind::InvalidInput);
    }
}
