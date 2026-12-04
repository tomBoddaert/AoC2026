use std::{convert, fmt, iter::repeat};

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
        "total number of instructions: {}",
        total_instructions.to_string().green(),
    );

    // --- Part Two ---
    let long_input = input.replace('\n', "");
    let long_barcode = parse_barcode(&long_input);
    println!(
        "\nlength of long barcode: {}",
        long_barcode.len().to_string().blue(),
    );

    let pattern = Pattern::find_shortest_matching(&long_barcode);
    println!(
        "number of instructions for long barcode: {}",
        pattern.instructions.len().to_string().green(),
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
    #[expect(dead_code, reason = "left as an explanation of how `Pattern` matches")]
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
    fn find_matching_of_length(barcode: &[Option<Colour>], length: usize) -> Option<Self> {
        let check = |instruction, period, offset| {
            barcode
                .iter()
                .skip(offset)
                .step_by(period)
                .all(|c| c.is_none_or(|c| c == instruction))
        };

        assert!(length <= barcode.len());
        assert_ne!(length, 0);

        // Check if known barcode consistent at pattern length
        let known = barcode
            .iter()
            .enumerate()
            .take(length)
            .filter_map(|(i, c)| c.map(|c| (i, c)));

        if !convert::identity(known).all(|(offset, instruction)| check(instruction, length, offset))
        {
            return None;
        }

        // Try to fill in the blanks
        let mut instructions = Vec::new();
        while instructions.len() < length {
            if let Some(colour) = barcode[instructions.len()] {
                // Already checked above
                instructions.push(colour);
                continue;
            }

            // Find matching colour
            let Some(instruction) = Colour::ALL
                .into_iter()
                .find(|&c| check(c, length, instructions.len()))
            else {
                // If none match, there is no matching pattern with this length
                return None;
            };
            instructions.push(instruction);
        }

        Some(Self { instructions })
    }

    fn find_shortest_matching(barcode: &[Option<Colour>]) -> Self {
        (1..=barcode.len())
            .find_map(|length| Self::find_matching_of_length(barcode, length))
            .expect("failed to find matching pattern (even with length of barcode?)")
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
