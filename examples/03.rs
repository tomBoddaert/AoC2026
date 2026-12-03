use std::{collections::HashSet, hash::Hash};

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
struct Position(usize, usize);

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
                        trees.insert(Position(x, y));
                    }
                    '.' => {}
                    c => panic!("invalid grid entry '{c}' ({x}, {y})"),
                }
            }

            height = y + 1;
        }

        Self {
            trees,
            size: Position(width, height),
        }
    }

    fn width(&self) -> usize {
        self.size.0
    }
    fn height(&self) -> usize {
        self.size.1
    }

    fn all_trees<'i, I: IntoIterator<Item = &'i Position>>(&self, positions: I) -> bool {
        positions
            .into_iter()
            .all(|position| self.trees.contains(position))
    }

    fn iter_squares(&self) -> SquaresIter<'_> {
        SquaresIter {
            map: self,
            y0: 0,
            x0: 0,
            size: 1,
        }
    }

    fn count_squares(&self) -> usize {
        self.iter_squares().count()
    }

    fn iter_rotated_squares(&self) -> RotatedSquaresIter<'_> {
        RotatedSquaresIter {
            map: self,
            y0: 0,
            x0: 0,
            dy: 0,
            dx: 1,
        }
    }

    fn count_rotated_squares(&self) -> usize {
        self.iter_rotated_squares().count()
    }
}

struct SquaresIter<'map> {
    map: &'map Map,
    y0: usize,
    x0: usize,
    size: usize,
}
impl Iterator for SquaresIter<'_> {
    type Item = (Position, usize);

    fn next(&mut self) -> Option<Self::Item> {
        let Self { map, y0, x0, size } = self;

        loop {
            if *y0 == map.height() {
                return None;
            }

            let initial_tree = map.trees.contains(&Position(*x0, *y0));
            while initial_tree && *size < (map.height() - *y0).min(map.width() - *x0) {
                let result = map
                    .all_trees(&[
                        Position(*x0 + *size, *y0),
                        Position(*x0 + *size, *y0 + *size),
                        Position(*x0, *y0 + *size),
                    ])
                    .then_some((Position(*x0, *y0), *size));

                *size += 1;

                if result.is_some() {
                    return result;
                }
            }

            *x0 += 1;
            if *x0 == map.width() {
                *y0 += 1;
                *x0 = 0;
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
    y0: usize,
    x0: usize,
    dy: usize,
    dx: usize,
}
impl Iterator for RotatedSquaresIter<'_> {
    type Item = (Position, Position);

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            map,
            y0,
            x0,
            dy,
            dx,
        } = self;

        loop {
            if *y0 == map.height() {
                return None;
            }

            let initial_tree = map.trees.contains(&Position(*x0, *y0));
            while initial_tree && *dy <= *x0 {
                while *dx + *dy < map.height() - *y0 && *dx < map.width() - *x0 {
                    let result = map
                        .all_trees(&[
                            Position(*x0 + *dx, *y0 + *dy),
                            Position(*x0 + *dx - *dy, *y0 + *dx + *dy),
                            Position(*x0 - *dy, *y0 + *dx),
                        ])
                        .then_some((Position(*x0, *y0), Position(*dx, *dy)));

                    *dx += 1;

                    if result.is_some() {
                        return result;
                    }
                }

                *dx = 1;
                *dy += 1;
            }

            *x0 += 1;
            if *x0 == map.width() {
                *y0 += 1;
                *x0 = 0;
            }
            *dy = 0;
            *dx = 1;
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

        assert_eq!(map.size, Position(5, 5));

        assert!(map.trees.remove(&Position(0, 0)));
        assert!(map.trees.remove(&Position(4, 0)));
        assert!(map.trees.remove(&Position(0, 4)));
        assert!(map.trees.remove(&Position(4, 4)));
        assert!(map.trees.is_empty());
    }

    #[test]
    fn parse_2_1() {
        let mut map = Map::parse(CASE_2_1);

        assert_eq!(map.size, Position(5, 5));

        assert!(map.trees.remove(&Position(0, 0)));
        assert!(map.trees.remove(&Position(4, 0)));
        assert!(map.trees.remove(&Position(2, 2)));
        assert!(map.trees.remove(&Position(4, 2)));
        assert!(map.trees.remove(&Position(0, 4)));
        assert!(map.trees.remove(&Position(2, 4)));
        assert!(map.trees.remove(&Position(4, 4)));
        assert!(map.trees.is_empty());
    }

    #[test]
    fn squares_1_0() {
        let map = Map::parse(CASE_1_0);

        let squares = map.iter_squares().collect::<Vec<_>>();
        assert_eq!(&squares, &[(Position(0, 0), 4)]);
    }

    #[test]
    fn squares_1_3() {
        let map = Map::parse(CASE_1_3);

        let squares = map.iter_squares().collect::<Vec<_>>();
        assert_eq!(&squares, &[(Position(1, 1), 3)]);
    }

    #[test]
    fn squares_5_0() {
        let map = Map::parse(CASE_5_0);

        let squares = map.iter_squares().collect::<Vec<_>>();
        assert_eq!(
            &squares,
            &[
                (Position(0, 0), 2),
                (Position(0, 0), 4),
                (Position(2, 0), 2),
                (Position(0, 2), 2),
                (Position(2, 2), 2),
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
        assert_eq!(&squares, &[(Position(0, 0), Position(4, 0))]);
    }

    #[test]
    fn squares_r1_3() {
        let map = Map::parse(CASE_R1_3);

        let squares = map.iter_rotated_squares().collect::<Vec<_>>();
        assert_eq!(&squares, &[(Position(4, 0), Position(2, 4))]);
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
