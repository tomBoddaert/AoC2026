use std::{
    cmp::Ordering,
    fs,
    path::{Path, PathBuf},
};

pub mod colour;
pub mod parse;

pub fn input_path(id: &str) -> PathBuf {
    let prefix = Path::new("./inputs/");

    let mut path = prefix.to_owned();
    path.push(id);
    path.set_extension("txt");

    path
}

pub fn read_input(id: &str) -> String {
    let path = input_path(id);

    let bytes = match fs::read(&path) {
        Ok(value) => value,
        Err(err) => match err.kind() {
            std::io::ErrorKind::NotFound => panic!("File not found at '{}'", path.display()),
            _ => panic!("Failed to read file ({err})"),
        },
    };

    match String::from_utf8(bytes) {
        Ok(value) => value,
        Err(err) => panic!("invalid utf8 in input '{id}' ('{}', {err})", path.display()),
    }
}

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
