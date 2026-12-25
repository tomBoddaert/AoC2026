use std::{
    collections::{HashMap, HashSet},
    ops::Neg,
};

use nom::{
    AsChar, IResult, Input, Offset, Parser,
    bytes::complete::tag,
    character,
    multi::{fold_many_m_n, fold_many0, many1_count},
};
use petgraph::csr::IndexType;

fn main() {}

type NomError<'i> = nom::error::Error<&'i str>;
type Graph = petgraph::graph::Graph<(), u64, petgraph::prelude::Undirected>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
struct SmallPosition {
    x: u8,
    y: u8,
}
impl SmallPosition {
    // ```
    // ##1##
    // #   #
    // 0   2
    // #   #
    // ##3##
    // ```
    fn mundane_door_position(side_length: u8, door: u8) -> Self {
        assert!(door < 4);
        let mid = side_length / 2;
        Self {
            x: mid * (door & (0b10 | !(door >> 1))),
            y: mid * ((door & (door << 1)) | ((door & 1) ^ 1)),
        }
    }

    fn mundane_door_number(self, side_length: u8) -> Option<usize> {
        let Self { x, y } = self;
        if x == 0 {
            Some(0)
        } else if y == 0 {
            Some(1)
        } else if x == side_length - 1 {
            Some(2)
        } else if y == side_length - 1 {
            Some(3)
        } else {
            None
        }
    }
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

    fn apply_mundane(self, SmallPosition { x, y }: SmallPosition) -> SmallPosition {
        match self {
            Self::Up => SmallPosition { x, y: y - 1 },
            Self::Down => SmallPosition { x, y: y + 1 },
            Self::Left => SmallPosition { x: x - 1, y },
            Self::Right => SmallPosition { x: x + 1, y },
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

struct RecursiveSchematic<'i> {
    schematic: &'i [u8],
}

impl<'i> RecursiveSchematic<'i> {
    fn parse_width(input: &'i str) -> IResult<&'i str, u8> {
        nom::combinator::peek(many1_count(RoomSchematic::parse_name))
            .map_opt(|w| u8::try_from(w).ok())
            .parse_complete(input)
    }

    fn parse(input: &'i str, side_length: u8) -> IResult<&'i str, Self> {
        fn row<'i>(width: u8) -> impl Parser<&'i str, Output = (), Error = NomError<'i>> {
            let width = usize::from(width);
            fold_many_m_n(width, width, RoomSchematic::parse_name, || (), |(), _| ())
        }

        assert_ne!(side_length, 0);

        let (mut i, ()) = row(side_length).parse_complete(input)?;
        for _ in 1..side_length {
            i = character::complete::newline(i)?.0;
            i = row(side_length).parse_complete(i)?.0;
        }

        let len = input.offset(i);
        let schematic = input.take(len).as_bytes();

        Ok((i, Self { schematic }))
    }

    fn index(&self, side_length: u8, position: SmallPosition) -> char {
        let SmallPosition { x, y } = position;
        let i = usize::from(y) * (usize::from(side_length) + 1) + usize::from(x);
        char::from(self.schematic[i])
    }

    fn combine_graph(&self, side_length: u8, level: u8, rooms: &HashMap<char, Graph>) -> Graph {
        let single_side_nodes = u32::from(side_length)
            .checked_pow(level.into())
            .expect("overflowed u32");
        let single_nodes = single_side_nodes.checked_mul(4).expect("overflowed u32");

        let mut combined = Graph::new_undirected();
        for _ in (0..side_length).flat_map(|y| (0..side_length).map(move |x| (x, y))) {
            for _ in 0..single_nodes {
                combined.add_node(());
            }
        }

        for (x, y) in (0..side_length).flat_map(|y| (0..side_length).map(move |x| (x, y))) {
            let room_name = self.index(side_length, SmallPosition { x, y });
            let room = rooms.get(&room_name).expect("failed to find room");

            let base = single_nodes * (u32::from(y) * u32::from(side_length) + u32::from(x));
            let map_edge = |e: &petgraph::graph::Edge<u64>| {
                (
                    base + e.source().index() as u32,
                    base + e.target().index() as u32,
                    e.weight,
                )
            };

            combined.extend_with_edges(room.raw_edges().iter().map(map_edge));
        }

        // Horizontal joins
        for (x, y) in (0..side_length).flat_map(|y| (0..(side_length - 1)).map(move |x| (x, y))) {
            let base = single_nodes * (u32::from(y) * u32::from(side_length) + u32::from(x));
            let left_base = base + single_side_nodes * 2;
            let right_base = base + single_nodes;

            for i in 0..single_side_nodes {
                combined.add_edge(
                    (left_base + i).into(),
                    (right_base + (single_side_nodes - i - 1)).into(),
                    1,
                );
            }
        }

        // Vertical joins
        for (x, y) in (0..(side_length - 1)).flat_map(|y| (0..side_length).map(move |x| (x, y))) {
            let base = single_nodes * (u32::from(y) * u32::from(side_length) + u32::from(x));
            let top_base = base + single_side_nodes * 3;
            let bottom_base = base + single_nodes * u32::from(side_length) + single_side_nodes;

            for i in 0..single_side_nodes {
                combined.add_edge(
                    (top_base + i).into(),
                    (bottom_base + (single_side_nodes - i - 1)).into(),
                    1,
                );
            }
        }

        combined
    }

    fn to_graph(&self, side_length: u8, level: u8, rooms: &HashMap<char, Graph>) -> Graph {
        let combined = self.combine_graph(side_length, level, rooms);

        let single_side_nodes = u32::from(side_length)
            .checked_pow(level.into())
            .expect("overflowed u32");
        let single_nodes = single_side_nodes.checked_mul(4).expect("overflowed u32");
        let new_side_nodes = single_side_nodes * u32::from(side_length);

        let left_nodes = (0..side_length)
            .rev()
            .flat_map(|y| {
                let base = single_nodes * u32::from(side_length) * u32::from(y);
                base..(base + single_side_nodes)
            })
            .zip(0..);
        let top_nodes = (0..side_length)
            .flat_map(|x| {
                let base = single_nodes * u32::from(x) + single_side_nodes;
                base..(base + single_side_nodes)
            })
            .zip(new_side_nodes..);
        let right_nodes = (0..side_length)
            .flat_map(|y| {
                let base = single_nodes
                    * (u32::from(side_length) * u32::from(y) + u32::from(side_length - 1))
                    + single_side_nodes * 2;
                base..(base + single_side_nodes)
            })
            .zip((new_side_nodes * 2)..);
        let bottom_nodes = (0..side_length)
            .rev()
            .flat_map(|x| {
                let base = single_nodes
                    * (u32::from(side_length) * u32::from(side_length - 1) + u32::from(x))
                    + single_side_nodes * 3;
                base..(base + single_side_nodes)
            })
            .zip((new_side_nodes * 3)..);
        let nodes = left_nodes
            .chain(top_nodes)
            .chain(right_nodes)
            .chain(bottom_nodes);

        let mut new = Graph::new_undirected();
        for _ in 0..(4 * new_side_nodes) {
            new.add_node(());
        }

        let get_coordinate = |n: u32| {
            let room = n / single_nodes;
            let room_x = room % u32::from(side_length);
            let room_y = room / u32::from(side_length);

            let mut x = room_x * single_side_nodes;
            let mut y = room_y * single_side_nodes;

            let door = n % single_nodes;
            match door / single_side_nodes {
                0 => y += single_side_nodes - 1 - door,
                1 => x += door - single_side_nodes,
                2 => {
                    x += single_side_nodes - 1;
                    y += door - 2 * single_side_nodes
                }
                3 => {
                    x += 4 * single_side_nodes - door;
                    y += single_side_nodes - 1;
                }
                _ => unreachable!(),
            };

            (x, y)
        };
        let get_distance = |a: (u32, u32), b: (u32, u32)| {
            let x_diff = a.0.abs_diff(b.0);
            let y_diff = a.1.abs_diff(b.1);
            u64::from(x_diff) + u64::from(y_diff)
        };

        for ((a, new_a), (b, new_b)) in nodes
            .clone()
            .flat_map(|a| nodes.clone().map(move |b| (a, b)))
            .filter(|((_, a), (_, b))| a < b)
        {
            let b_coord = get_coordinate(b);

            let Some((distance, _)) = petgraph::algo::astar(
                &combined,
                a.into(),
                |n| n == b.into(),
                |e| *e.weight(),
                |n| {
                    let n_coord = get_coordinate(n.index() as u32);
                    get_distance(n_coord, b_coord)
                },
            ) else {
                continue;
            };

            new.add_edge(new_a.into(), new_b.into(), distance);
        }

        new
    }
}

struct MundaneSchematic<'i> {
    schematic: &'i [u8],
}
impl<'i> MundaneSchematic<'i> {
    fn parse(input: &'i str, side_length: u8) -> IResult<&'i str, Self> {
        fn edge_row<'i>(width: u8) -> impl Parser<&'i str, Output = (), Error = NomError<'i>> {
            let half_width = usize::from(width / 2);
            (
                fold_many_m_n(
                    half_width,
                    half_width,
                    character::char('#'),
                    || (),
                    |(), _| (),
                ),
                character::char('.'),
                fold_many_m_n(
                    half_width,
                    half_width,
                    character::char('#'),
                    || (),
                    |(), _| (),
                ),
            )
                .map(drop)
        }

        fn edge_column<'i>(
            height: u8,
            y: u8,
        ) -> impl Parser<&'i str, Output = (), Error = NomError<'i>> {
            character::char(if y == height / 2 { '.' } else { '#' }).map(drop)
        }
        fn mid_row<'i>(
            side_length: u8,
            y: u8,
        ) -> impl Parser<&'i str, Output = (), Error = NomError<'i>> {
            let inner_length = usize::from(side_length - 2);
            (
                edge_column(side_length, y),
                fold_many_m_n(
                    inner_length,
                    inner_length,
                    character::one_of("#."),
                    || (),
                    |(), _| (),
                ),
                edge_column(side_length, y),
            )
                .map(drop)
        }

        assert!(side_length >= 3);
        assert_eq!(side_length % 2, 1);

        let (mut i, ()) = edge_row(side_length).parse_complete(input)?;
        for y in 1..(side_length - 1) {
            i = character::complete::newline(i)?.0;
            i = mid_row(side_length, y).parse_complete(i)?.0;
        }
        i = character::complete::newline(i)?.0;
        let (remaining, ()) = edge_row(side_length).parse_complete(i)?;

        let len = input.offset(remaining);
        let schematic = input.take(len).as_bytes();

        Ok((remaining, Self { schematic }))
    }

    fn index(&self, side_length: u8, position: SmallPosition) -> bool {
        let SmallPosition { x, y } = position;
        let i = usize::from(y) * (usize::from(side_length) + 1) + usize::from(x);
        self.schematic[i] == b'.'
    }

    fn neighbours(&self, side_length: u8, position: SmallPosition) -> [Option<SmallPosition>; 4] {
        let SmallPosition { x, y } = position;

        let get_neighbour = |dir: Dir| {
            let target = dir.apply_mundane(position);
            self.index(side_length, target).then_some(target)
        };

        let inner = 1..(side_length - 1);
        if inner.contains(&x) && inner.contains(&y) {
            return Dir::ALL.map(get_neighbour);
        }

        let inner_dir = if x == 0 {
            Dir::Right
        } else if y == 0 {
            Dir::Down
        } else if x == side_length - 1 {
            Dir::Left
        } else {
            Dir::Up
        };
        [get_neighbour(inner_dir), None, None, None]
    }

    fn find_single_edge_weights(&self, side_length: u8, door: u8) -> [Option<u16>; 4] {
        let start = SmallPosition::mundane_door_position(side_length, door);

        let mut visited = HashSet::from([start]);
        let mut front = vec![start];
        let mut next_front = Vec::new();

        let mut distance = 0;
        let mut edge_weights = [None; 4];

        while !front.is_empty() {
            next_front.clear();
            distance += 1;

            let neighbour_iter =
                |&position| self.neighbours(side_length, position).into_iter().flatten();

            let new_positions = front
                .iter()
                .flat_map(neighbour_iter)
                .filter(|&target| visited.insert(target));
            let new_positions = new_positions.inspect(|&position| {
                if let Some(door) = position.mundane_door_number(side_length) {
                    edge_weights[door] = Some(distance);
                }
            });
            next_front.extend(new_positions);

            std::mem::swap(&mut next_front, &mut front);
        }

        edge_weights
    }

    fn find_edge_weights(&self, side_length: u8) -> [Option<u16>; 6] {
        let [_aa, ab, ac, ad, ..] = self.find_single_edge_weights(side_length, 0);
        let [_ba, _bb, bc, bd] = self.find_single_edge_weights(side_length, 1);
        let [_ca, _cb, _bb, cd] = self.find_single_edge_weights(side_length, 2);

        [ab, ac, ad, bc, bd, cd]
    }

    fn to_graph(&self, side_length: u8) -> Graph {
        let [ab, ac, ad, bc, bd, cd] = self.find_edge_weights(side_length);

        let mut graph = Graph::with_capacity(4, 6);
        graph.extend_with_edges(
            [
                (0, 1, ab),
                (0, 2, ac),
                (0, 3, ad),
                (1, 2, bc),
                (1, 3, bd),
                (2, 3, cd),
            ]
            .into_iter()
            .filter_map(|(x, y, w)| w.map(|w| (x, y, u64::from(w)))),
        );

        graph
    }
}

struct RoomSchematic<'i> {
    recursive: RecursiveSchematic<'i>,
    mundane: MundaneSchematic<'i>,
}
impl<'i> RoomSchematic<'i> {
    fn parse_name(input: &'i str) -> IResult<&'i str, char> {
        character::complete::satisfy(AsChar::is_alphanum).parse_complete(input)
    }

    fn parse_side_length(input: &'i str) -> IResult<&'i str, u8> {
        nom::combinator::peek((
            tag("Room \""),
            Self::parse_name,
            tag("\":\n\n"),
            RecursiveSchematic::parse_width,
        ))
        .map(|(_, _, _, width)| width)
        .parse_complete(input)
    }

    fn parse(input: &'i str, side_length: u8) -> IResult<&'i str, (char, Self)> {
        let (i, _) = tag("Room \"").parse_complete(input)?;
        let (i, name) = Self::parse_name(i)?;
        let (i, _) = tag("\":\n\n").parse_complete(i)?;

        let (i, recursive) = RecursiveSchematic::parse(i, side_length)?;
        let (i, _) = tag("\n\n").parse_complete(i)?;
        let (remaining, mundane) = MundaneSchematic::parse(i, side_length)?;

        Ok((remaining, (name, Self { recursive, mundane })))
    }
}

struct Schematic<'i> {
    side_length: u8,
    rooms: HashMap<char, RoomSchematic<'i>>,
}
impl<'i> Schematic<'i> {
    fn parse(input: &'i str) -> IResult<&'i str, Self> {
        let (_, side_length) = RoomSchematic::parse_side_length(input)?;

        let (i, first) = RoomSchematic::parse(input, side_length)?;
        let mut rooms = HashMap::from([first]);

        let (remaining, ()) = fold_many0(
            (tag("\n\n\n"), |i| RoomSchematic::parse(i, side_length)),
            || (),
            |(), (_, (name, room))| {
                rooms.insert(name, room);
            },
        )
        .parse_complete(i)?;

        Ok((remaining, Self { side_length, rooms }))
    }
}

struct Map<'i> {
    schematic: &'i Schematic<'i>,
    level: u8,
    rooms: HashMap<char, Graph>,
}
impl<'i> Map<'i> {
    fn new(schematic: &'i Schematic<'i>) -> Self {
        let rooms = schematic
            .rooms
            .iter()
            .map(|(name, room)| (*name, room.mundane.to_graph(schematic.side_length)))
            .collect();

        Self {
            schematic,
            level: 0,
            rooms,
        }
    }

    fn expansion(&self) -> u8 {
        self.level
    }

    fn expand(&self) -> Self {
        let Self {
            schematic,
            level,
            rooms: lower_rooms,
        } = self;

        let rooms = self
            .schematic
            .rooms
            .iter()
            .map(|(name, room)| {
                (
                    *name,
                    room.recursive
                        .to_graph(schematic.side_length, *level, lower_rooms),
                )
            })
            .collect();

        Self {
            schematic,
            level: level + 1,
            rooms,
        }
    }

    fn find_horizontal_path(&self, room: char) -> Option<u64> {
        let graph = self.rooms.get(&room).expect("failed to find room");

        let side_nodes = u32::from(self.schematic.side_length).pow(self.level.into());

        (0..side_nodes)
            .flat_map(|a| ((2 * side_nodes)..(3 * side_nodes)).map(move |b| (a, b)))
            .filter_map(|(a, b)| graph.find_edge(a.into(), b.into()))
            .map(|e| *graph.edge_weight(e).expect("horizontal edge not found"))
            .min()
    }
}

#[cfg(test)]
mod test {
    use std::collections::HashSet;

    use crate::{Map, Schematic};

    const INPUT_0: &str = r#"Room "A":

ABABA
BABAB
AABAA
BBABB
AAAAA

##.##
#...#
..#..
##..#
##.##


Room "B":

BABAB
ABABA
BBABB
AABAA
BBBBB

##.##
#.#.#
...#.
#...#
##.##"#;
    const DISTANCES_0_1_A: [(u32, u32, u64); 2] = [(0, 1, 9), (0, 2, 44)];

    const INPUT_1: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##"#;
    const ROOMS_1: [char; 4] = ['T', 't', '9', '2'];

    fn parse(input: &str) -> Schematic<'_> {
        let (remaining, schematic) = Schematic::parse(input).expect("failed to parse test input");
        assert!(remaining.is_empty(), "remaining: \"{remaining}\"");
        schematic
    }

    #[test]
    fn parse_0() {
        let schematic = parse(INPUT_0);

        assert_eq!(schematic.side_length, 5);
    }

    #[test]
    fn parse_1() {
        let schematic = parse(INPUT_1);

        assert_eq!(schematic.side_length, 5);

        let rooms = HashSet::from_iter(schematic.rooms.keys().copied());
        assert_eq!(rooms, HashSet::from(ROOMS_1));
    }

    #[test]
    fn mundane_single_edge_weights_1_t_0() {
        let schematic = parse(INPUT_1);

        let room = schematic.rooms.get(&'T').expect("room T does not exist");
        let edge_weights = room
            .mundane
            .find_single_edge_weights(schematic.side_length, 0);

        assert_eq!(edge_weights, [None, Some(8), Some(6), Some(4)]);
    }

    #[test]
    fn mundane_edge_weights_1_t() {
        let schematic = parse(INPUT_1);

        let room = schematic.rooms.get(&'T').expect("room T does not exist");
        let edge_weights = room.mundane.find_edge_weights(schematic.side_length);

        assert_eq!(
            edge_weights,
            [Some(8), Some(6), Some(4), Some(4), Some(6), Some(4)],
        );
    }

    #[test]
    fn to_graph_0_1_a() {
        let schematic = parse(INPUT_0);

        let room = schematic.rooms.get(&'A').expect("room A does not exist");
        let rooms = schematic
            .rooms
            .iter()
            .map(|(n, r)| (*n, r.mundane.to_graph(5)))
            .collect();

        let graph = room.recursive.to_graph(5, 0, &rooms);

        for (a, b, expected) in DISTANCES_0_1_A {
            let e = graph.find_edge(a.into(), b.into()).expect("edge not found");
            let distance = *graph.edge_weight(e).expect("edge does not exist");
            assert_eq!(distance, expected);
        }
    }

    fn map<'i>(schematic: &'i Schematic<'i>, level: u8) -> Map<'i> {
        let mut map = Map::new(schematic);

        for l in 0..level {
            map = map.expand();
            println!("expanded to level {l}");
        }

        assert_eq!(map.level, level);
        map
    }

    #[test]
    fn map_0_1_a() {
        let schematic = parse(INPUT_0);
        let map = map(&schematic, 1);

        let graph = map.rooms.get(&'A').expect("room A does not exist");

        for (a, b, expected) in DISTANCES_0_1_A {
            let e = graph.find_edge(a.into(), b.into()).expect("edge not found");
            let distance = *graph.edge_weight(e).expect("edge does not exist");
            assert_eq!(distance, expected);
        }
    }

    #[test]
    fn horizontal_1_1_t() {
        let schematic = parse(INPUT_1);
        let map = map(&schematic, 1);

        let distance = map
            .find_horizontal_path('T')
            .expect("failed to find a horizontal path in room T");
        assert_eq!(distance, 40);
    }

    #[test]
    fn horizontal_1_8_t() {
        let schematic = parse(INPUT_1);
        let map = map(&schematic, 8);

        let distance = map
            .find_horizontal_path('T')
            .expect("failed to find a horizontal path in room T");
        assert_eq!(distance, 19472200);
    }
}
