use std::{
    collections::{HashMap, hash_map::Iter},
    hash::Hash,
};

pub struct Counter<T>(HashMap<T, u32>);

impl<T: Hash + Eq> Counter<T> {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn iter(&self) -> Iter<'_, T, u32> {
        self.0.iter()
    }

    pub fn values(&self) -> Vec<(&T, u32)> {
        self.iter().map(|(value, count)| (value, *count)).collect()
    }

    pub fn increment(&mut self, value: T) {
        self.0
            .entry(value)
            .and_modify(|count| *count += 1)
            .or_insert(0);
    }

    pub fn most_common(&self, n: usize) -> Vec<&T> {
        let mut values = self.values();
        values.sort_by(|(_, a), (_, b)| b.cmp(a));
        let mut values: Vec<&T> = values.into_iter().map(|(v, _)| v).collect();
        values.truncate(n);
        values
    }

    pub fn least_common(&self, n: usize) -> Vec<&T> {
        let mut values = self.values();
        values.sort_by(|(_, a), (_, b)| a.cmp(b));
        let mut values: Vec<&T> = values.into_iter().map(|(v, _)| v).collect();
        values.truncate(n);
        values
    }
}

impl<T: Hash + Eq> From<Vec<T>> for Counter<T> {
    fn from(values: Vec<T>) -> Self {
        let mut counter = Self::new();
        for value in values {
            counter.increment(value);
        }
        counter
    }
}
