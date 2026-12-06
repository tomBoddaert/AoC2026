use std::collections::{HashMap, HashSet, hash_map};

use aoc_2026::read_input;
use colored::Colorize;
use nom::{
    IResult, Parser,
    character::{self, complete},
    multi::{separated_list0, separated_list1},
};

fn main() {
    let input = read_input("06");
    let (remaining, mut graph) = parse_graph(&input).expect("failed to parse input graph");
    assert_eq!(remaining, "\n");

    make_undirected(&mut graph);
    let grid = Grid::new(&graph);
    let Size { width, height, .. } = grid.size;
    println!("size of grid: {}", format!("{} × {}", width, height).blue());
    assert_eq!(width % 2, 1);
    assert_eq!(height % 2, 1);
    let mid_x = width / 2;
    let mid_y = height / 2;

    let middle = grid.grid[mid_y * width + mid_x];
    println!("\nmiddle light: {}", middle.to_string().green());

    // --- Part Two ---
    let [light_1_pos, light_2_pos, light_3_pos] = [1, 2, 3].map(|id| grid.find(id));
    println!(
        "\noriginal positions:\n  1: {}\n  2: {}\n  3: {}",
        format!("{: >2}, {: >2}", light_1_pos.0, light_1_pos.0).blue(),
        format!("{: >2}, {: >2}", light_2_pos.0, light_2_pos.0).blue(),
        format!("{: >2}, {: >2}", light_3_pos.0, light_3_pos.0).blue(),
    );

    #[rustfmt::skip]
    let pre_matrix = nalgebra::matrix![
        light_1_pos.0, light_2_pos.0, light_3_pos.0;
        light_1_pos.1, light_2_pos.1, light_3_pos.1;
                    1,             1,             1;
    ].map(|n| n as f64);
    #[rustfmt::skip]
    let post_matrix = nalgebra::matrix![
        47., 29., 56.;
        30., 59., 35.;
         1.,  1.,  1.;
    ];
    let transform = post_matrix * pre_matrix.try_inverse().expect("failed to invert matrix");

    let light_2026_pos = grid.find(2026);
    let transformed = (transform
        * nalgebra::vector![light_2026_pos.0, light_2026_pos.1, 1].map(|n| n as f64))
    .map(float_to_int);
    assert_eq!(transformed[2], 1);
    println!(
        "2026 transformed position: {}",
        format!("{},{}", transformed[0], transformed[1]).green()
    );
}

type Graph = HashMap<u64, HashSet<u64>>;

fn parse_line(input: &str) -> IResult<&str, (u64, HashSet<u64>)> {
    (
        complete::u64,
        character::char('-'),
        separated_list1(character::char(','), complete::u64).map(HashSet::from_iter),
    )
        .map(|(from, _, to)| (from, to))
        .parse_complete(input)
}

fn parse_graph(input: &str) -> IResult<&'_ str, Graph> {
    separated_list0(complete::newline, parse_line)
        .map(HashMap::from_iter)
        .parse_complete(input)
}

fn make_undirected(graph: &mut Graph) {
    let keys: Vec<u64> = graph.keys().copied().collect();

    for &key in &keys {
        let set = std::mem::take(graph.get_mut(&key).unwrap());

        for &connection in &set {
            match graph.entry(connection) {
                hash_map::Entry::Occupied(mut occupied_entry) => {
                    occupied_entry.get_mut().insert(key);
                }
                hash_map::Entry::Vacant(vacant_entry) => {
                    vacant_entry.insert(HashSet::from([key]));
                }
            }
        }

        *graph.get_mut(&key).unwrap() = set;
    }
}

#[derive(Clone, Debug)]
struct SideWalk<'a> {
    graph: &'a Graph,
    previous: u64,
    node: u64,
    connections: &'a HashSet<u64>,
}
impl<'a> SideWalk<'a> {
    fn new(graph: &'a Graph, corner: u64, dir: u64) -> Self {
        let connections = graph.get(&dir).expect("failed to get dir node in graph");

        Self {
            graph,
            previous: corner,
            node: dir,
            connections,
        }
    }
}
impl Iterator for SideWalk<'_> {
    type Item = u64;

    fn next(&mut self) -> Option<Self::Item> {
        let Self {
            graph,
            previous,
            node,
            connections,
        } = self;

        if connections.len() < 3 {
            assert!(connections.len() > 1);
            return None;
        }

        let (next, next_connections) = connections
            .iter()
            .filter(|&next| next != previous)
            .map(|next| (next, graph.get(next).expect("failed to find node in graph")))
            .find(|(_, connections)| connections.len() < 4)
            .expect("failed to find next node in side walk");

        *previous = *node;
        *node = *next;
        *connections = next_connections;

        Some(*next)
    }
}

#[derive(Clone, Copy, Debug)]
struct Size {
    top_left: u64,
    right: u64,
    down: u64,
    width: usize,
    height: usize,
}
impl Size {
    fn find(graph: &Graph) -> Self {
        let Some((&top_left, right_down)) = graph.iter().find(|(k, v)| v.len() == 2) else {
            panic!("no node with connectivity 2 found");
        };

        let [right, down] = {
            let mut iter = right_down.iter().copied();
            std::array::from_fn(|_| iter.next().unwrap())
        };

        let width = Self::walk(graph, top_left, right);
        let height = Self::walk(graph, top_left, down);

        Self {
            top_left,
            right,
            down,
            width,
            height,
        }
    }

    fn walk(graph: &Graph, top_left: u64, dir: u64) -> usize {
        SideWalk::new(graph, top_left, dir).count() + 2
    }
}

struct Grid {
    size: Size,
    grid: Box<[u64]>,
}
impl Grid {
    fn new(graph: &Graph) -> Self {
        let size = Size::find(graph);
        let Size {
            top_left,
            right,
            down,
            width,
            height,
        } = size;

        let mut grid = vec![u64::MAX; width * height].into_boxed_slice();

        // Top-left corner
        // ```
        // tl r ...
        // d  ...
        // ...
        // ```
        grid[0] = top_left;
        grid[1] = right;
        grid[width] = down;

        // Top and left sides
        for (rel_pos, node) in SideWalk::new(graph, top_left, right).enumerate() {
            let pos = rel_pos + 2;
            grid[pos] = node;
        }
        for (rel_pos, node) in SideWalk::new(graph, top_left, down).enumerate() {
            let pos = rel_pos + 2;
            grid[width * pos] = node;
        }

        diagonals(width - 1, height - 1, |x_left, y_up| {
            let x = x_left + 1;
            let y = y_up + 1;

            let upper_lefter = grid[width * y_up + x_left];
            let upper = grid[width * y_up + x];
            let lefter = grid[width * y + x_left];

            let upper_connections = graph
                .get(&upper)
                .expect("failed to find upper node in graph");
            let lefter_connections = graph
                .get(&lefter)
                .expect("failed to find lefter node in graph");

            let node = upper_connections
                .intersection(lefter_connections)
                .copied()
                .find(|&common| common != upper_lefter)
                .expect("failed to find next node in grid");

            grid[width * y + x] = node;
        });

        Self { size, grid }
    }

    fn find(&self, id: u64) -> (usize, usize) {
        let Size { width, .. } = self.size;

        self.grid
            .iter()
            .copied()
            .enumerate()
            .find_map(|(index, id2)| (id2 == id).then_some((index % width, index / width)))
            .expect("failed to find light in grid")
    }
}

fn diagonals<F>(width: usize, height: usize, mut f: F)
where
    F: FnMut(usize, usize),
{
    for diagonal in 0..=(width + height - 2) {
        for y in (diagonal + 1).saturating_sub(width)..(diagonal + 1).min(height) {
            let x = diagonal - y;
            f(x, y);
        }
    }
}

fn float_to_int(f: f64) -> i64 {
    let ep = 1e-12;
    let rounded = f.round();
    assert!(
        (-ep..ep).contains(&(f - rounded)),
        "rounded {f} to {rounded} with difference {} too large",
        f - rounded,
    );
    rounded as i64
}

#[cfg(test)]
mod test {
    use std::collections::{HashMap, HashSet};

    use crate::{Size, create_grid, diagonals, make_undirected, parse_graph};

    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
    const GRID: [u64; 9] = [
        4, 9, 2, //
        1, 6, 5, //
        3, 8, 7,
    ];

    #[test]
    fn parse() {
        let (remaining, graph) = parse_graph(INPUT).expect("failed to parse");
        assert!(remaining.is_empty());

        let expected = HashMap::from(
            [
                (7u64, [8u64].as_ref()),
                (6, &[9, 8]),
                (1, &[4, 6]),
                (5, &[7, 6, 2]),
                (9, &[2, 4]),
                (3, &[1]),
                (8, &[3]),
            ]
            .map(|(k, v)| (k, HashSet::from_iter(v.iter().copied()))),
        );
        assert_eq!(graph, expected);
    }

    #[test]
    fn undirected() {
        let (_, mut graph) = parse_graph(INPUT).expect("failed to parse");

        make_undirected(&mut graph);

        let expected = HashMap::from(
            [
                (7u64, [8u64, 5].as_ref()),
                (6, &[9, 8, 1, 5]),
                (1, &[4, 6, 3]),
                (5, &[7, 6, 2]),
                (9, &[2, 4, 6]),
                (3, &[1, 8]),
                (8, &[3, 7, 6]),
                (4, &[1, 9]),
                (2, &[5, 9]),
            ]
            .map(|(k, v)| (k, HashSet::from_iter(v.iter().copied()))),
        );
        assert_eq!(graph, expected);
    }

    #[test]
    fn size() {
        let (_, mut graph) = parse_graph(INPUT).expect("failed to parse");
        make_undirected(&mut graph);

        let size = Size::find(&graph);
        assert_eq!(size.width, 3);
        assert_eq!(size.height, 3);
        assert!([4, 2, 3, 7].contains(&size.top_left));
    }

    #[test]
    fn grid() {
        let (_, mut graph) = parse_graph(INPUT).expect("failed to parse");
        make_undirected(&mut graph);

        let size = Size {
            top_left: 4,
            right: 9,
            down: 1,
            width: 3,
            height: 3,
        };

        let grid = create_grid(&graph, size);
        assert_eq!(&*grid, &GRID);
    }

    #[test]
    fn diagonals_3_4() {
        let width = 3;
        let height = 4;
        // ```
        // 0 1 2
        // 1 2 3
        // 2 3 4
        // 3 4 5
        // ```
        let mut expected = [
            // 0
            (0, 0),
            // 1
            (1, 0),
            (0, 1),
            // 2
            (2, 0),
            (1, 1),
            (0, 2),
            // 3
            (2, 1),
            (1, 2),
            (0, 3),
            // 4
            (2, 2),
            (1, 3),
            // 5
            (2, 3),
        ]
        .into_iter();

        diagonals(width, height, |x, y| {
            assert_eq!(Some((x, y)), expected.next());
        });

        assert_eq!(expected.len(), 0);
    }
}
