use std::{
    fmt,
    iter::{repeat, repeat_n},
};

use aoc_2026::{colour::Colour, read_input};
use colored::Colorize;

fn main() {
    let input = read_input("04");
    let barcodes = input
        .split('\n')
        .filter(|barcode| !barcode.is_empty())
        .map(parse_barcode)
        .collect::<Vec<_>>();
    println!("barcodes: {}", barcodes.len().to_string().blue());

    let mut total_instructions = 0;
    for barcode in &barcodes {
        let pattern = Pattern::find_shortest_matching(barcode);
        total_instructions += pattern.instructions.len();
    }
    println!(
        "\ntotal number of instructions: {}",
        total_instructions.to_string().green(),
    );
}

fn parse_barcode(barcode: &str) -> Vec<Option<Colour>> {
    barcode
        .chars()
        .map(|c| (c != '?').then(|| Colour::from_char(c)))
        .collect()
}

struct Pattern<I> {
    instructions: I,
}
impl<I> Pattern<I>
where
    I: AsRef<[Colour]>,
{
    fn matches(&self, barcode: &[Option<Colour>]) -> bool {
        let instructions = self.instructions.as_ref();
        assert!(!instructions.is_empty());

        repeat(instructions.iter())
            .flatten()
            .zip(barcode)
            .all(|(i, b)| b.map(|b| b == *i).unwrap_or(true))
    }
}
impl Pattern<Vec<Colour>> {
    fn find_shortest_matching(barcode: &[Option<Colour>]) -> Self {
        let mut counter = PatternCounter::new();

        loop {
            let pattern = counter.next();
            assert!(pattern.instructions.len() <= barcode.len());

            if pattern.matches(barcode) {
                return Pattern {
                    instructions: counter.instructions,
                };
            }
        }
    }
}
impl<I> fmt::Display for Pattern<I>
where
    I: AsRef<[Colour]>,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = self
            .instructions
            .as_ref()
            .iter()
            .copied()
            .map(Colour::to_char)
            .collect::<String>();
        f.pad(&s)
    }
}

struct PatternCounter {
    instructions: Vec<Colour>,
}
impl PatternCounter {
    fn new() -> Self {
        Self {
            instructions: Vec::new(),
        }
    }

    fn next(&mut self) -> Pattern<&'_ [Colour]> {
        let mut popped = 0;

        loop {
            let Some(last) = self.instructions.last_mut() else {
                self.instructions.push(Colour::Red);
                break;
            };
            let new_last = *last as usize + 1;

            if new_last != Colour::COUNT {
                *last = Colour::from_number(new_last);
                break;
            }

            self.instructions.pop();
            popped += 1;
        }

        self.instructions.extend(repeat_n(Colour::Red, popped));
        Pattern {
            instructions: &self.instructions,
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Pattern, parse_barcode};

    const CASE_0: &str = "rgbrgbrgbr";
    const SHORTEST_0: &str = "rgb";
    const CASE_1: &str = "?rv";
    const SHORTEST_1: &str = "vr";
    const CASE_2: &str = "o??v???y";
    const LENGTH_2: usize = 5;
    const CASE_3: &str = "??bg?v??";
    const LENGTH_3: usize = 4;
    const CASE_4: &str = "??b?????";
    const LENGTH_4: usize = 1;
    const CASE_5: &str = "???";
    const LENGTH_5: usize = 1;

    #[test]
    fn shortest_0() {
        let barcode = parse_barcode(CASE_0);
        let pattern = Pattern::find_shortest_matching(&barcode);
        assert_eq!(pattern.to_string(), SHORTEST_0);
    }

    #[test]
    fn shortest_1() {
        let barcode = parse_barcode(CASE_1);
        let pattern = Pattern::find_shortest_matching(&barcode);
        assert_eq!(pattern.to_string(), SHORTEST_1);
    }

    #[test]
    fn length_2() {
        let barcode = parse_barcode(CASE_2);
        let pattern = Pattern::find_shortest_matching(&barcode);
        assert_eq!(pattern.instructions.len(), LENGTH_2);
    }

    #[test]
    fn length_3() {
        let barcode = parse_barcode(CASE_3);
        let pattern = Pattern::find_shortest_matching(&barcode);
        assert_eq!(pattern.instructions.len(), LENGTH_3);
    }

    #[test]
    fn length_4() {
        let barcode = parse_barcode(CASE_4);
        let pattern = Pattern::find_shortest_matching(&barcode);
        assert_eq!(pattern.instructions.len(), LENGTH_4);
    }

    #[test]
    fn length_5() {
        let barcode = parse_barcode(CASE_5);
        let pattern = Pattern::find_shortest_matching(&barcode);
        assert_eq!(pattern.instructions.len(), LENGTH_5);
    }

    const CASE_LONG: &str =
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r";
    const LENGTH_LONG: usize = 16;

    #[test]
    fn length_long() {
        let barcode = parse_barcode(CASE_LONG);
        let pattern = Pattern::find_shortest_matching(&barcode);
        assert_eq!(pattern.instructions.len(), LENGTH_LONG);
    }
}
