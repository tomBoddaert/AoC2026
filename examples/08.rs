use aoc_2026::read_input;
use colored::Colorize;
use nom::{
    AsChar, IResult, Parser,
    bytes::complete::{tag, take_while1},
    character::complete,
};

fn main() {
    let input = read_input("08");
    let (remaining, (seed, start, length)) = parse_input(&input).expect("failed to parse input");
    assert_eq!(remaining, "\n");
    println!(
        "seed:   {}\nlength: {}",
        seed.blue(),
        length.to_string().blue()
    );

    let password = generate_password(seed, start, length);
    println!(
        "\nstart:    {}\npassword: {}",
        start.to_string().blue(),
        password.green(),
    );

    // --- Part Two ---
    let start = OFFSET + start;
    let password = generate_password(seed, start, length);
    println!(
        "\nstart:    {}\npassword: {}",
        start.to_string().blue(),
        password.green(),
    );
}

const OFFSET: usize = 100000000000000;

fn parse_seed(input: &str) -> IResult<&str, &str> {
    (tag("Seed: "), take_while1(AsChar::is_alpha))
        .map(|(_, seed)| seed)
        .parse_complete(input)
}
fn parse_start(input: &str) -> IResult<&str, usize> {
    (tag("Password start: "), complete::usize)
        .map(|(_, start)| start)
        .parse_complete(input)
}
fn parse_length(input: &str) -> IResult<&str, usize> {
    (tag("Password length: "), complete::usize)
        .map(|(_, start)| start)
        .parse_complete(input)
}
fn parse_input(input: &str) -> IResult<&str, (&str, usize, usize)> {
    (
        parse_seed,
        complete::newline,
        parse_start,
        complete::newline,
        parse_length,
    )
        .map(|(seed, _, start, _, length)| (seed, start, length))
        .parse_complete(input)
}

fn generate_char(seed: &str, mut i: usize) -> char {
    assert!(seed.is_ascii());

    while let Some(extended_i) = i.checked_sub(seed.len()) {
        let eif = extended_i as f64;

        let span = (((8. * eif + 1.).sqrt() - 1.) / 2.).floor() as usize;
        let span_start = (span * (span + 1)) / 2;
        let offset = extended_i - span;

        i = span_start + span - offset;
    }

    char::from(seed.as_bytes()[i])
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let start = start.checked_sub(1).expect("start is 1 indexed");
    (start..(start + length))
        .map(|i| generate_char(seed, i))
        .collect()
}

#[cfg(test)]
mod test {
    use crate::{OFFSET, generate_char, generate_password, parse_input};

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";
    const SEED: &str = "abcde";
    const START: usize = 60;
    const LENGTH: usize = 8;
    const PASSWORD: &str = "dceacbed";
    const OFFSET_PASSWORD: &str = "edebcaac";

    #[test]
    fn parse() {
        let (remaining, (seed, start, length)) =
            parse_input(INPUT).expect("failed to parse test input");
        assert!(remaining.is_empty());

        assert_eq!(seed, SEED);
        assert_eq!(start, START);
        assert_eq!(length, LENGTH);
    }

    #[test]
    fn char_e0() {
        let c = generate_char(SEED, SEED.len());
        assert_eq!(c, 'a');
    }

    #[test]
    fn char_e1() {
        let c = generate_char(SEED, SEED.len() + 1);
        assert_eq!(c, 'c');
    }

    #[test]
    fn generate() {
        let password = generate_password(SEED, START, LENGTH);
        assert_eq!(&password, PASSWORD);
    }

    #[test]
    fn offset_password() {
        let password = generate_password(SEED, OFFSET + START, LENGTH);
        assert_eq!(&password, OFFSET_PASSWORD);
    }
}
