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
        "input\n  seed:   {}\n  start:  {}\n  length: {}",
        seed.blue(),
        start.to_string().blue(),
        length.to_string().blue(),
    );

    let password = generate_password(seed, start, length);
    println!("\npassword: {}", password.green());
}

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

fn extend(seed: &str, min_length: usize) -> String {
    assert!(seed.is_ascii());
    let mut extended = seed.as_bytes().to_owned();
    let mut step = 1;

    while extended.len() < min_length {
        for i in (0..step).rev() {
            let c = extended[step + i - 1];
            extended.push(c);
        }
        step += 1;
    }

    String::from_utf8(extended).expect("extended should be ascii")
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let start = start.checked_sub(1).expect("start is 1 indexed");
    let mut full = extend(seed, start + length).into_bytes();
    full.copy_within(start..(start + length), 0);
    full.truncate(length);
    String::from_utf8(full).expect("full should be ascii (from extend)")
}

#[cfg(test)]
mod test {
    use crate::{extend, generate_password, parse_input};

    const INPUT: &str = "Seed: abcde
Password start: 60
Password length: 8";
    const SEED: &str = "abcde";
    const START: usize = 60;
    const LENGTH: usize = 8;
    const PASSWORD: &str = "dceacbed";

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
    fn extend_1() {
        let expected = "abcdea";

        let extended = extend(SEED, expected.len());
        assert_eq!(extended, expected);
    }

    #[test]
    fn extend_2() {
        let expected = "abcdeacb";

        let extended = extend(SEED, expected.len());
        assert_eq!(extended, expected);
    }

    #[test]
    fn extend_11() {
        let expected = "abcdeacbedccaedebcaecdebcaaccdebcdeaccdebbedeaccdeacbedeaccdceacbedeacc";

        let extended = extend(SEED, expected.len());
        assert_eq!(extended, expected);
    }

    #[test]
    fn generate() {
        let password = generate_password(SEED, START, LENGTH);
        assert_eq!(&password, PASSWORD);
    }
}
