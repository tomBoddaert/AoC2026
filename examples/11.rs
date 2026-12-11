use std::collections::HashSet;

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
    println!(
        "\nnumber of matching location ids: {}",
        inputs.len().to_string().green(),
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

    fn invert(self, output: i64) -> i64 {
        match self {
            Operation::Add(x) => output - x,
            Operation::Subtract(x) => x - output,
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

    fn reverse(self, output: i64) -> [Option<i64>; 2] {
        let mut inputs = [None; 2];

        let reversed_input = self.operation.invert(output);

        if let Some(condition) = self.condition {
            if condition.test(reversed_input) {
                inputs[0] = Some(reversed_input);
            }
            if !condition.test(output) {
                inputs[1] = Some(output);
            }
        } else {
            inputs[0] = Some(reversed_input);
        }

        inputs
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

    fn reverse(&self, output: i64) -> HashSet<i64> {
        let mut outputs = HashSet::from([output]);
        let mut inputs = HashSet::new();

        for instruction in self.instructions.iter().rev() {
            inputs.clear();

            for &output in &outputs {
                inputs.extend(instruction.reverse(output).into_iter().flatten());
            }

            std::mem::swap(&mut outputs, &mut inputs);
        }

        outputs
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use crate::{Condition, Instruction, Operation, Program};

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

    const REVERSE_INPUTS: [i64; 40] = [
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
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
        assert_eq!(INSTRUCTION_0.reverse(-5), [None, Some(-5)]);
        assert_eq!(INSTRUCTION_0.reverse(2), [None, None]);
        assert_eq!(INSTRUCTION_0.reverse(10), [Some(5), None]);
    }

    #[test]
    fn reverse_2026() {
        let program = parse();
        let inputs = program.reverse(2026);
        let expected = HashSet::from(REVERSE_INPUTS);
        assert_eq!(inputs, expected);
    }
}
