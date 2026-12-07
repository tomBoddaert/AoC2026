use std::{
    collections::HashMap,
    ops::{Add, Neg, Sub},
};

use aoc_2026::read_input;
use colored::Colorize;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::{tag, take_while1},
    character::{self, complete},
    combinator::{opt, recognize},
    multi::{fold_many0, many0},
};

fn main() {
    let input = read_input("07");
    let (remaining, mut placements) = parse_placements(&input).expect("failed to parse input");
    assert!(remaining.is_empty());
    println!(
        "number of locations: {}",
        placements.len().to_string().blue(),
    );

    let resolved = resolve_placements(&mut placements);
    println!(
        "  resolved:          {} ",
        resolved.len().to_string().blue(),
    );
    println!(
        "  unresolved:        {} ",
        placements.len().to_string().blue(),
    );

    let shovel = resolved.get("SHOVEL").expect("failed to find SHOVEL");
    println!(
        "\nlocation of SHOVEL: {}",
        format!("{},{}", shovel.x, shovel.y).green(),
    );

    // --- Part Two ---
    let barrel = resolved.get("X").expect("failed to find barrel at X");
    println!(
        "\nlocation of barrel (X): {}",
        format!("{},{}", barrel.x, barrel.y).green(),
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct Position {
    x: i32,
    y: i32,
}
impl Add for Position {
    type Output = Self;

    fn add(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
        }
    }
}
impl Sub for Position {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self::Output {
        Self {
            x: self.x - rhs.x,
            y: self.y - rhs.y,
        }
    }
}
impl Neg for Position {
    type Output = Self;

    fn neg(self) -> Self::Output {
        Self {
            x: -self.x,
            y: -self.y,
        }
    }
}
impl Position {
    fn parse(input: &str) -> IResult<&str, Self> {
        (complete::i32, character::char(','), complete::i32)
            .map(|(x, _, y)| Self { x, y })
            .parse_complete(input)
    }

    fn mid(self, rhs: Self) -> Self {
        let sum = self + rhs;
        Self {
            x: sum.x / 2,
            y: sum.y / 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Placement<'a> {
    Absolute(Position),
    Relative(&'a str, Position),
    Between(&'a str, &'a str),
}
impl<'a> Placement<'a> {
    fn parse(input: &'a str) -> IResult<&'a str, (&'a str, Self)> {
        macro_rules! parse_id {
            () => {
                recognize(take_while1(|c: char| {
                    c.is_alphabetic() && c.to_ascii_uppercase() == c
                }))
            };
        }
        (
            parse_id!(),
            tag(" is "),
            alt((
                (tag("at "), Position::parse).map(|(_, pos)| Self::Absolute(pos)),
                (Position::parse, tag(" from "), parse_id!())
                    .map(|(offset, _, from)| Self::Relative(from, offset)),
                (tag("between "), parse_id!(), tag(" and "), parse_id!())
                    .map(|(_, a, _, b)| Self::Between(a, b)),
            )),
        )
            .map(|(id, _, placement)| (id, placement))
            .parse_complete(input)
    }
}

fn parse_placements(input: &str) -> IResult<&str, Vec<(&str, Placement<'_>)>> {
    (
        many0((Placement::parse, complete::newline).map(|(placement, _)| placement)),
        opt(Placement::parse),
    )
        .map(|(mut acc, r#final)| {
            if let Some(placement) = r#final {
                acc.push(placement);
            };
            acc
        })
        .parse_complete(input)
}

fn resolve_placements<'a>(
    placements: &mut Vec<(&'a str, Placement<'a>)>,
) -> HashMap<&'a str, Position> {
    let mut resolved = HashMap::from_iter(
        placements
            .extract_if(.., |(_, placement)| {
                matches!(placement, Placement::Absolute(_))
            })
            .map(|(id, placement)| {
                (
                    id,
                    match placement {
                        Placement::Absolute(position) => position,
                        _ => unreachable!(),
                    },
                )
            }),
    );

    let mut reversed = HashMap::new();
    loop {
        let start_len = placements.len();
        placements.retain(|(id, placement)| {
            if let Some(abs) = resolved.get(id) {
                let rev_placement = match *placement {
                    Placement::Absolute(_) => unreachable!(),
                    Placement::Relative(from, position) => {
                        // Don't reverse it if it has been resolved (infinite loop)
                        if resolved.contains_key(&from) {
                            return false;
                        }
                        (from, Placement::Relative(id, -position))
                    }
                    Placement::Between(a, b) => {
                        let a_res = resolved.get_key_value(a);
                        let b_res = resolved.get_key_value(b);
                        // If both are resolved, delete it
                        if a_res.is_some() && b_res.is_some() {
                            return false;
                        }

                        let Some((res_id, res_pos)) = a_res.or(b_res) else {
                            return true;
                        };
                        let unres_id = if *res_id == a { b } else { a };

                        (unres_id, Placement::Relative(id, *abs - *res_pos))
                    }
                };

                reversed.insert(rev_placement.0, rev_placement.1);
                return false;
            }

            let abs = match *placement {
                Placement::Absolute(_) => unreachable!(),

                Placement::Relative(from, offset) => {
                    let Some(&from) = resolved.get(from) else {
                        return true;
                    };

                    from + offset
                }

                Placement::Between(a, b) => {
                    let Some((a, b)) = resolved
                        .get(a)
                        .and_then(|a| resolved.get(b).map(|b| (a, b)))
                    else {
                        return true;
                    };

                    a.mid(*b)
                }
            };

            resolved.insert(id, abs);
            false
        });

        // Break if nothing was able to be resolved
        if placements.len() == start_len {
            break;
        }
        placements.extend(reversed.drain());
    }

    resolved
}

#[cfg(test)]
mod test {
    use crate::{Position, parse_placements, resolve_placements};

    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn resolve_shovel() {
        let (remaining, mut placements) = parse_placements(INPUT).expect("failed to parse input");
        assert!(remaining.is_empty());

        let resolved = resolve_placements(&mut placements);
        assert_eq!(
            resolved.get("SHOVEL"),
            Some(&Position { x: 10185, y: 13797 })
        );
    }
}
