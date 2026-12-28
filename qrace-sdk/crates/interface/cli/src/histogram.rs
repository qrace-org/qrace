// This code is part of alqontrol.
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

//! Counts as text: a line for each value, with a bar as long as its count.

use alqontrol::Counts;

/// How long the bar of the largest count is.
const BAR_LENGTH: u64 = 40;
const BAR: &str = "█";

/// A line for each value of the bits: the value, how many shots gave it, and a bar.
///
/// ```text
/// 00  503  ████████████████████████████████████████
/// 11  497  ████████████████████████████████████████
/// ```
pub(crate) fn get_histogram(counts: &Counts) -> String {
    let largest = counts.values().copied().max().unwrap_or(0);
    let count_width = largest.to_string().len();
    let mut histogram = String::new();
    for (bits, count) in counts {
        let bar = BAR.repeat(get_bar_length(*count, largest));
        histogram.push_str(&format!("{bits}  {count:>count_width$}  {bar}\n"));
    }
    histogram
}

/// The length of a bar, in characters: the largest count has the whole length, and any count
/// one character at least.
fn get_bar_length(count: u64, largest: u64) -> usize {
    if largest == 0 {
        return 0;
    }
    let half = largest / 2;
    let length = (count * BAR_LENGTH + half) / largest;
    length.max(1) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bar_is_as_long_as_its_share_of_the_largest_count() {
        let counts = Counts::from([
            ("00".to_owned(), 800),
            ("01".to_owned(), 200),
            ("11".to_owned(), 1),
        ]);

        let histogram = get_histogram(&counts);

        let lines: Vec<&str> = histogram.lines().collect();
        assert_eq!(lines[0], format!("00  800  {}", BAR.repeat(40)));
        assert_eq!(lines[1], format!("01  200  {}", BAR.repeat(10)));
        assert_eq!(lines[2], format!("11    1  {BAR}"));
    }
}
