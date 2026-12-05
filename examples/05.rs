use std::{collections::HashSet, num::NonZero};

use aoc_2026::read_input;
use colored::Colorize;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::{self, complete},
    error::{ErrorKind, ParseError},
    multi::separated_list0,
    sequence::delimited,
};

fn main() {
    let input = read_input("05");
    let (remaining, buttons) =
        Button::parse_list::<(_, ErrorKind)>(&input).expect("failed to parse input");
    assert_eq!(
        remaining, "\n",
        "failed to parse whole input: remaining: '{remaining}'",
    );
    println!("number of buttons: {}", buttons.len().to_string().blue());

    let reachable_presses = reachable_numbers_in_presses(3, &buttons);
    println!("\nreachable numbers in 3 presses:");
    println!("  count: {}", reachable_presses.len().to_string().blue());
    let sum = reachable_presses.iter().sum::<u64>();
    println!("  sum: {}", sum.to_string().green());

    // --- Part Two ---
    let reachable_digits = reachable_numbers_in_digits(4, &buttons);
    println!("\nreachable numbers in 4 digits:");
    println!("  count: {}", reachable_digits.len().to_string().blue());
    let sum = reachable_digits.iter().sum::<u64>();
    println!("  sum: {}", sum.to_string().green());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Oct,
    Bksp,
}
impl Button {
    fn parse<'a, E: ParseError<&'a str>>(input: &'a str) -> IResult<&'a str, Self, E> {
        delimited(
            character::char('['),
            alt((
                tag("oct").map(|_| Self::Oct),
                tag("bksp").map(|_| Self::Bksp),
                (character::char('*'), complete::u64).map(|(_, n)| Self::Multiply(n)),
                (character::char('/'), complete::u64).map(|(_, n)| Self::Divide(n)),
                (complete::u64, tag("->"), complete::u64)
                    .map(|(from, _, to)| Self::Replace(from, to)),
                complete::u64.map(Self::Append),
            )),
            character::char(']'),
        )
        .parse(input)
    }

    fn parse_list<'a, E: ParseError<&'a str>>(input: &'a str) -> IResult<&'a str, Vec<Self>, E> {
        separated_list0(character::char(' '), Self::parse).parse_complete(input)
    }

    fn apply(&self, input: u64) -> u64 {
        match *self {
            Button::Append(value) => Self::append(input, value),
            Button::Multiply(value) => Self::multiply(input, value),
            Button::Divide(value) => Self::divide(input, value),
            Button::Replace(from, to) => Self::replace(input, from, to),
            Button::Oct => Self::oct(input),
            Button::Bksp => Self::bksp(input),
        }
    }

    fn append(input: u64, value: u64) -> u64 {
        input * 10u64.pow(digits(value)) + value
    }

    fn multiply(input: u64, value: u64) -> u64 {
        input * value
    }

    fn divide(input: u64, value: u64) -> u64 {
        input / value
    }

    // Assumes non-overlapping matches
    fn replace(mut input: u64, from: u64, to: u64) -> u64 {
        let input_digits = digits(input);
        let from_digits = digits(from);
        let to_digits = digits(to);

        // Iterate over digits, left to right (most -> least significant)
        let mut start = input_digits;
        while start >= from_digits {
            let end = start - from_digits;
            let start10 = 10u64.pow(start);
            let end10 = 10u64.pow(end);

            let segment = (input % start10) / end10;
            if segment != from {
                start -= 1;
                continue;
            }

            let left = input / start10;
            let right = input % end10;

            input = left * 10u64.pow(end + to_digits) + to * end10 + right;
            start = end;
        }

        input
    }

    fn oct(mut input: u64) -> u64 {
        let mut output = 0;

        let mut digits = 0;
        while input != 0 {
            output += (input % 8) * 10u64.pow(digits);
            input /= 8;
            digits += 1;
        }

        output
    }

    fn bksp(input: u64) -> u64 {
        input / 10
    }
}

fn reachable_numbers_in_presses(n: u32, buttons: &[Button]) -> HashSet<u64> {
    let mut old = HashSet::new();
    let mut new = HashSet::new();
    new.insert(0);
    let mut next = HashSet::new();

    for _ in 0..n {
        for (b, v) in buttons
            .iter()
            .flat_map(|b| new.iter().copied().map(move |v| (b, v)))
        {
            next.insert(b.apply(v));
        }

        old.extend(new.drain());
        std::mem::swap(&mut new, &mut next);
    }

    old.extend(&new);
    old
}

fn reachable_numbers_in_digits(digits: u32, buttons: &[Button]) -> HashSet<u64> {
    let threshold = 10u64.pow(digits);

    let mut old = HashSet::new();
    let mut new = HashSet::new();
    new.insert(0);
    let mut next = HashSet::new();

    loop {
        for (b, v) in buttons
            .iter()
            .flat_map(|b| new.iter().copied().map(move |v| (b, v)))
        {
            let value = b.apply(v);
            if value < threshold && !old.contains(&value) && !new.contains(&value) {
                next.insert(value);
            }
        }

        if next.is_empty() {
            break;
        }
        old.extend(new.drain());
        std::mem::swap(&mut new, &mut next);
    }

    old.extend(&new);
    old
}

fn digits(n: u64) -> u32 {
    NonZero::new(n).map_or(0, NonZero::<u64>::ilog10) + 1
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use nom::error::ErrorKind;

    use crate::{Button, reachable_numbers_in_digits, reachable_numbers_in_presses};

    const INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";
    const BUTTONS: [Button; 6] = [
        Button::Append(9),
        Button::Multiply(9),
        Button::Divide(2),
        Button::Replace(1, 9),
        Button::Oct,
        Button::Bksp,
    ];
    const REACHABLE: [u64; 22] = [
        0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
    ];

    #[test]
    fn parse() {
        let (_, buttons) = Button::parse_list::<(_, ErrorKind)>(INPUT).unwrap();
        assert_eq!(&buttons, &BUTTONS);
    }

    #[test]
    fn append_0() {
        assert_eq!(Button::Append(3).apply(0), 3);
    }

    #[test]
    fn append_1() {
        assert_eq!(Button::Append(3).apply(3), 33);
    }

    #[test]
    fn multiply_0() {
        assert_eq!(Button::Multiply(11).apply(0), 0);
    }

    #[test]
    fn multiply_1() {
        assert_eq!(Button::Multiply(11).apply(123), 1353);
    }

    #[test]
    fn replace_0() {
        assert_eq!(Button::Replace(1, 8).apply(101), 808);
    }

    #[test]
    fn oct_0() {
        assert_eq!(Button::Oct.apply(123), 173);
    }

    #[test]
    fn oct_1() {
        assert_eq!(Button::Oct.apply(173), 255);
    }

    #[test]
    fn bksp_0() {
        assert_eq!(Button::Bksp.apply(26), 2);
    }

    #[test]
    fn bksp_1() {
        assert_eq!(Button::Bksp.apply(2), 0);
    }

    #[test]
    fn reachable_presses() {
        let reachable = reachable_numbers_in_presses(3, &BUTTONS);
        let expected = HashSet::from_iter(REACHABLE);
        assert_eq!(reachable, expected);
    }

    #[test]
    fn sum_digits() {
        let reachable = reachable_numbers_in_digits(4, &BUTTONS);
        let sum = reachable.iter().sum::<u64>();
        assert_eq!(sum, 35332647);
    }
}
