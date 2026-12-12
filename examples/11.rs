use std::{collections::BTreeMap, fmt, ops::RangeInclusive};

use aoc_2026::read_input;
use colored::Colorize;
use nom::{IResult, Parser, bytes::complete::tag, character, multi::separated_list0};

fn main() {
    let input = read_input("11");
    let (remaining, program) = Program::parse(&input).expect("failed to parse input");
    assert_eq!(remaining, "\n");
    println!(
        "number of instructions: {}",
        program.instructions.len().to_string().blue(),
    );

    let location = program.execute(2026);
    println!("\n2026 location id: {}", location.to_string().green());

    // --- Part Two ---
    let inputs = program.reverse(2026);
    let inputs_count = ranges_count(&inputs);
    println!(
        "\nnumber of matching location ids: {}",
        inputs_count.to_string().green(),
    );
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Operation {
    Add(i64),
    Subtract(i64),
}
impl Operation {
    fn apply(self, acc: i64) -> i64 {
        match self {
            Operation::Add(x) => x + acc,
            Operation::Subtract(x) => x - acc,
        }
    }

    fn parse(input: &str) -> IResult<&str, Self> {
        nom::branch::alt((
            (tag("acc + "), character::complete::i64).map(|(_, x)| Self::Add(x)),
            (character::complete::i64, tag(" - acc")).map(|(x, _)| Self::Subtract(x)),
        ))
        .parse(input)
    }

    fn invert_range(self, output_range: RangeInclusive<i64>) -> RangeInclusive<i64> {
        let (start, end) = output_range.into_inner();

        match self {
            Self::Add(x) => (start - x)..=(end - x),
            Self::Subtract(x) => (x - end)..=(x - start),
        }
    }
}
impl fmt::Display for Operation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Add(x) => write!(f, "acc + {x}"),
            Self::Subtract(x) => write!(f, "{x} - acc"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Condition {
    LessThan(i64),
    GreaterThan(i64),
}
impl Condition {
    fn test(self, acc: i64) -> bool {
        match self {
            Condition::LessThan(y) => acc < y,
            Condition::GreaterThan(y) => acc > y,
        }
    }

    fn test_optional(this: Option<Self>, acc: i64) -> bool {
        this.is_none_or(|c| c.test(acc))
    }

    fn parse(input: &str) -> IResult<&str, Self> {
        (
            tag("if acc "),
            nom::branch::alt((
                character::complete::char('<').map(|_| Self::LessThan(0)),
                character::complete::char('>').map(|_| Self::GreaterThan(0)),
            )),
            character::complete::char(' '),
            character::complete::i64,
        )
            .map(|(_, comparitor, _, y)| match comparitor {
                Self::LessThan(_) => Self::LessThan(y),
                Self::GreaterThan(_) => Self::GreaterThan(y),
            })
            .parse(input)
    }

    fn met_subrange(self, range: RangeInclusive<i64>) -> Option<RangeInclusive<i64>> {
        let (start, end) = range.into_inner();

        match self {
            Self::LessThan(y) => (start < y).then_some(start..=end.min(y - 1)),
            Self::GreaterThan(y) => (end > y).then_some(start.max(y)..=end),
        }
    }

    fn unmet_subrange(self, range: RangeInclusive<i64>) -> Option<RangeInclusive<i64>> {
        let (start, end) = range.into_inner();

        match self {
            Self::LessThan(y) => (end >= y).then_some(start.max(y)..=end),
            Self::GreaterThan(y) => (start <= y).then_some(start..=end.min(y)),
        }
    }
}
impl fmt::Display for Condition {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::LessThan(y) => write!(f, "if acc < {y}"),
            Self::GreaterThan(y) => write!(f, "if acc > {y}"),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}
impl Instruction {
    fn execute(self, acc: i64) -> i64 {
        if Condition::test_optional(self.condition, acc) {
            self.operation.apply(acc)
        } else {
            acc
        }
    }

    fn parse(input: &str) -> IResult<&str, Self> {
        (
            tag("acc = "),
            Operation::parse,
            nom::combinator::opt(
                (character::complete::char(' '), Condition::parse).map(|(_, condition)| condition),
            ),
        )
            .map(|(_, operation, condition)| Self {
                operation,
                condition,
            })
            .parse(input)
    }

    fn reverse_range(self, output_range: RangeInclusive<i64>) -> [Option<RangeInclusive<i64>>; 2] {
        let reversed_input = self.operation.invert_range(output_range.clone());

        if let Some(condition) = self.condition {
            [
                condition.unmet_subrange(output_range),
                condition.met_subrange(reversed_input),
            ]
        } else {
            [None, Some(reversed_input)]
        }
    }
}
impl fmt::Display for Instruction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "acc = {}", self.operation)?;
        if let Some(condition) = self.condition {
            write!(f, " {condition}")?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Program {
    instructions: Vec<Instruction>,
}
impl Program {
    fn parse(input: &str) -> IResult<&str, Self> {
        separated_list0(character::complete::newline, Instruction::parse)
            .map(|instructions| Self { instructions })
            .parse_complete(input)
    }

    fn execute(&self, input: i64) -> i64 {
        let mut acc = input;
        for instruction in &self.instructions {
            acc = instruction.execute(acc);
        }
        acc
    }

    fn reverse(&self, output: i64) -> BTreeMap<i64, i64> {
        let mut output_ranges: BTreeMap<i64, i64> = BTreeMap::from([(output, output)]);
        let mut input_ranges: BTreeMap<i64, i64> = BTreeMap::new();

        for &instruction in self.instructions.iter().rev() {
            input_ranges.clear();

            let reverse_range = |(start, end): (&i64, &i64)| {
                instruction
                    .reverse_range(*start..=*end)
                    .into_iter()
                    .flatten()
            };

            for input in output_ranges.iter().flat_map(reverse_range) {
                combine_ranges(&mut input_ranges, input);
            }

            std::mem::swap(&mut input_ranges, &mut output_ranges);
        }

        output_ranges
    }
}

fn combine_ranges(ranges: &mut BTreeMap<i64, i64>, range: RangeInclusive<i64>) {
    let (start, end) = range.into_inner();

    let end = ranges
        .extract_if((start + 1)..=(end + 1), |_, _| true)
        .map(|(_right_start, right_end)| right_end)
        .max()
        .map_or(end, |right_end| end.max(right_end));

    if let Some((_left_start, left_end)) = ranges
        .range_mut(..=start)
        .next_back()
        .filter(|(_, left_end)| **left_end >= start - 1)
    {
        *left_end = (*left_end).max(end);
    } else {
        ranges.insert(start, end);
    }
}

fn ranges_count(ranges: &BTreeMap<i64, i64>) -> u64 {
    ranges
        .iter()
        .map(|(left, right)| (right + 1 - left) as u64)
        .sum()
}

#[cfg(test)]
mod test {
    use std::collections::BTreeMap;

    use crate::{Condition, Instruction, Operation, Program, combine_ranges, ranges_count};

    const INPUT: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    const INSTRUCTION_0: Instruction = Instruction {
        operation: Operation::Add(5),
        condition: Some(Condition::GreaterThan(0)),
    };
    const INSTRUCTION_1: Instruction = Instruction {
        operation: Operation::Add(5),
        condition: Some(Condition::LessThan(5)),
    };

    const REVERSE_INPUT_RANGES: [(i64, i64); 19] = [
        (412, 412),
        (415, 416),
        (421, 424),
        (429, 430),
        (433, 433),
        (438, 438),
        (441, 442),
        (447, 450),
        (455, 456),
        (459, 460),
        (463, 464),
        (469, 472),
        (477, 478),
        (481, 481),
        (486, 486),
        (489, 490),
        (495, 498),
        (503, 504),
        (507, 507),
    ];

    fn parse() -> Program {
        let (remaining, program) = Program::parse(INPUT).expect("failed to parse test input");
        assert!(remaining.is_empty());
        program
    }

    #[test]
    fn locate_2026() {
        let program = parse();
        let location = program.execute(2026);
        assert_eq!(location, 3545);
    }

    #[test]
    fn reverse_instruction_0() {
        assert_eq!(
            INSTRUCTION_0.reverse_range(-5..=10),
            [Some(-5..=0), Some(0..=5)],
        );
    }

    #[test]
    fn reverse_instruction_1() {
        assert_eq!(
            INSTRUCTION_1.reverse_range(-5..=10),
            [Some(5..=10), Some(-10..=4)],
        );

        assert_eq!(
            INSTRUCTION_1.reverse_range(6..=6),
            [Some(6..=6), Some(1..=1)],
        );
    }

    #[test]
    fn combine_ranges_0() {
        let mut ranges = BTreeMap::from([(0, 0)]);
        combine_ranges(&mut ranges, 1..=1);

        let expected = BTreeMap::from([(0, 1)]);
        assert_eq!(ranges, expected);
    }

    #[test]
    fn combine_ranges_1() {
        let mut ranges = BTreeMap::from([(1, 1)]);
        combine_ranges(&mut ranges, 0..=0);

        let expected = BTreeMap::from([(0, 1)]);
        assert_eq!(ranges, expected);
    }

    #[test]
    fn reverse_instruction_1_program() {
        let program = Program {
            instructions: vec![INSTRUCTION_1],
        };

        assert_eq!(program.reverse(6), BTreeMap::from([(6, 6), (1, 1)]));
    }

    #[test]
    fn reverse_2026() {
        let program = parse();
        let inputs = program.reverse(2026);

        let expected = BTreeMap::from(REVERSE_INPUT_RANGES);
        assert_eq!(inputs, expected);

        let count = ranges_count(&inputs);
        assert_eq!(count, 40);
    }
}
