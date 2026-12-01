use std::cmp::Ordering;

pub mod parse;

pub fn n_lowest_by<T, I, C>(n: usize, i: I, c: C) -> Vec<T>
where
    I: IntoIterator<Item = T>,
    C: Fn(&T, &T) -> Ordering + Copy,
{
    let mut highest = Vec::new();

    for element in i {
        let pos = match highest.binary_search_by(|v| c(v, &element)) {
            Ok(value) | Err(value) => value,
        };

        if pos >= n {
            continue;
        }

        highest.insert(pos, element);
        highest.truncate(n);
    }

    highest
}

pub fn n_lowest_by_key<T, I, K>(n: usize, i: I, k: K) -> Vec<T>
where
    I: IntoIterator<Item = T>,
    K: Fn(&T) -> u64 + Copy,
{
    n_lowest_by(n, i, |a, b| k(a).cmp(&k(b)))
}

pub fn n_highest_by_key<T, I, K>(n: usize, i: I, k: K) -> Vec<T>
where
    I: IntoIterator<Item = T>,
    K: Fn(&T) -> u64 + Copy,
{
    n_lowest_by(n, i, |a, b| k(a).cmp(&k(b)).reverse())
}
