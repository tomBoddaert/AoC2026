use std::{collections::HashSet, hash::Hash, ops::Add};

use aoc_2026::read_input;
use colored::Colorize;

fn main() {
    let map_input = read_input("03");
    let map = Map::parse(&map_input);
    println!(
        "map dimensions: {}",
        format!("{} × {}", map.width(), map.height()).blue()
    );

    let tree_squares = map.count_squares();
    println!(
        "\nnumber of tree squares: {}",
        tree_squares.to_string().green(),
    );

    // --- Part Two ---
    let rotated_tree_squares = map.count_rotated_squares();
    println!(
        "\nnumber of rotated tree squares: {}",
        rotated_tree_squares.to_string().green(),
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
impl Position {
    fn square_positions(self, size: i32) -> [Self; 3] {
        [
            self + Self { x: size, y: 0 },
            self + Self { x: 0, y: size },
            self + Self { x: size, y: size },
        ]
    }

    fn rotated_square_positions(self, delta: Self) -> [Self; 3] {
        [
            self + delta,
            self + Self {
                x: delta.x - delta.y,
                y: delta.x + delta.y,
            },
            self + Self {
                x: -delta.y,
                y: delta.x,
            },
        ]
    }
}

#[derive(Clone, Debug)]
struct Map {
    trees: HashSet<Position>,
    size: Position,
}
impl Map {
    fn parse(string: &str) -> Self {
        let mut width = 0;
        let mut height = 0;

        let mut trees = HashSet::new();

        for (y, row) in string.split('\n').enumerate() {
            if row.is_empty() {
                break;
            }
            if width == 0 {
                width = row.len();
            } else {
                assert_eq!(
                    row.len(),
                    width,
                    "map row {y} different width to previous row",
                );
            }

            for (x, contents) in row.chars().enumerate() {
                match contents {
                    '#' => {
                        trees.insert(Position {
                            x: x.try_into().expect("width too large"),
                            y: y.try_into().expect("height too large"),
                        });
                    }
                    '.' => {}
                    c => panic!("invalid grid entry '{c}' ({x}, {y})"),
                }
            }

            height = y + 1;
        }

        Self {
            trees,
            size: Position {
                x: width.try_into().expect("width too large"),
                y: height.try_into().expect("height too large"),
            },
        }
    }

    fn width(&self) -> i32 {
        self.size.x
    }
    fn height(&self) -> i32 {
        self.size.y
    }

    fn all_trees<'i, I: IntoIterator<Item = &'i Position>>(&self, positions: I) -> bool {
        positions
            .into_iter()
            .all(|position| self.trees.contains(position))
    }

    fn iter_squares(&self) -> SquaresIter<'_> {
        SquaresIter {
            map: self,
            initial: Position { x: 0, y: 0 },
            size: 1,
        }
    }

    fn count_squares(&self) -> usize {
        self.iter_squares().count()
    }

    fn iter_rotated_squares(&self) -> RotatedSquaresIter<'_> {
        RotatedSquaresIter {
            map: self,
            initial: Position { x: 0, y: 0 },
            delta: Position { x: 1, y: 0 },
        }
    }

    fn count_rotated_squares(&self) -> usize {
        self.iter_rotated_squares().count()
    }
}

struct SquaresIter<'map> {
    map: &'map Map,
    initial: Position,
    size: i32,
}
impl Iterator for SquaresIter<'_> {
    type Item = (Position, i32);

    fn next(&mut self) -> Option<Self::Item> {
        let Self { map, initial, size } = self;

        loop {
            if initial.y == map.height() {
                return None;
            }

            let initial_tree = map.trees.contains(initial);
            while initial_tree && *size < (map.height() - initial.y).min(map.width() - initial.x) {
                let result = map
                    .all_trees(&initial.square_positions(*size))
                    .then_some((*initial, *size));

                *size += 1;

                if result.is_some() {
                    return result;
                }
            }

            initial.x += 1;
            if initial.x == map.width() {
                *initial = Position {
                    x: 0,
                    y: initial.y + 1,
                };
            }
            *size = 1;
        }
    }
}

// ```
//      0     dx
// 0  . # . . .    (0,       0)
// dy . . . . #    (dx,      dy)      => dx < w - x,          dy < h - y
//    . . . . .
//    # . . . .    (dx - dy, dx + dy) => dx - dy < w - x,     dx + dy < h - y
//    . . . # .    (-dy,     dx)      => dy <= x,             dx < h - y
//                                       dx < w - x, dy <= x, dx + dy < h - y
// ```
//
// ```
// dx=2, dy=3
//    # (0, 0)
//
// #
//      #
//
//   #
// ```
struct RotatedSquaresIter<'map> {
    map: &'map Map,
    initial: Position,
    delta: Position,
}
impl Iterator for RotatedSquaresIter<'_> {
    type Item = (Position, Position);

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            map,
            initial,
            delta,
        } = self;

        loop {
            if initial.y == map.height() {
                return None;
            }

            let initial_tree = map.trees.contains(initial);
            while initial_tree && delta.y <= initial.x {
                while delta.x + delta.y < map.height() - initial.y
                    && delta.x < map.width() - initial.x
                {
                    let result = map
                        .all_trees(&initial.rotated_square_positions(*delta))
                        .then_some((*initial, *delta));

                    delta.x += 1;

                    if result.is_some() {
                        return result;
                    }
                }

                *delta = Position {
                    x: 1,
                    y: delta.y + 1,
                };
            }

            initial.x += 1;
            if initial.x == map.width() {
                *initial = Position {
                    x: 0,
                    y: initial.y + 1,
                };
            }
            *delta = Position { x: 1, y: 0 };
        }
    }
}

#[cfg(test)]
mod test {
    use crate::{Map, Position};

    const CASE_1_0: &str = "#...#
.....
.....
.....
#...#";
    const CASE_1_1: &str = ".#..#
.....
.....
.#..#
.....";
    const CASE_1_2: &str = ".....
.....
.##..
.##..
.....";
    const CASE_1_3: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const CASE_2_0: &str = "#..#
.##.
.##.
#..#";
    const CASE_2_1: &str = "#...#
.....
..#.#
.....
#.#.#";
    const CASE_2_2: &str = "#...#..
.......
..#...#
.......
#...#..
.......
..#...#";
    const CASE_2_3: &str = ".##..
.##.#
.....
#.##.
..##.";

    const CASE_5_0: &str = "#.#.#
.....
#.#.#
.....
#.#.#";

    const CASE_30_0: &str = "#####
#####
#####
#####
#####";

    #[test]
    fn parse_1_0() {
        let mut map = Map::parse(CASE_1_0);

        assert_eq!(map.size, Position { x: 5, y: 5 });

        assert!(map.trees.remove(&Position { x: 0, y: 0 }));
        assert!(map.trees.remove(&Position { x: 4, y: 0 }));
        assert!(map.trees.remove(&Position { x: 0, y: 4 }));
        assert!(map.trees.remove(&Position { x: 4, y: 4 }));
        assert!(map.trees.is_empty());
    }

    #[test]
    fn parse_2_1() {
        let mut map = Map::parse(CASE_2_1);

        assert_eq!(map.size, Position { x: 5, y: 5 });

        assert!(map.trees.remove(&Position { x: 0, y: 0 }));
        assert!(map.trees.remove(&Position { x: 4, y: 0 }));
        assert!(map.trees.remove(&Position { x: 2, y: 2 }));
        assert!(map.trees.remove(&Position { x: 4, y: 2 }));
        assert!(map.trees.remove(&Position { x: 0, y: 4 }));
        assert!(map.trees.remove(&Position { x: 2, y: 4 }));
        assert!(map.trees.remove(&Position { x: 4, y: 4 }));
        assert!(map.trees.is_empty());
    }

    #[test]
    fn squares_1_0() {
        let map = Map::parse(CASE_1_0);

        let squares = map.iter_squares().collect::<Vec<_>>();
        assert_eq!(&squares, &[(Position { x: 0, y: 0 }, 4)]);
    }

    #[test]
    fn squares_1_3() {
        let map = Map::parse(CASE_1_3);

        let squares = map.iter_squares().collect::<Vec<_>>();
        assert_eq!(&squares, &[(Position { x: 1, y: 1 }, 3)]);
    }

    #[test]
    fn squares_5_0() {
        let map = Map::parse(CASE_5_0);

        let squares = map.iter_squares().collect::<Vec<_>>();
        assert_eq!(
            &squares,
            &[
                (Position { x: 0, y: 0 }, 2),
                (Position { x: 0, y: 0 }, 4),
                (Position { x: 2, y: 0 }, 2),
                (Position { x: 0, y: 2 }, 2),
                (Position { x: 2, y: 2 }, 2),
            ],
        );
    }

    #[test]
    fn count_1_1() {
        let map = Map::parse(CASE_1_1);
        assert_eq!(map.count_squares(), 1);
    }

    #[test]
    fn count_1_2() {
        let map = Map::parse(CASE_1_2);
        assert_eq!(map.count_squares(), 1);
    }

    #[test]
    fn count_2_0() {
        let map = Map::parse(CASE_2_0);
        assert_eq!(map.count_squares(), 2);
    }

    #[test]
    fn count_2_2() {
        let map = Map::parse(CASE_2_2);
        assert_eq!(map.count_squares(), 2);
    }

    #[test]
    fn count_2_3() {
        let map = Map::parse(CASE_2_3);
        assert_eq!(map.count_squares(), 2);
    }

    #[test]
    fn count_30_0() {
        let map = Map::parse(CASE_30_0);
        assert_eq!(map.count_squares(), 30);
    }

    const CASE_R1_0: &str = "#...#
.....
.....
.....
#...#";
    const CASE_R1_1: &str = ".#...
....#
.....
#....
...#.";
    const CASE_R1_2: &str = "..#..
.....
#...#
.....
..#..";
    const CASE_R1_3: &str = "....#..
.......
#......
.......
......#
.......
..#....";

    const CASE_R5_0: &str = "#.###
.##.#
##.##
.#.#.
.##.#";

    const CASE_R6_0: &str = "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#";
    const CASE_R6_1: &str = "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    const CASE_R196_0: &str = "#######
#######
#######
#######
#######
#######
#######";

    #[test]
    fn squares_r1_0() {
        let map = Map::parse(CASE_R1_0);

        let squares = map.iter_rotated_squares().collect::<Vec<_>>();
        assert_eq!(
            &squares,
            &[(Position { x: 0, y: 0 }, Position { x: 4, y: 0 })]
        );
    }

    #[test]
    fn squares_r1_3() {
        let map = Map::parse(CASE_R1_3);

        let squares = map.iter_rotated_squares().collect::<Vec<_>>();
        assert_eq!(
            &squares,
            &[(Position { x: 4, y: 0 }, Position { x: 2, y: 4 })]
        );
    }

    #[test]
    fn count_r1_1() {
        let map = Map::parse(CASE_R1_1);
        assert_eq!(map.count_rotated_squares(), 1);
    }

    #[test]
    fn count_r1_2() {
        let map = Map::parse(CASE_R1_2);
        assert_eq!(map.count_rotated_squares(), 1);
    }

    #[test]
    fn count_r5_0() {
        let map = Map::parse(CASE_R5_0);
        assert_eq!(map.count_rotated_squares(), 5);
    }

    #[test]
    fn count_r6_0() {
        let map = Map::parse(CASE_R6_0);
        assert_eq!(map.count_rotated_squares(), 6);
    }

    #[test]
    fn count_r6_1() {
        let map = Map::parse(CASE_R6_1);
        assert_eq!(map.count_rotated_squares(), 6);
    }

    #[test]
    fn count_r196_0() {
        let map = Map::parse(CASE_R196_0);
        assert_eq!(map.count_rotated_squares(), 196);
    }
}
