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

//! Arrays of values over one or more dimensions, and the parts of them that indices pick.

use crate::evaluator::values::Value;

/// Values over dimensions of some sizes, in the order a program lists them: the last index
/// changes fastest.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Array {
    pub(crate) sizes: Vec<usize>,
    pub(crate) values: Vec<Value>,
}

/// Which values of an array some indices pick: one value if it has no dimension left, and else
/// an array of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) sizes: Vec<usize>,
    /// The place among the array's values of the part's first.
    first: i64,
    /// For each dimension, how far apart in the array two values beside each other are.
    steps: Vec<i64>,
}

impl Array {
    /// A copy of the values that a part names, as an array of their own.
    pub(crate) fn get_part(&self, part: &Part) -> Array {
        let places = part.list_places();
        Array {
            sizes: part.sizes.clone(),
            values: places.iter().map(|place| self.values[*place]).collect(),
        }
    }
}

impl Part {
    /// An array of some sizes, whole.
    pub(crate) fn new(sizes: &[usize]) -> Self {
        let mut steps = vec![1; sizes.len()];
        for dimension in (1..sizes.len()).rev() {
            steps[dimension - 1] = steps[dimension] * sizes[dimension] as i64;
        }
        Self {
            sizes: sizes.to_vec(),
            first: 0,
            steps,
        }
    }

    /// Keeps one place of a dimension, which is then no dimension of the part any more.
    pub(crate) fn pick(&mut self, dimension: usize, place: usize) {
        self.first += place as i64 * self.steps[dimension];
        self.sizes.remove(dimension);
        self.steps.remove(dimension);
    }

    /// Keeps `count` places of a dimension: `first`, and each `step` after the one before.
    pub(crate) fn keep(&mut self, dimension: usize, first: usize, step: i64, count: usize) {
        self.first += first as i64 * self.steps[dimension];
        self.sizes[dimension] = count;
        // The step of one place leads nowhere, and may be as large as any number.
        if count > 1 {
            self.steps[dimension] *= step;
        }
    }

    /// The place among the array's values of each value of the part, in the part's order.
    pub(crate) fn list_places(&self) -> Vec<usize> {
        let mut places = vec![self.first];
        for (size, step) in self.sizes.iter().zip(&self.steps) {
            let mut places_so_far = Vec::with_capacity(places.len() * size);
            for place in &places {
                places_so_far.extend((0..*size as i64).map(|index| place + index * step));
            }
            places = places_so_far;
        }
        places.into_iter().map(|place| place as usize).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_has_the_places_its_indices_pick() {
        // The places of an array of 2 x 3 values are 0 1 2, and then 3 4 5.
        let whole = Part::new(&[2, 3]);
        let mut row = whole.clone();
        row.pick(0, 1);
        let mut column = whole.clone();
        column.pick(1, 2);
        let mut backwards = whole.clone();
        backwards.keep(1, 2, -2, 2);
        let mut first_row = whole.clone();
        first_row.keep(0, 0, i64::MAX, 1);
        let mut value = row.clone();
        value.pick(0, 0);

        assert_eq!(whole.list_places(), [0, 1, 2, 3, 4, 5]);
        assert_eq!(row.list_places(), [3, 4, 5]);
        assert_eq!(column.list_places(), [2, 5]);
        assert_eq!(backwards.list_places(), [2, 0, 5, 3]);
        assert_eq!(first_row.list_places(), [0, 1, 2]);
        assert_eq!((value.sizes.len(), value.list_places()), (0, vec![3]));
    }
}
