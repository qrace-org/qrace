// This code is part of rfqontrol.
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

//! The trigger network of a cluster: the thresholded results that sequencers send to its
//! addresses, and how each sequencer counts them to play on a condition.

use std::collections::VecDeque;

/// The addresses of the network, 1 to 15.
pub(crate) const ADDRESS_COUNT: usize = 15;
/// How long after an acquisition ends its result is counted, in ns: what `qblox-scheduler`
/// waits for.
pub(crate) const TRIGGER_DELAY: i64 = 364;

/// A result that a sequencer sent, when it is counted and at which address, 1 to 15.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Trigger {
    pub(crate) time: i64,
    pub(crate) address: u8,
}

/// The triggers of a run that are known: every one counted until `known_until`, in time order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Network {
    pub(crate) known_until: i64,
    pub(crate) triggers: Vec<Trigger>,
}

impl Network {
    /// A network whose triggers are all known: none, if none are given.
    #[cfg(test)]
    pub(crate) fn get_complete(mut triggers: Vec<Trigger>) -> Self {
        triggers.sort_by_key(|trigger| trigger.time);
        Self {
            known_until: i64::MAX,
            triggers,
        }
    }

    /// Adds the triggers counted after what was known until `known_until`, which are all of them.
    pub(crate) fn add(&mut self, mut triggers: Vec<Trigger>, known_until: i64) {
        triggers.sort_by_key(|trigger| trigger.time);
        self.triggers.extend(triggers);
        self.known_until = known_until;
    }
}

/// What a sequencer plays on: the addresses, bit n - 1 for address n, how they are joined, and
/// how long an instruction lasts that is not played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Condition {
    pub(crate) mask: u32,
    pub(crate) operator: u32,
    pub(crate) else_duration: u32,
}

/// How a sequencer counts the triggers of an address: how many make it hold, and whether that
/// is inverted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Counting {
    pub(crate) threshold: u32,
    pub(crate) is_inverted: bool,
}

impl Default for Counting {
    fn default() -> Self {
        Self {
            threshold: 1,
            is_inverted: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum LatchEvent {
    Enable(bool),
    Reset,
}

/// The counters of a sequencer, one for each address. They count while their latch is enabled,
/// and `latch_rst` sets them to 0. A trigger counted at the time of an event is counted before it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Counters {
    counts: [u32; ADDRESS_COUNT],
    is_enabled: bool,
    /// The first trigger of the network not counted yet.
    next_trigger: usize,
    /// What the program did to the latch and was not applied yet, in time order.
    events: VecDeque<(i64, LatchEvent)>,
}

impl Counters {
    /// Switches the latch on or off at a time.
    pub(crate) fn enable(&mut self, time: i64, is_enabled: bool) {
        self.events
            .push_back((time, LatchEvent::Enable(is_enabled)));
    }

    /// Sets the counts to 0 at a time.
    pub(crate) fn reset(&mut self, time: i64) {
        self.events.push_back((time, LatchEvent::Reset));
    }

    /// Whether a condition holds at a time; `None` if the network does not know yet.
    pub(crate) fn is_met(
        &mut self,
        network: &Network,
        time: i64,
        condition: Condition,
        counting: &[Counting; ADDRESS_COUNT],
    ) -> Option<bool> {
        if time > network.known_until {
            return None;
        }
        self.count_until(network, time);
        let mut selected_count = 0;
        let mut held_count = 0;
        for (index, counting) in counting.iter().enumerate() {
            if condition.mask & (1 << index) == 0 {
                continue;
            }
            selected_count += 1;
            let is_held = (self.counts[index] >= counting.threshold) != counting.is_inverted;
            held_count += u32::from(is_held);
        }
        Some(is_joined(condition.operator, held_count, selected_count))
    }

    /// Counts the triggers and applies the events until a time, both in time order.
    fn count_until(&mut self, network: &Network, time: i64) {
        loop {
            let trigger = network
                .triggers
                .get(self.next_trigger)
                .filter(|trigger| trigger.time <= time);
            let event = self.events.front().filter(|(at, _)| *at <= time);
            match (trigger, event) {
                (Some(trigger), Some((at, _))) if trigger.time <= *at => self.count(*trigger),
                (_, Some(&(_, event))) => {
                    self.events.pop_front();
                    match event {
                        LatchEvent::Enable(is_enabled) => self.is_enabled = is_enabled,
                        LatchEvent::Reset => self.counts = [0; ADDRESS_COUNT],
                    }
                }
                (Some(trigger), None) => self.count(*trigger),
                (None, None) => return,
            }
        }
    }

    /// Counts one trigger at its address, if the latch is enabled.
    fn count(&mut self, trigger: Trigger) {
        self.next_trigger += 1;
        // Address 0 wraps to an index beyond the last, and is not counted.
        let index = usize::from(trigger.address).wrapping_sub(1);
        if self.is_enabled && index < ADDRESS_COUNT {
            self.counts[index] = self.counts[index].saturating_add(1);
        }
    }
}

/// What the operator of `set_cond` makes of how many of the selected addresses hold.
fn is_joined(operator: u32, held_count: u32, selected_count: u32) -> bool {
    match operator {
        // OR, NOR, AND, NAND, XOR and XNOR, in the order Q1 numbers them.
        0 => held_count > 0,
        1 => held_count == 0,
        2 => held_count == selected_count,
        3 => held_count < selected_count,
        4 => !held_count.is_multiple_of(2),
        5 => held_count.is_multiple_of(2),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_COUNTED: [Counting; ADDRESS_COUNT] = [Counting {
        threshold: 1,
        is_inverted: false,
    }; ADDRESS_COUNT];

    fn get_network(triggers: &[(i64, u8)]) -> Network {
        let triggers = triggers
            .iter()
            .map(|&(time, address)| Trigger { time, address });
        Network::get_complete(triggers.collect())
    }

    fn get_condition(mask: u32, operator: u32) -> Condition {
        Condition {
            mask,
            operator,
            else_duration: 4,
        }
    }

    #[test]
    fn a_trigger_is_counted_only_while_the_latch_is_enabled_and_until_it_is_reset() {
        let network = get_network(&[(10, 1), (30, 1), (50, 1)]);
        let mut counters = Counters::default();
        counters.enable(20, true);
        counters.reset(40);
        let condition = get_condition(1, 0);
        assert_eq!(
            counters.is_met(&network, 25, condition, &ALL_COUNTED),
            Some(false)
        );
        assert_eq!(
            counters.is_met(&network, 30, condition, &ALL_COUNTED),
            Some(true)
        );
        assert_eq!(
            counters.is_met(&network, 45, condition, &ALL_COUNTED),
            Some(false)
        );
        assert_eq!(
            counters.is_met(&network, 50, condition, &ALL_COUNTED),
            Some(true)
        );
    }

    #[test]
    fn a_condition_joins_the_addresses_of_its_mask_by_its_operator() {
        let network = get_network(&[(1, 1), (1, 3)]);
        let is_met = |mask, operator| {
            let mut counters = Counters::default();
            counters.enable(0, true);
            let condition = get_condition(mask, operator);
            counters.is_met(&network, 10, condition, &ALL_COUNTED)
        };
        assert_eq!(is_met(0b011, 0), Some(true));
        assert_eq!(is_met(0b011, 1), Some(false));
        assert_eq!(is_met(0b011, 2), Some(false));
        assert_eq!(is_met(0b101, 2), Some(true));
        assert_eq!(is_met(0b011, 3), Some(true));
        assert_eq!(is_met(0b101, 4), Some(false));
        assert_eq!(is_met(0b111, 4), Some(false));
        assert_eq!(is_met(0b001, 4), Some(true));
        assert_eq!(is_met(0b101, 5), Some(true));
    }

    #[test]
    fn a_count_holds_from_its_threshold_unless_it_is_inverted() {
        let network = get_network(&[(1, 2), (5, 2)]);
        let mut counting = ALL_COUNTED;
        let is_met = |counting: &[Counting; ADDRESS_COUNT]| {
            let mut counters = Counters::default();
            counters.enable(0, true);
            counters.is_met(&network, 10, get_condition(0b10, 0), counting)
        };
        counting[1].threshold = 2;
        assert_eq!(is_met(&counting), Some(true));
        counting[1].threshold = 3;
        assert_eq!(is_met(&counting), Some(false));
        counting[1].is_inverted = true;
        assert_eq!(is_met(&counting), Some(true));
    }

    #[test]
    fn a_condition_after_what_the_network_knows_is_not_decided() {
        let mut network = Network::default();
        let mut counters = Counters::default();
        let condition = get_condition(1, 0);
        assert_eq!(
            counters.is_met(&network, 0, condition, &ALL_COUNTED),
            Some(false)
        );
        assert_eq!(counters.is_met(&network, 1, condition, &ALL_COUNTED), None);
        network.add(
            vec![Trigger {
                time: 1,
                address: 1,
            }],
            100,
        );
        counters.enable(0, true);
        assert_eq!(
            counters.is_met(&network, 2, condition, &ALL_COUNTED),
            Some(true)
        );
    }
}
