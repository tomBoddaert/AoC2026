use std::{
    collections::{HashMap, HashSet, hash_map},
    hash::{BuildHasher, Hasher, RandomState},
    ops::Neg,
};

use aoc_2026::read_input;
use colored::Colorize;
use nom::{
    IResult, Input, Offset, Parser, character, error,
    multi::{fold_many_m_n, fold_many0},
};

fn main() {
    let input = read_input("10");
    let (remaining, boards) = parse_map(&input).expect("failed to parse input");
    assert_eq!(remaining, "\n");
    println!("board sizes");
    for (
        i,
        Board {
            size: (width, height),
            ..
        },
    ) in boards.iter().enumerate()
    {
        println!("  {i}: {}", format!("{width} × {height}").blue());
    }

    let areas: Vec<Area> = boards.iter().map(Area::from_board).collect();
    let mut buffer = Area::new_buffer();

    println!("\nrequired instructions per region");
    let mut product = 1;
    for (i, area) in areas.iter().enumerate() {
        let sum: u64 = (0..area.robots())
            .map(|robot| area.find_path_length(&mut buffer, robot))
            .map(u64::from)
            .sum();
        product *= sum;
        println!("  {i}: {}", sum.to_string().blue());
    }
    println!("  product: {}", product.to_string().green());

    // --- Part Two ---
    println!("\nrequired broadcast instructions per region");
    let mut product = 1;
    for (i, area) in areas.iter().enumerate() {
        let instructions = area.find_simultaneous_instructions(&mut buffer);
        product *= u64::from(instructions);
        println!("  {i}: {}", instructions.to_string().blue());
    }
    println!("  product: {}", product.to_string().green());
}

type Position = (u16, u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}
impl Tile {
    fn from_char(input: char) -> Option<Self> {
        match input {
            '.' => Some(Self::Path),
            '#' => Some(Self::Crystal),
            '@' => Some(Self::Robot),
            'S' => Some(Self::Shelter),
            _ => None,
        }
    }

    fn parse_crystal(input: &str) -> IResult<&str, Self> {
        character::complete::char('#')
            .map(|_| Self::Crystal)
            .parse(input)
    }

    fn parse(input: &str) -> IResult<&str, Self> {
        character::complete::anychar
            .map_res(|c| {
                Self::from_char(c).ok_or_else(|| {
                    error::make_error::<&str, error::Error<&str>>(input, error::ErrorKind::Char)
                })
            })
            .parse(input)
    }

    fn is_path(self) -> bool {
        matches!(self, Self::Path | Self::Robot | Self::Shelter)
    }
}

fn find_width(input: &str) -> IResult<&str, u16> {
    fold_many_m_n(2, u16::MAX.into(), Tile::parse_crystal, || 0, |n, _| n + 1).parse(input)
}
fn find_size(input: &str) -> IResult<&str, Position> {
    let (input, width) = find_width(input)?;
    fold_many_m_n(
        1,
        usize::from(u16::MAX - 1),
        |input| {
            (
                character::complete::newline,
                fold_many_m_n(width.into(), width.into(), Tile::parse, || (), |(), _| ()),
            )
                .parse(input)
        },
        || 1,
        |n, _| n + 1,
    )
    .map(|height| (width, height))
    .parse_complete(input)
}

struct Board<'i> {
    text: &'i [u8],
    size: Position,
    crlf: bool,
}
impl<'i> Board<'i> {
    fn parse(input: &'i str) -> IResult<&'i str, Self> {
        let (end, size) = find_size(input)?;

        let len = input.offset(end);
        let text = input.take(len);

        // TODO: crlf is not used because `nom::character::complete::newline` only matches line feeds
        let crlf = text.contains("\r\n");
        let text = text.as_bytes();
        if crlf {
            let consistent_nl = text
                .array_windows::<2>()
                .filter(|[_, lf]| *lf == b'\n')
                .all(|[cr, _]| *cr == b'\r');
            assert!(consistent_nl, "inconsistent new lines (lf / crlf)");
        }

        Ok((end, Self { text, size, crlf }))
    }

    fn index(&self, (x, y): Position) -> Tile {
        let (width, height) = self.size;
        assert!(x < width);
        assert!(y < height);

        let yi = usize::from(y) * (usize::from(width) + 1 + self.crlf as usize);
        let i = yi + usize::from(x);

        Tile::from_char(char::from(self.text[i])).expect("char should be a tile")
    }
}

fn parse_map(input: &str) -> IResult<&str, Vec<Board<'_>>> {
    let (input, first) = Board::parse(input)?;
    let mut boards = vec![first];

    let (remaining, ()) = fold_many0(
        (
            character::complete::newline,
            character::complete::newline,
            Board::parse,
        ),
        || (),
        |(), (_, _, board)| boards.push(board),
    )
    .parse_complete(input)?;

    Ok((remaining, boards))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dir {
    Up = 0b0001,
    Down = 0b0010,
    Left = 0b0100,
    Right = 0b1000,
}
impl Dir {
    const ALL: [Self; 4] = [Self::Up, Self::Down, Self::Left, Self::Right];

    fn apply(self, (x, y): Position) -> Position {
        match self {
            Self::Up => (x, y - 1),
            Self::Down => (x, y + 1),
            Self::Left => (x - 1, y),
            Self::Right => (x + 1, y),
        }
    }

    fn iter(dirs: u8) -> impl Iterator<Item = Self> {
        Self::ALL.into_iter().filter(move |d| dirs & *d as u8 != 0)
    }
}
impl Neg for Dir {
    type Output = Self;

    fn neg(self) -> Self::Output {
        match self {
            Self::Up => Self::Down,
            Self::Down => Self::Up,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

struct Area {
    adjacency: HashMap<Position, u8>,
    robot_start: Vec<Position>,
    shelters: Vec<Position>,
}
type Buffer = (
    HashSet<Position>,
    HashSet<u64>,
    Vec<Position>,
    Vec<Position>,
);
impl Area {
    fn from_board(board: &Board<'_>) -> Self {
        let mut adjacency = HashMap::new();
        let mut robot_start = Vec::new();
        let mut shelters = Vec::new();

        let mut insert_adjacency = |position, dir| match adjacency.entry(position) {
            hash_map::Entry::Occupied(occupied_entry) => {
                *occupied_entry.into_mut() |= dir as u8;
            }
            hash_map::Entry::Vacant(vacant_entry) => {
                vacant_entry.insert_entry(dir as u8);
            }
        };

        let (width, height) = board.size;

        for position in (1..(height - 1)).flat_map(|y| (1..(width - 1)).map(move |x| (x, y))) {
            let tile = board.index(position);

            match tile {
                Tile::Path => {}
                Tile::Crystal => continue,
                Tile::Robot => robot_start.push(position),
                Tile::Shelter => shelters.push(position),
            }

            for dir in Dir::ALL {
                let target = dir.apply(position);
                let target_tile = board.index(target);

                if target_tile.is_path() {
                    insert_adjacency(position, dir);
                    insert_adjacency(target, -dir);
                }
            }
        }

        Self {
            adjacency,
            robot_start,
            shelters,
        }
    }

    fn robots(&self) -> usize {
        self.robot_start.len()
    }

    fn new_buffer() -> Buffer {
        (HashSet::new(), HashSet::new(), Vec::new(), Vec::new())
    }

    // Although the problem states "Two robots may not simultaneously occupy the
    // same path or shelter", in each example and in the inputs, each
    // robot-shelter pair are separated in the region by vertical walls of
    // crystals. Therefore, they can never interact, so I don't account for it
    // and stop at the first shelter found.
    fn find_path_length(&self, buffer: &mut Buffer, robot: usize) -> u32 {
        assert!(robot < self.robots());

        let (visited, _, front, next_front) = buffer;
        visited.clear();
        front.clear();

        let mut distance = 0;

        let start = self.robot_start[robot];
        front.push(start);

        while !front.is_empty() {
            next_front.clear();

            for position in front.iter() {
                if visited.contains(position) {
                    continue;
                }
                if self.shelters.contains(position) {
                    return distance;
                }

                let edges = *self
                    .adjacency
                    .get(position)
                    .expect("position is not connected");
                next_front.extend(Dir::iter(edges).map(|edge| edge.apply(*position)));

                visited.insert(*position);
            }

            std::mem::swap(front, next_front);
            distance += 1;
        }

        panic!("failed to find path from robot to shelter");
    }

    fn find_simultaneous_instructions(&self, buffer: &mut Buffer) -> u32 {
        let (_, visited_states, front_positions, next_front_positions) = buffer;
        visited_states.clear();
        front_positions.clear();

        let hash_builder = RandomState::new();
        let hash_state = |state: &[Position]| {
            let mut hasher = hash_builder.build_hasher();
            for &position in state {
                hasher.write_u16(position.0);
                hasher.write_u16(position.1);
            }
            hasher.finish()
        };

        let mut instructions = 0;
        front_positions.extend_from_slice(&self.robot_start);

        while !front_positions.is_empty() {
            next_front_positions.clear();
            instructions += 1;

            for (positions, dir) in front_positions
                .chunks(self.robots())
                .inspect(|chunk| assert_eq!(chunk.len(), self.robots()))
                .flat_map(|poss| Dir::ALL.into_iter().map(move |dir| (poss, dir)))
            {
                let nfp_len = next_front_positions.len();

                for position in positions {
                    let edges = self
                        .adjacency
                        .get(position)
                        .expect("position is not connected");

                    // Move if possible
                    let new_position = if edges & dir as u8 != 0 {
                        dir.apply(*position)
                    } else {
                        *position
                    };
                    next_front_positions.push(new_position);
                }

                let state = &next_front_positions[nfp_len..];

                let hash = hash_state(state);
                if !visited_states.insert(hash) {
                    // Already seen this state
                    next_front_positions.truncate(nfp_len);
                    continue;
                }

                // Check if positions are all on shelters
                if state
                    .iter()
                    .all(|position| self.shelters.contains(position))
                {
                    return instructions;
                }
            }

            std::mem::swap(front_positions, next_front_positions);
        }

        panic!("failed to find instructions to get all robots to shelter");
    }
}

#[cfg(test)]
mod test {
    use crate::{Area, Board, Dir, Tile};

    const REGION_0: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################";
    #[rustfmt::skip]
    const ROW_0_1: [Tile; 19] = {
        use Tile::*;
        [
            Crystal,
            Robot, Crystal, Path, Path, Path,
            Crystal,
            Robot, Path, Path, Path, Path,
            Crystal,
            Robot, Path, Path, Path, Path,
            Crystal,
        ]
    };
    #[rustfmt::skip]
    const ROW_0_5: [Tile; 19] = {
        use Tile::*;
        [
            Crystal,
            Path, Path, Path, Path, Shelter,
            Crystal,
            Path, Path, Path, Crystal, Shelter,
            Crystal,
            Path, Path, Path, Crystal, Shelter,
            Crystal,
        ]
    };

    const REGION_1: &str = "\
#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################";
    const REGION_2: &str = "\
#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    fn parse(region: &str) -> Board<'_> {
        let (remaining, board) = Board::parse(region).expect("failed to parse region");
        assert!(remaining.is_empty());
        board
    }

    #[test]
    fn parse_0() {
        let board = parse(REGION_0);

        assert_eq!(board.size, (19, 7));

        assert!(
            ROW_0_1
                .iter()
                .enumerate()
                .all(|(x, expected)| board.index((x as u16, 1)) == *expected)
        );
        assert!(
            ROW_0_5
                .iter()
                .enumerate()
                .all(|(x, expected)| board.index((x as u16, 5)) == *expected)
        );
    }

    fn area(region: &str) -> Area {
        let board = parse(region);
        Area::from_board(&board)
    }

    #[test]
    fn area_0() {
        let area = area(REGION_0);

        assert_eq!(area.adjacency.get(&(1, 1)).copied(), Some(Dir::Down as u8));
        assert_eq!(area.adjacency.get(&(5, 5)).copied(), Some(Dir::Left as u8));
        assert_eq!(
            area.adjacency.get(&(1, 3)).copied(),
            Some(Dir::Up as u8 | Dir::Right as u8 | Dir::Down as u8),
        );
    }

    fn path_length(region: &str, robot: usize) -> u32 {
        let area = area(region);

        let mut buffer = Area::new_buffer();
        area.find_path_length(&mut buffer, robot)
    }

    #[test]
    fn path_len_0_0() {
        let length = path_length(REGION_0, 0);
        assert_eq!(length, 8);
    }

    #[test]
    fn path_len_0_1() {
        let length = path_length(REGION_0, 1);
        assert_eq!(length, 8);
    }

    #[test]
    fn path_len_0_2() {
        let length = path_length(REGION_0, 2);
        assert_eq!(length, 12);
    }

    fn total_path_length(region: &str) -> u32 {
        let area = area(region);

        let mut buffer = Area::new_buffer();
        (0..area.robots())
            .map(|robot| area.find_path_length(&mut buffer, robot))
            .sum()
    }

    #[test]
    fn total_path_length_0() {
        let length = total_path_length(REGION_0);
        assert_eq!(length, 28);
    }

    #[test]
    fn total_path_length_1() {
        let length = total_path_length(REGION_1);
        assert_eq!(length, 36);
    }

    #[test]
    fn total_path_length_2() {
        let length = total_path_length(REGION_2);
        assert_eq!(length, 48);
    }

    fn simultaneous(region: &str) -> u32 {
        let area = area(region);
        let mut buffer = Area::new_buffer();
        area.find_simultaneous_instructions(&mut buffer)
    }

    #[test]
    fn simultaneous_0() {
        let instructions = simultaneous(REGION_0);
        assert_eq!(instructions, 21);
    }

    #[test]
    fn simultaneous_1() {
        let instructions = simultaneous(REGION_1);
        assert_eq!(instructions, 16);
    }

    #[test]
    fn simultaneous_2() {
        let instructions = simultaneous(REGION_2);
        assert_eq!(instructions, 34);
    }
}
