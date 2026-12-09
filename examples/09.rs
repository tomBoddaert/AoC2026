use std::fmt;

use aoc_2026::read_input;
use colored::Colorize;
use nom::{
    IResult, Input, Offset, Parser,
    branch::alt,
    character::{self, complete},
    multi::many1_count,
};

fn main() {
    let input = read_input("09");
    let (remaining, mut board) = Board::parse(&input).expect("failed to parse input");
    assert_eq!(remaining, "\n");
    println!(
        "board size: {}",
        format!("{} × {}", board.width, board.height).blue(),
    );

    board.resolve_possible();
    let print_time = board.print_time();
    println!("\nprint time: {}", format!("{print_time} µs").green());
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dir {
    Up = 0b0001,
    Down = 0b0010,
    Left = 0b0100,
    Right = 0b1000,
}
impl Dir {
    fn from_mask_2(mask: u8) -> [Self; 2] {
        assert_eq!(mask.count_ones(), 2);
        let mut output = [Self::Up; 2];
        let mut i = 0;

        if mask & Self::Up as u8 != 0 {
            output[0] = Self::Up;
            i = 1;
        }
        if mask & Self::Down as u8 != 0 {
            output[i] = Self::Down;
            i += 1;
        }
        if mask & Self::Left as u8 != 0 {
            output[i] = Self::Left;
            i += 1;
        }
        if mask & Self::Right as u8 != 0 {
            output[i] = Self::Right;
        }

        output
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tile {
    Obstruction,
    Damaged,
    Vertical,
    Horizontal,
    BelowRight,
    BelowLeft,
    AboveRight,
    AboveLeft,
}
impl Tile {
    fn parse(input: &str) -> IResult<&str, Self> {
        alt((
            character::char('#').map(|_| Self::Obstruction),
            character::char('.').map(|_| Self::Damaged),
            character::char('|').map(|_| Self::Vertical),
            character::char('-').map(|_| Self::Horizontal),
            character::char('F').map(|_| Self::BelowRight),
            character::char('7').map(|_| Self::BelowLeft),
            character::char('L').map(|_| Self::AboveRight),
            character::char('J').map(|_| Self::AboveLeft),
        ))
        .parse(input)
    }
    fn to_char(self) -> char {
        match self {
            Tile::Obstruction => '#',
            Tile::Damaged => '.',
            Tile::Vertical => '|',
            Tile::Horizontal => '-',
            Tile::BelowRight => 'F',
            Tile::BelowLeft => '7',
            Tile::AboveRight => 'L',
            Tile::AboveLeft => 'J',
        }
    }

    fn from_dirs(dirs: [Dir; 2]) -> Self {
        match dirs {
            [Dir::Up, Dir::Down] | [Dir::Down, Dir::Up] => Self::Vertical,
            [Dir::Left, Dir::Right] | [Dir::Right, Dir::Left] => Self::Horizontal,
            [Dir::Down, Dir::Right] | [Dir::Right, Dir::Down] => Self::BelowRight,
            [Dir::Down, Dir::Left] | [Dir::Left, Dir::Down] => Self::BelowLeft,
            [Dir::Up, Dir::Right] | [Dir::Right, Dir::Up] => Self::AboveRight,
            [Dir::Up, Dir::Left] | [Dir::Left, Dir::Up] => Self::AboveLeft,

            _ => panic!("no tile matching {dirs:?}"),
        }
    }

    fn print_time(self) -> usize {
        match self {
            Tile::Vertical => 2,
            Tile::Horizontal => 3,
            Tile::BelowRight => 5,
            Tile::BelowLeft => 7,
            Tile::AboveRight => 11,
            Tile::AboveLeft => 13,
            Tile::Obstruction | Tile::Damaged => 0,
        }
    }
}

fn find_board_row_width(input: &str) -> IResult<&str, usize> {
    many1_count(character::satisfy(|c| "#.|-F7LJ".contains(c))).parse_complete(input)
}
fn find_board_size(input: &str) -> IResult<&str, (usize, usize)> {
    let (mut remaining, width) = find_board_row_width(input)?;
    let mut height = 1;

    while let Ok((i, _)) = complete::newline::<&str, nom::error::Error<&str>>(remaining) {
        let (i, w) = match find_board_row_width(i) {
            Ok(value) => value,
            Err(nom::Err::Incomplete(_) | nom::Err::Error(_)) => break,
            Err(err) => return Err(err),
        };

        if w != width {
            let length = remaining.offset(i);
            return Err(nom::Err::Error(nom::error::make_error(
                remaining.take(length),
                nom::error::ErrorKind::SeparatedNonEmptyList,
            )));
        }

        remaining = i;
        height += 1;
    }

    Ok((remaining, (width, height)))
}
fn parse_board_row<'i>(
    input: &'i str,
    board: &mut Vec<Tile>,
    width: usize,
) -> IResult<&'i str, ()> {
    let (mut input, tile) = Tile::parse(input)?;
    board.push(tile);

    for _ in 1..width {
        let (i, tile) = Tile::parse(input)?;
        input = i;
        board.push(tile);
    }

    Ok((input, ()))
}

struct Board {
    width: usize,
    height: usize,
    tiles: Vec<Tile>,
}
impl Board {
    fn parse(input: &str) -> IResult<&str, Self> {
        let (_, (width, height)) = find_board_size(input)?;

        let mut tiles = Vec::with_capacity(width * height);

        let (mut input, ()) = parse_board_row(input, &mut tiles, width)?;
        for _ in 1..height {
            input = complete::newline(input)?.0;
            input = parse_board_row(input, &mut tiles, width)?.0;
        }

        Ok((
            input,
            Self {
                width,
                height,
                tiles,
            },
        ))
    }

    fn resolve_possible_pass(&mut self) -> bool {
        let Self {
            width,
            height,
            tiles,
        } = self;
        let (width, height) = (*width, *height);
        let mut updated = false;

        for (x, y) in (0..self.height).flat_map(|y| (0..self.width).map(move |x| (x, y))) {
            if !matches!(tiles[y * width + x], Tile::Damaged) {
                continue;
            };

            let mut incoming = 0;
            let mut possible = 0;

            if let Some(yu) = y.checked_sub(1) {
                match tiles[yu * width + x] {
                    Tile::Vertical | Tile::BelowRight | Tile::BelowLeft => {
                        incoming |= Dir::Up as u8;
                    }
                    Tile::Damaged => {
                        possible |= Dir::Up as u8;
                    }
                    Tile::Obstruction | Tile::Horizontal | Tile::AboveRight | Tile::AboveLeft => {}
                }
            }

            if let Some(xl) = x.checked_sub(1) {
                match tiles[y * width + xl] {
                    Tile::Horizontal | Tile::BelowRight | Tile::AboveRight => {
                        incoming |= Dir::Left as u8;
                    }
                    Tile::Damaged => {
                        possible |= Dir::Left as u8;
                    }
                    Tile::Obstruction | Tile::Vertical | Tile::BelowLeft | Tile::AboveLeft => {}
                }
            }

            let yd = y + 1;
            if yd < height {
                match tiles[yd * width + x] {
                    Tile::Vertical | Tile::AboveRight | Tile::AboveLeft => {
                        incoming |= Dir::Down as u8;
                    }
                    Tile::Damaged => {
                        possible |= Dir::Down as u8;
                    }
                    Tile::Obstruction | Tile::Horizontal | Tile::BelowRight | Tile::BelowLeft => {}
                }
            }

            let xr = x + 1;
            if xr < width {
                match tiles[y * width + xr] {
                    Tile::Horizontal | Tile::BelowLeft | Tile::AboveLeft => {
                        incoming |= Dir::Right as u8;
                    }
                    Tile::Damaged => {
                        possible |= Dir::Right as u8;
                    }
                    Tile::Obstruction | Tile::Vertical | Tile::BelowRight | Tile::AboveRight => {}
                }
            }

            let mut resolve_tile = |mask| {
                let dirs = Dir::from_mask_2(mask);
                let tile = Tile::from_dirs(dirs);
                tiles[y * width + x] = tile;
            };

            match incoming.count_ones() {
                0..=1 => {}
                2 => {
                    resolve_tile(incoming);
                    updated = true;
                    continue;
                }
                3..=4 => panic!(),
                5.. => unreachable!(),
            }

            possible |= incoming;
            match possible.count_ones() {
                0..=1 | 3..=4 => {}
                2 => {
                    resolve_tile(possible);
                    updated = true;
                }
                5.. => unreachable!(),
            }
        }

        updated
    }

    fn resolve_possible(&mut self) {
        while self.resolve_possible_pass() {}
    }

    fn print_time(&self) -> usize {
        let Self {
            width,
            height,
            tiles,
        } = self;
        let (width, height) = (*width, *height);

        (0..height)
            .flat_map(|y| (0..width).map(move |x| (x, y)))
            .map(|(x, y)| tiles[y * width + x].print_time() * (1 + y + 1000 * x))
            .sum()
    }
}
impl fmt::Display for Board {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self {
            width,
            height,
            tiles,
        } = self;
        let (width, height) = (*width, *height);

        let mut buffer = String::new();
        let display_row = |buffer: &mut String, f: &mut fmt::Formatter, y| {
            buffer.clear();
            buffer.extend((0..width).map(|x| Tile::to_char(tiles[y * width + x])));
            f.pad(buffer)
        };

        display_row(&mut buffer, f, 0)?;
        for y in 1..height {
            f.write_str("\n")?;
            display_row(&mut buffer, f, y)?;
        }

        Ok(())
    }
}

#[cfg(test)]
mod test {
    use crate::{Board, Tile, find_board_size};

    const CASE_0: &str = "\
...#..
......
F...F.
L..7..
......
...#..";
    #[rustfmt::skip]
    const PARSED_0: [Tile; 36] = {
        use Tile::*;
        [
            Damaged,    Damaged, Damaged, Obstruction, Damaged,    Damaged,
            Damaged,    Damaged, Damaged, Damaged,     Damaged,    Damaged,
            BelowRight, Damaged, Damaged, Damaged,     BelowRight, Damaged,
            AboveRight, Damaged, Damaged, BelowLeft,   Damaged,    Damaged,
            Damaged,    Damaged, Damaged, Damaged,     Damaged,    Damaged,
            Damaged,    Damaged, Damaged, Obstruction, Damaged,    Damaged,
        ]
    };
    const SOLVED_0: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";
    const TIME_0: usize = 290521;

    fn parse(input: &str) -> Board {
        let (remaining, board) = Board::parse(input).expect("failed to parse test input");
        assert!(remaining.is_empty());
        board
    }

    #[test]
    fn size_0() {
        let (remaining, size) = find_board_size(CASE_0).expect("failed to parse test input 0");
        assert!(remaining.is_empty());

        assert_eq!(size, (6, 6));
    }

    #[test]
    fn parse_0() {
        let board = parse(CASE_0);
        assert_eq!(&board.tiles, &PARSED_0);
    }

    #[test]
    fn solve_0() {
        let mut board = parse(CASE_0);

        board.resolve_possible();
        let solved = board.to_string();
        assert_eq!(solved, SOLVED_0);
    }

    #[test]
    fn time_0() {
        let board = parse(SOLVED_0);
        assert_eq!(board.print_time(), TIME_0);
    }
}
