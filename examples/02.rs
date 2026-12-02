use aoc_2026::read_input;
use colored::Colorize;

fn main() {
    let instructions = read_input("02");
    println!(
        "{} instructions",
        instructions
            .chars()
            .filter(not_newline)
            .count()
            .to_string()
            .blue()
    );

    let distance = program_distance(&instructions);
    println!("\nprogram distance: {}", distance.to_string().green());

    // --- Part Two ---
    let longest_distance = find_longest(&instructions);
    println!(
        "\nlongest rearranged distance: {}",
        longest_distance.to_string().green()
    );
}

const PERIOD: usize = Colour::Violet as usize + 1;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Colour {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}
impl Colour {
    fn from_char(colour: char) -> Self {
        match colour {
            'r' => Colour::Red,
            'o' => Colour::Orange,
            'y' => Colour::Yellow,
            'g' => Colour::Green,
            'b' => Colour::Blue,
            'v' => Colour::Violet,
            _ => panic!("invalid colour code '{colour}'"),
        }
    }

    fn from_number(number: usize) -> Self {
        match number {
            0 => Colour::Red,
            1 => Colour::Orange,
            2 => Colour::Yellow,
            3 => Colour::Green,
            4 => Colour::Blue,
            5 => Colour::Violet,
            _ => panic!("invalid colour number '{number}'"),
        }
    }

    fn distance_to_next(self, to: Self) -> usize {
        PERIOD - sub_mod_period(self as usize, to as usize)
    }
}

// f t s
// 0 0 6(0)
// 0 1 1
// 0 2 2
// 0 3 3
// 0 4 4
// 0 5 5
//
// 1 0 5
// 1 1 6(0)
// 1 2 1
// 1 3 2
// 1 4 3
// 1 5 4
//
// s = n - c (mod P)
//     0 -> P

fn program_distance(program: &str) -> usize {
    let mut current = Colour::Red;
    let mut distance = 0;

    for instruction in program.chars().filter(not_newline) {
        let next = Colour::from_char(instruction);
        distance += current.distance_to_next(next);
        current = next;
    }

    distance
}

fn find_longest(program: &str) -> usize {
    let mut instruction_counts: [usize; PERIOD] = [0; _];

    for instruction in program.chars().filter(not_newline) {
        let colour = Colour::from_char(instruction);
        instruction_counts[colour as usize] += 1;
    }

    let mut current = Colour::Red;
    let mut distance = 0;

    'outer: loop {
        for i in 0..PERIOD {
            let colour_n = sub_mod_period(current as usize, i);
            let Some(ic) = instruction_counts[colour_n].checked_sub(1) else {
                continue;
            };
            instruction_counts[colour_n] = ic;

            distance += PERIOD - i;
            current = Colour::from_number(colour_n);
            continue 'outer;
        }
        break;
    }

    distance
}

fn not_newline(&i: &char) -> bool {
    i != '\n'
}
fn sub_mod_period(left: usize, right: usize) -> usize {
    ((left + PERIOD) - right) % PERIOD
}

#[cfg(test)]
mod test {
    use crate::{find_longest, program_distance};

    #[test]
    fn obbvb() {
        assert_eq!(program_distance("obbvb"), 16);
    }

    #[test]
    fn roygbv() {
        assert_eq!(program_distance("roygbv"), 11);
    }

    #[test]
    fn vbgyor() {
        assert_eq!(program_distance("vbgyor"), 30);
    }

    #[test]
    fn vvvvvv() {
        assert_eq!(program_distance("vvvvvv"), 35);
    }

    #[test]
    fn longest_vrvbvg() {
        assert_eq!(find_longest("vrvbvg"), 33);
    }

    #[test]
    fn longest_groovyyoyo() {
        assert_eq!(find_longest("groovyyoyo"), 55);
    }

    #[test]
    fn longest_roygbvroygbvroygbv() {
        assert_eq!(find_longest("roygbvroygbvroygbv"), 103);
    }
}
