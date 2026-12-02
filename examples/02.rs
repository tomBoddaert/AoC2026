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
    println!("program distance: {}", distance.to_string().green());

    // --- Part Two ---
    let longest_distance = find_longest(&instructions);
    println!(
        "longest rearranged distance: {}",
        longest_distance.to_string().green()
    );
}

// 0 1 2 3 4 5
// r o y g b v
const PERIOD: usize = 6;
const COLOURS: [char; PERIOD] = ['r', 'o', 'y', 'g', 'b', 'v'];
fn colour_to_code(colour: char) -> usize {
    let Some(code) = COLOURS.into_iter().position(|c| c == colour) else {
        panic!("invalid colour code '{colour}'");
    };
    code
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

fn step_size(from: usize, to: usize) -> usize {
    let difference = sub_mod_period(to, from);
    if difference == 0 { PERIOD } else { difference }
}

fn program_distance(program: &str) -> usize {
    let mut current = 0; // r
    let mut distance = 0;

    for instruction in program.chars().filter(not_newline) {
        let next = colour_to_code(instruction);
        distance += step_size(current, next);
        current = next;
    }

    distance
}

fn find_longest(program: &str) -> usize {
    let mut instruction_counts: [usize; PERIOD] = [0; _];

    for instruction in program.chars().filter(not_newline) {
        let code = colour_to_code(instruction);
        instruction_counts[code] += 1;
    }

    let mut current = 0; // r
    let mut distance = 0;

    'outer: loop {
        for i in 0..PERIOD {
            let code = sub_mod_period(current, i);
            let Some(ic) = instruction_counts[code].checked_sub(1) else {
                continue;
            };
            instruction_counts[code] = ic;

            distance += PERIOD - i;
            current = code;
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
