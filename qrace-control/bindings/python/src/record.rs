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

//! The frozen classes that hold a Rust value, and how their fields cross to Python and back.
//!
//! A class is made by keyword, as `Transmon(frequency=4.8e9, ...)`, by `replace`, or read by
//! `from_dict`, and each way runs Rust's own check before it exists. A value of the wrong Python
//! type, or a keyword the class does not have, is a `TypeError`; a value Rust refuses is an
//! `ControlError` of the kind `INVALID_INPUT`. What `from_dict` reads is a document, so anything
//! wrong in it is the latter.
//!
//! Two classes are equal if their fields are, where NaN equals NaN and -0.0 equals 0.0, and equal
//! classes have equal hashes.

use std::collections::BTreeMap;
use std::fmt::Display;
use std::hash::{DefaultHasher, Hash, Hasher};

use pyo3::exceptions::PyTypeError;
use pyo3::prelude::*;
use pyo3::types::{
    PyBool, PyBytes, PyComplex, PyDict, PyInt, PyList, PyMapping, PyString, PyTuple,
};
use qrace_control::schedule::Complex64;
use serde_json::{Number, Value};

use crate::error::get_invalid_input_err;

/// Where a value is, as a message names it, and whether it was read from a document.
#[derive(Clone)]
pub(crate) struct Place {
    name: String,
    is_read: bool,
}

impl Place {
    pub(crate) fn new(name: impl Into<String>, is_read: bool) -> Self {
        Self {
            name: name.into(),
            is_read,
        }
    }

    /// An argument of a function, by its name.
    pub(crate) fn argument(name: &str) -> Self {
        Self::new(format!("'{name}'"), false)
    }

    pub(crate) fn is_read(&self) -> bool {
        self.is_read
    }

    fn field(&self, field: &str) -> Self {
        Self::new(format!("{}.{field}", self.name), self.is_read)
    }

    fn item(&self, key: impl Display) -> Self {
        Self::new(format!("{}[{key}]", self.name), self.is_read)
    }

    /// A value of the wrong type: a `TypeError`, or an invalid input in a document.
    pub(crate) fn get_type_err(&self, expected: &str, value: &Bound<'_, PyAny>) -> PyErr {
        let found = match value.get_type().name() {
            Ok(name) => name.to_string(),
            Err(_) => "?".to_owned(),
        };
        let message = format!("{} must be {expected}, not {found}", self.name);
        if self.is_read {
            get_invalid_input_err(&message)
        } else {
            PyTypeError::new_err(message)
        }
    }

    /// A value that Rust refuses.
    pub(crate) fn get_value_err(&self, fault: &str) -> PyErr {
        get_invalid_input_err(&format!("{} {fault}", self.name))
    }
}

/// A value that is a field of a class: how it is read from Python, and given to it.
///
/// A trait: each type that can be a field says below how it does these.
pub(crate) trait Field: Sized {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self>;

    /// What the class's attribute returns.
    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>>;

    /// What `to_dict` gives: dicts, lists, numbers, text and the values of enums.
    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        self.to_object(py)
    }

    fn is_same(&self, other: &Self) -> bool;

    fn hash_into(&self, state: &mut DefaultHasher);
}

/// A value of a type from an argument of a function, which a message names.
pub(crate) fn get_argument<T: Field>(value: &Bound<'_, PyAny>, name: &str) -> PyResult<T> {
    T::from_py(value, &Place::argument(name))
}

/// As `get_argument`, of an argument that may be left out: None if it is.
pub(crate) fn get_optional_argument<T: Field>(
    value: Option<&Bound<'_, PyAny>>,
    name: &str,
) -> PyResult<Option<T>> {
    match value {
        Some(value) => Ok(Some(get_argument(value, name)?)),
        None => Ok(None),
    }
}

pub(crate) fn get_hash<T: Field>(value: &T) -> u64 {
    let mut state = DefaultHasher::new();
    value.hash_into(&mut state);
    state.finish()
}

/// `Name(field=value, ...)`, of the attributes of a class.
pub(crate) fn get_repr(record: &Bound<'_, PyAny>, fields: &[&str]) -> PyResult<String> {
    let name = record.get_type().name()?;
    let mut parts = Vec::new();
    for field in fields {
        let value = record.getattr(*field)?.repr()?;
        parts.push(format!("{field}={value}"));
    }
    Ok(format!("{name}({})", parts.join(", ")))
}

/// The keywords a class is made with, or the fields of a document, which refuses one it does
/// not have before any is read.
pub(crate) struct Fields<'py> {
    values: Option<Bound<'py, PyMapping>>,
    place: Place,
}

impl<'py> Fields<'py> {
    pub(crate) fn new(
        values: Option<&Bound<'py, PyAny>>,
        place: &Place,
        names: &[&str],
    ) -> PyResult<Self> {
        let values = match values {
            Some(values) => Some(get_mapping(values, place)?),
            None => None,
        };
        if let Some(values) = &values {
            check_keys(values, place, names)?;
        }
        Ok(Self {
            values,
            place: place.clone(),
        })
    }

    /// The field of a name, or what `fallback` gives if it is not given.
    pub(crate) fn take<T: Field>(
        &self,
        name: &str,
        fallback: impl FnOnce() -> Option<T>,
    ) -> PyResult<T> {
        if let Some(value) = self.find(name)? {
            return T::from_py(&value, &self.place.field(name));
        }
        match fallback() {
            Some(value) => Ok(value),
            None => Err(self.get_missing_err(name)),
        }
    }

    /// The value given for a name, if one is.
    fn find(&self, name: &str) -> PyResult<Option<Bound<'py, PyAny>>> {
        match &self.values {
            Some(values) if values.contains(name)? => Ok(Some(values.get_item(name)?)),
            _ => Ok(None),
        }
    }

    /// The error for a field that was not given.
    fn get_missing_err(&self, name: &str) -> PyErr {
        if self.place.is_read {
            self.place.get_value_err(&format!("lacks '{name}'"))
        } else {
            PyTypeError::new_err(format!(
                "{}() missing required keyword argument '{name}'",
                self.place.name
            ))
        }
    }
}

/// Makes a frozen class that holds a Rust struct: keyword construction, an attribute for each
/// field, `to_dict`, `from_dict`, `replace`, equality, a hash, `repr` and pickling.
///
/// Each field is listed by its Rust name, with the default it has when it is left out, if any.
/// `check` is Rust's check of the value, which may also put it in the form Rust keeps. Each
/// `reader` is a class method that reads one from its argument.
macro_rules! record {
    (
        $(#[$attribute:meta])*
        $class:ident($rust:ident) in $module:literal {
            $($field:ident $(= $default:expr)?),* $(,)?
        }
        $(check |$value:ident| $check:expr;)?
        $(reader $method:ident($argument:ident: $type:ty) => $reader:expr;)*
    ) => {
        $(#[$attribute])*
        #[pyo3::pyclass(module = $module, frozen)]
        #[derive(Clone)]
        pub(crate) struct $class {
            pub(crate) inner: $rust,
        }

        // A class with no fields uses none of what one with fields is made of.
        #[allow(unused_variables, unused_imports)]
        impl $class {
            const FIELDS: &'static [&'static str] = &[$(stringify!($field)),*];

            /// The value of the fields given, with those of `base`, or the defaults, for the rest.
            pub(crate) fn build(
                values: Option<&pyo3::Bound<'_, pyo3::PyAny>>,
                base: Option<&$rust>,
                place: &$crate::record::Place,
            ) -> pyo3::PyResult<$rust> {
                let fields = $crate::record::Fields::new(values, place, Self::FIELDS)?;
                #[allow(unused_mut)]
                let mut inner = $rust {
                    $($field: fields.take(stringify!($field), || {
                        base.map(|base| base.$field.clone()) $(.or_else(|| Some($default)))?
                    })?,)*
                };
                $(
                    let $value = &mut inner;
                    $check?;
                )?
                Ok(inner)
            }

            fn get_dict<'py>(
                inner: &$rust,
                py: pyo3::Python<'py>,
            ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::types::PyDict>> {
                use pyo3::types::PyDictMethods;
                let dict = pyo3::types::PyDict::new(py);
                $(dict.set_item(
                    stringify!($field),
                    $crate::record::Field::to_plain(&inner.$field, py)?,
                )?;)*
                Ok(dict)
            }
        }

        impl $crate::record::Field for $rust {
            fn from_py(
                value: &pyo3::Bound<'_, pyo3::PyAny>,
                place: &$crate::record::Place,
            ) -> pyo3::PyResult<Self> {
                use pyo3::types::PyAnyMethods;
                if let Ok(record) = value.cast::<$class>() {
                    return Ok(record.get().inner.clone());
                }
                if place.is_read() && value.is_instance_of::<pyo3::types::PyMapping>() {
                    return $class::build(Some(value), None, place);
                }
                Err(place.get_type_err(stringify!($class), value))
            }

            fn to_object<'py>(
                &self,
                py: pyo3::Python<'py>,
            ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
                let record = $class { inner: self.clone() };
                Ok(pyo3::Bound::new(py, record)?.into_any())
            }

            fn to_plain<'py>(
                &self,
                py: pyo3::Python<'py>,
            ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
                Ok($class::get_dict(self, py)?.into_any())
            }

            fn is_same(&self, _other: &Self) -> bool {
                true $(&& $crate::record::Field::is_same(&self.$field, &_other.$field))*
            }

            fn hash_into(&self, _state: &mut std::hash::DefaultHasher) {
                $($crate::record::Field::hash_into(&self.$field, _state);)*
            }
        }

        #[pyo3::pymethods]
        // As above.
        #[allow(unused_variables, unused_imports)]
        impl $class {
            #[new]
            #[pyo3(signature = (**fields))]
            fn new(fields: Option<&pyo3::Bound<'_, pyo3::types::PyDict>>) -> pyo3::PyResult<Self> {
                let place = $crate::record::Place::new(stringify!($class), false);
                let inner = Self::build(fields.map(|fields| fields.as_any()), None, &place)?;
                Ok(Self { inner })
            }

            $(
                #[getter]
                fn $field<'py>(
                    &self,
                    py: pyo3::Python<'py>,
                ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::PyAny>> {
                    $crate::record::Field::to_object(&self.inner.$field, py)
                }
            )*

            /// Its fields as plain values: dicts, lists, numbers, text and the values of enums.
            fn to_dict<'py>(
                &self,
                py: pyo3::Python<'py>,
            ) -> pyo3::PyResult<pyo3::Bound<'py, pyo3::types::PyDict>> {
                Self::get_dict(&self.inner, py)
            }

            /// Reads one from plain values, as `to_dict` gives them.
            #[classmethod]
            fn from_dict(
                _class: &pyo3::Bound<'_, pyo3::types::PyType>,
                data: &pyo3::Bound<'_, pyo3::PyAny>,
            ) -> pyo3::PyResult<Self> {
                $crate::record::check_mapping(data, stringify!($class))?;
                let place = $crate::record::Place::new(stringify!($class), true);
                let inner = Self::build(Some(data), None, &place)?;
                Ok(Self { inner })
            }

            /// A copy with the fields given changed, checked again.
            #[pyo3(signature = (**changes))]
            fn replace(
                &self,
                changes: Option<&pyo3::Bound<'_, pyo3::types::PyDict>>,
            ) -> pyo3::PyResult<Self> {
                let place = $crate::record::Place::new(stringify!($class), false);
                let changes = changes.map(|changes| changes.as_any());
                let inner = Self::build(changes, Some(&self.inner), &place)?;
                Ok(Self { inner })
            }

            fn __eq__(&self, other: &pyo3::Bound<'_, Self>) -> bool {
                $crate::record::Field::is_same(&self.inner, &other.get().inner)
            }

            fn __hash__(&self) -> u64 {
                $crate::record::get_hash(&self.inner)
            }

            fn __repr__(slf: &pyo3::Bound<'_, Self>) -> pyo3::PyResult<String> {
                $crate::record::get_repr(slf.as_any(), Self::FIELDS)
            }

            $(
                /// Reads one, and checks it as it reads.
                #[classmethod]
                fn $method(
                    _class: &pyo3::Bound<'_, pyo3::types::PyType>,
                    py: pyo3::Python<'_>,
                    $argument: $type,
                ) -> pyo3::PyResult<Self> {
                    let inner = ($reader)(py, $argument)?;
                    Ok(Self { inner })
                }
            )*

            /// What pickling and copying make it again with: its fields, by keyword.
            fn __getnewargs_ex__<'py>(
                &self,
                py: pyo3::Python<'py>,
            ) -> pyo3::PyResult<(
                pyo3::Bound<'py, pyo3::types::PyTuple>,
                pyo3::Bound<'py, pyo3::types::PyDict>,
            )> {
                use pyo3::types::PyDictMethods;
                let fields = pyo3::types::PyDict::new(py);
                $(fields.set_item(
                    stringify!($field),
                    $crate::record::Field::to_object(&self.inner.$field, py)?,
                )?;)*
                Ok((pyo3::types::PyTuple::empty(py), fields))
            }
        }
    };
}

pub(crate) use record;

/// Refuses what is not a mapping where one is read.
pub(crate) fn check_mapping(data: &Bound<'_, PyAny>, class: &str) -> PyResult<()> {
    if data.is_instance_of::<PyMapping>() {
        return Ok(());
    }
    let found = data.get_type().name()?;
    Err(PyTypeError::new_err(format!(
        "{class}.from_dict takes a mapping, not {found}"
    )))
}

/// The mapping that the keywords or the fields of a document are.
fn get_mapping<'py>(values: &Bound<'py, PyAny>, place: &Place) -> PyResult<Bound<'py, PyMapping>> {
    match values.cast::<PyMapping>() {
        Ok(mapping) => Ok(mapping.clone()),
        Err(_) => Err(place.get_type_err("a mapping", values)),
    }
}

/// Refuses a key that is not one of the names.
fn check_keys(values: &Bound<'_, PyMapping>, place: &Place, names: &[&str]) -> PyResult<()> {
    for key in values.keys()?.iter() {
        let key = key.extract::<String>().unwrap_or_else(|_| key.to_string());
        if names.contains(&key.as_str()) {
            continue;
        }
        return Err(if place.is_read {
            place.get_value_err(&format!("has no '{key}'; it has {}", names.join(", ")))
        } else {
            PyTypeError::new_err(format!(
                "{}() got an unexpected keyword argument '{key}'",
                place.name
            ))
        });
    }
    Ok(())
}

fn hash_float(value: f64, state: &mut DefaultHasher) {
    let bits = if value.is_nan() {
        f64::NAN.to_bits()
    } else if value == 0.0 {
        0
    } else {
        value.to_bits()
    };
    bits.hash(state);
}

fn is_same_float(value: f64, other: f64) -> bool {
    value == other || (value.is_nan() && other.is_nan())
}

impl Field for f64 {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        if value.is_instance_of::<PyBool>() {
            return Err(place.get_type_err("a number", value));
        }
        value
            .extract()
            .map_err(|_| place.get_type_err("a number", value))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(self.into_pyobject(py)?.into_any())
    }

    fn is_same(&self, other: &Self) -> bool {
        is_same_float(*self, *other)
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        hash_float(*self, state);
    }
}

impl Field for Complex64 {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        if let Ok(number) = value.cast::<PyComplex>() {
            return Ok(Self::new(number.real(), number.imag()));
        }
        f64::from_py(value, place)
            .map(|real| Self::new(real, 0.0))
            .map_err(|_| place.get_type_err("a complex number", value))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(PyComplex::from_doubles(py, self.re, self.im).into_any())
    }

    fn is_same(&self, other: &Self) -> bool {
        is_same_float(self.re, other.re) && is_same_float(self.im, other.im)
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        hash_float(self.re, state);
        hash_float(self.im, state);
    }
}

impl Field for bool {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        value
            .cast::<PyBool>()
            .map(|value| value.is_true())
            .map_err(|_| place.get_type_err("a bool", value))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(PyBool::new(py, *self).to_owned().into_any())
    }

    fn is_same(&self, other: &Self) -> bool {
        self == other
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        self.hash(state);
    }
}

impl Field for String {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        value
            .cast::<PyString>()
            .map_err(|_| place.get_type_err("a str", value))?
            .to_str()
            .map(str::to_owned)
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(PyString::new(py, self).into_any())
    }

    fn is_same(&self, other: &Self) -> bool {
        self == other
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        self.hash(state);
    }
}

/// Whole numbers: an `int`, not a `bool`, in the range of the type.
macro_rules! whole_numbers {
    ($($type:ty),*) => {$(
        impl Field for $type {
            fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
                if value.is_instance_of::<PyBool>() || !value.is_instance_of::<PyInt>() {
                    return Err(place.get_type_err("an int", value));
                }
                value.extract().map_err(|_| {
                    place.get_value_err(&format!(
                        "is {value}, and must be from {} to {}",
                        <$type>::MIN,
                        <$type>::MAX
                    ))
                })
            }

            fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
                Ok(self.into_pyobject(py)?.into_any())
            }

            fn is_same(&self, other: &Self) -> bool {
                self == other
            }

            fn hash_into(&self, state: &mut DefaultHasher) {
                self.hash(state);
            }
        }
    )*};
}

whole_numbers!(u8, u16, u32, u64, usize, i32, i64);

impl<T: Field> Field for Option<T> {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        if value.is_none() {
            return Ok(None);
        }
        T::from_py(value, place).map(Some)
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Some(value) => value.to_object(py),
            None => Ok(py.None().into_bound(py)),
        }
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        match self {
            Some(value) => value.to_plain(py),
            None => Ok(py.None().into_bound(py)),
        }
    }

    fn is_same(&self, other: &Self) -> bool {
        match (self, other) {
            (Some(value), Some(other)) => value.is_same(other),
            (None, None) => true,
            _ => false,
        }
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        self.is_some().hash(state);
        if let Some(value) = self {
            value.hash_into(state);
        }
    }
}

/// The items of a sequence: a list, a tuple or another iterable, but not text or a mapping.
fn get_items<'py>(value: &Bound<'py, PyAny>, place: &Place) -> PyResult<Vec<Bound<'py, PyAny>>> {
    let is_sequence = !(value.is_instance_of::<PyString>()
        || value.is_instance_of::<PyBytes>()
        || value.is_instance_of::<PyMapping>());
    if is_sequence && let Ok(items) = value.try_iter() {
        return items.collect();
    }
    Err(place.get_type_err("a sequence", value))
}

impl<T: Field> Field for Vec<T> {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        let items = get_items(value, place)?;
        (items.iter().enumerate())
            .map(|(index, item)| T::from_py(item, &place.item(index)))
            .collect()
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let items = self
            .iter()
            .map(|item| item.to_object(py))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(PyTuple::new(py, items)?.into_any())
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let items = self
            .iter()
            .map(|item| item.to_plain(py))
            .collect::<PyResult<Vec<_>>>()?;
        Ok(PyList::new(py, items)?.into_any())
    }

    fn is_same(&self, other: &Self) -> bool {
        self.len() == other.len() && self.iter().zip(other).all(|(a, b)| a.is_same(b))
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        self.len().hash(state);
        self.iter().for_each(|item| item.hash_into(state));
    }
}

impl<T: Field> Field for [T; 2] {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        let items: Vec<T> = Vec::from_py(value, place)?;
        let count = items.len();
        items
            .try_into()
            .map_err(|_| place.get_value_err(&format!("has {count} values, and must have 2")))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let [first, second] = self;
        Ok(PyTuple::new(py, [first.to_object(py)?, second.to_object(py)?])?.into_any())
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let [first, second] = self;
        Ok(PyList::new(py, [first.to_plain(py)?, second.to_plain(py)?])?.into_any())
    }

    fn is_same(&self, other: &Self) -> bool {
        self[0].is_same(&other[0]) && self[1].is_same(&other[1])
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        self.iter().for_each(|item| item.hash_into(state));
    }
}

impl<K: Field + Ord, V: Field> Field for BTreeMap<K, V> {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        let mapping = value
            .cast::<PyMapping>()
            .map_err(|_| place.get_type_err("a mapping", value))?;
        let mut map = Self::new();
        for item in mapping.items()?.iter() {
            let (key, item): (Bound<'_, PyAny>, Bound<'_, PyAny>) = item.extract()?;
            let key_place = Place::new(format!("a key of {}", place.name), place.is_read);
            let item_place = place.item(key.repr()?);
            map.insert(
                K::from_py(&key, &key_place)?,
                V::from_py(&item, &item_place)?,
            );
        }
        Ok(map)
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let dict = PyDict::new(py);
        for (key, value) in self {
            dict.set_item(key.to_object(py)?, value.to_object(py)?)?;
        }
        Ok(dict.into_any())
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        let dict = PyDict::new(py);
        for (key, value) in self {
            dict.set_item(key.to_plain(py)?, value.to_plain(py)?)?;
        }
        Ok(dict.into_any())
    }

    fn is_same(&self, other: &Self) -> bool {
        if self.len() != other.len() {
            return false;
        }
        // Both are sorted by key, so equal maps meet key by key.
        for ((key, value), (other_key, other_value)) in self.iter().zip(other) {
            if !(key.is_same(other_key) && value.is_same(other_value)) {
                return false;
            }
        }
        true
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        self.len().hash(state);
        for (key, value) in self {
            key.hash_into(state);
            value.hash_into(state);
        }
    }
}

/// A `Box` is a pointer that owns what it points to, which Rust needs where a type holds one
/// of its own kind, as an operation that is a loop of an operation does.
impl<T: Field> Field for Box<T> {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        T::from_py(value, place).map(Box::new)
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        (**self).to_object(py)
    }

    fn to_plain<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        (**self).to_plain(py)
    }

    fn is_same(&self, other: &Self) -> bool {
        (**self).is_same(other)
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        (**self).hash_into(state);
    }
}

/// A value a device configuration has, which a gate overrides: a number, text or a bool.
impl Field for Value {
    fn from_py(value: &Bound<'_, PyAny>, place: &Place) -> PyResult<Self> {
        let expected = "a float, an int, a str or a bool";
        if let Ok(flag) = value.cast::<PyBool>() {
            return Ok(Self::Bool(flag.is_true()));
        }
        if value.is_instance_of::<PyInt>() {
            let number: i64 = value
                .extract()
                .map_err(|_| place.get_value_err(&format!("is {value}, which is too large")))?;
            return Ok(Self::from(number));
        }
        if let Ok(text) = value.cast::<PyString>() {
            return Ok(Self::String(text.to_str()?.to_owned()));
        }
        let number = f64::from_py(value, place).map_err(|_| place.get_type_err(expected, value))?;
        let Some(finite) = Number::from_f64(number) else {
            return Err(place.get_value_err(&format!("is {number}, and must be a number")));
        };
        Ok(Self::Number(finite))
    }

    fn to_object<'py>(&self, py: Python<'py>) -> PyResult<Bound<'py, PyAny>> {
        Ok(match self {
            Self::Bool(flag) => PyBool::new(py, *flag).to_owned().into_any(),
            Self::Number(number) => match number.as_i64() {
                Some(whole) => whole.into_pyobject(py)?.into_any(),
                None => number
                    .as_f64()
                    .unwrap_or(f64::NAN)
                    .into_pyobject(py)?
                    .into_any(),
            },
            Self::String(text) => PyString::new(py, text).into_any(),
            other => PyString::new(py, &other.to_string()).into_any(),
        })
    }

    fn is_same(&self, other: &Self) -> bool {
        self == other
    }

    fn hash_into(&self, state: &mut DefaultHasher) {
        self.to_string().hash(state);
    }
}
