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

//! Complex numbers in JSON: a number where the imaginary part is zero, else `[real, imaginary]`.

use num_complex::Complex64;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

#[derive(Serialize, Deserialize)]
#[serde(untagged)]
enum Number {
    Real(f64),
    Complex(f64, f64),
}

pub(crate) fn serialize<S: Serializer>(
    value: &Complex64,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    get_number(*value).serialize(serializer)
}

pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
    deserializer: D,
) -> Result<Complex64, D::Error> {
    Number::deserialize(deserializer).map(get_complex)
}

/// For lists of complex numbers.
pub(crate) mod list {
    use super::{Complex64, Deserialize, Deserializer, Number, Serialize, Serializer};
    use super::{get_complex, get_number};

    pub(crate) fn serialize<S: Serializer>(
        values: &[Complex64],
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        values
            .iter()
            .map(|value| get_number(*value))
            .collect::<Vec<_>>()
            .serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Vec<Complex64>, D::Error> {
        let numbers = Vec::<Number>::deserialize(deserializer)?;
        Ok(numbers.into_iter().map(get_complex).collect())
    }
}

/// For lists of complex numbers that may be left out.
pub(crate) mod optional_list {
    use super::{Complex64, Deserialize, Deserializer, Number, Serialize, Serializer};
    use super::{get_complex, get_number};

    #[allow(clippy::ref_option)] // The signature serde's `with` calls.
    pub(crate) fn serialize<S: Serializer>(
        values: &Option<Vec<Complex64>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        values
            .as_ref()
            .map(|values| {
                values
                    .iter()
                    .map(|value| get_number(*value))
                    .collect::<Vec<_>>()
            })
            .serialize(serializer)
    }

    pub(crate) fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Vec<Complex64>>, D::Error> {
        let numbers = Option::<Vec<Number>>::deserialize(deserializer)?;
        Ok(numbers.map(|numbers| numbers.into_iter().map(get_complex).collect()))
    }
}

fn get_number(value: Complex64) -> Number {
    if value.im == 0.0 {
        Number::Real(value.re)
    } else {
        Number::Complex(value.re, value.im)
    }
}

fn get_complex(number: Number) -> Complex64 {
    match number {
        Number::Real(real) => Complex64::new(real, 0.0),
        Number::Complex(real, imaginary) => Complex64::new(real, imaginary),
    }
}
