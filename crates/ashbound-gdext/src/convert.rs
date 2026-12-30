//! Small helpers that convert core values to Godot dictionaries.

use godot::prelude::*;

pub fn s(v: &str) -> Variant {
    Variant::from(v)
}

pub fn n(v: i64) -> Variant {
    Variant::from(v)
}

pub fn f(v: f64) -> Variant {
    Variant::from(v)
}

pub fn b(v: bool) -> Variant {
    Variant::from(v)
}

/// A dictionary from a list of (key, value) pairs.
pub fn dict(pairs: Vec<(&str, Variant)>) -> VarDictionary {
    let mut d = VarDictionary::new();
    for (k, v) in pairs {
        d.set(k, &v);
    }
    d
}

pub fn array(items: Vec<Variant>) -> VarArray {
    let mut a = VarArray::new();
    for v in items {
        a.push(&v);
    }
    a
}

