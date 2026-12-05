use std::{
    collections::{HashMap, hash_map::Iter},
    hash::Hash,
};

/// A counter that tracks occurences of `T`.
///
/// Utilises a `HashMap` to keep count and exposes useful APIs.
pub struct Counter<T>(HashMap<T, u32>);

impl<T: Hash + Eq> Counter<T> {
    /// Constructs a new `Counter` by constructing an empty `HashMap`.
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    /// Iterate over elements. This is unordered.
    pub fn iter(&self) -> Iter<'_, T, u32> {
        self.0.iter()
    }

    /// Returns unordered `Vec` of values.
    pub fn values(&self) -> Vec<(&T, u32)> {
        self.iter().map(|(value, count)| (value, *count)).collect()
    }

    /// Increments value `T` by one.
    pub fn increment(&mut self, value: T) {
        self.0
            .entry(value)
            .and_modify(|count| *count += 1)
            .or_insert(0);
    }

    /// Returns `n` most common occurances.
    pub fn most_common(&self, n: usize) -> Vec<(&T, u32)> {
        let mut values = self.values();
        values.sort_by(|(_, a), (_, b)| b.cmp(a));
        values.truncate(n);
        values
    }

    /// Returns `n` least common occurances.
    pub fn least_common(&self, n: usize) -> Vec<(&T, u32)> {
        let mut values = self.values();
        values.sort_by_key(|(_, v)| *v);
        values.truncate(n);
        values
    }
}

impl<T: Hash + Eq> From<Vec<T>> for Counter<T> {
    fn from(values: Vec<T>) -> Self {
        values.into_iter().fold(Self::new(), |mut counter, value| {
            counter.increment(value);
            counter
        })
    }
}

impl<const N: usize, T: Hash + Eq> From<[T; N]> for Counter<T> {
    fn from(values: [T; N]) -> Self {
        values.into_iter().fold(Self::new(), |mut counter, value| {
            counter.increment(value);
            counter
        })
    }
}
