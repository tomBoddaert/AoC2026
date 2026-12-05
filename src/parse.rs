use std::{fs, path::Path};

use nom::{
    AsChar, IResult, Input, Parser,
    character::complete as character,
    error::{ErrorKind, ParseError},
    multi::many0,
};

use crate::input_path;

pub struct LineSeperatedNumbers {}

pub fn line_separated_numbers<T, E: ParseError<T>>(input: T) -> IResult<T, Vec<u64>, E>
where
    T: Input,
    <T as Input>::Item: AsChar,
{
    many0((character::u64, character::newline).map(|(n, _)| n)).parse(input)
}

pub fn line_separated_numbers_file<P: AsRef<Path>>(path: P) -> Vec<u64> {
    let path = path.as_ref();
    let bytes = match fs::read(path) {
        Ok(value) => value,
        Err(err) => match err.kind() {
            std::io::ErrorKind::NotFound => panic!("File not found at '{}'", path.display()),
            _ => panic!("Failed to read file ({err})"),
        },
    };

    line_separated_numbers::<_, (_, ErrorKind)>(bytes.as_slice())
        .expect("failed to parse file")
        .1
}

pub fn line_separated_numbers_input(id: &str) -> Vec<u64> {
    line_separated_numbers_file(input_path(id))
}
