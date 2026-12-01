use std::{collections::HashMap, hash::Hash};

pub struct Counter<T>(HashMap<T, u32>);

impl<T: Hash + Eq> Counter<T> {
    pub fn new() -> Self {
        Self(HashMap::new())
    }

    pub fn increment(&mut self, value: T) {
        if self.0.contains_key(&value) {
            self.0.entry(value).and_modify(|count| *count += 1);
        } else {
            self.0.insert(value, 0);
        }
    }

    pub fn most_common(&self, n: usize) -> Vec<&T> {
        let mut values: Vec<(&T, u32)> = self
            .0
            .iter()
            .map(|(value, count)| (value, *count))
            .collect();
        values.sort_by(|(_, a), (_, b)| b.cmp(a));
        let mut values: Vec<&T> = values.into_iter().map(|(value, _)| value).collect();
        values.truncate(n);
        values
    }

    pub fn least_common(&self, n: usize) -> Vec<&T> {
        let mut values: Vec<(&T, u32)> = self
            .0
            .iter()
            .map(|(value, count)| (value, *count))
            .collect();
        values.sort_by(|(_, a), (_, b)| a.cmp(b));
        let mut values: Vec<&T> = values.into_iter().map(|(value, _)| value).collect();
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
