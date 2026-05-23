use itertools::Itertools;
use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_09.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

type Position = (i64, i64);

fn size(a: Position, b: Position) -> u64 {
    (a.0.abs_diff(b.0) + 1) * (a.1.abs_diff(b.1) + 1)
}

pub fn part_one(input: &str) -> u64 {
    let positions: Vec<Position> = input
        .lines()
        .map(|line| {
            let mut s = line.split(",");
            let a = s.next().unwrap().parse().unwrap();
            let b = s.next().unwrap().parse().unwrap();
            (a, b)
        })
        .collect();
    positions
        .iter()
        .enumerate()
        .flat_map(|(idx, a)| positions.iter().skip(idx + 1).map(|b| size(*a, *b)))
        .max()
        .unwrap()
}

type Line = (Position, Position);
struct HorziontalLine {
    left: i64,
    right: i64,
    row: i64,
}

struct VerticalLine {
    row_min: i64,
    row_max: i64,
    col: i64,
}

pub fn part_two(input: &str) -> u64 {
    let positions: Vec<Position> = input
        .lines()
        .map(|line| {
            let mut s = line.split(",");
            let a = s.next().unwrap().parse().unwrap();
            let b = s.next().unwrap().parse().unwrap();
            (a, b)
        })
        .collect();
    let lines: Vec<Line> = positions
        .iter()
        .cloned()
        .circular_tuple_windows()
        .collect::<Vec<_>>();
    let horizontals: Vec<HorziontalLine> = lines
        .iter()
        .cloned()
        .filter_map(|(a, b)| {
            if a.1 == b.1 {
                let left = a.0.min(b.0);
                let right = a.0.max(b.0);
                let row = a.1;
                Some(HorziontalLine { left, right, row })
            } else {
                None
            }
        })
        .collect();
    let verticals: Vec<VerticalLine> = lines
        .iter()
        .cloned()
        .filter_map(|(a, b)| {
            if a.0 == b.0 {
                let row_min = a.1.min(b.1);
                let row_max = a.1.max(b.1);
                let col = a.0;
                Some(VerticalLine {
                    row_min,
                    row_max,
                    col,
                })
            } else {
                None
            }
        })
        .collect();
    let possible = positions
        .iter()
        .enumerate()
        .flat_map(|(idx, a)| positions.iter().skip(idx + 1).map(move |b| (a, b)));
    let mut out = 0;
    for (&a, &b) in possible {
        let left = a.0.min(b.0) + 1;
        let right = a.0.max(b.0) - 1;
        let row_min = a.1.min(b.1) + 1;
        let row_max = a.1.max(b.1) - 1;
        let horizontal_edges_invalid = horizontals.iter().any(|h| {
            let above = row_max < h.row;
            let below = h.row < row_min;
            let to_left = h.right < left;
            let to_right = right < h.left;
            // if !(above || below || to_left || to_right) {
            //     println!("{:?}", (a, b, h.left, h.right, h.row));
            //     println!("{above} {below} {to_left} {to_right}");
            //     panic!();
            // }
            !(above || below || to_left || to_right)
        });
        let vertical_edges_invalid = verticals.iter().any(|v| {
            let to_left = v.col < left;
            let to_right = right < v.col;
            let below = v.row_max < row_min;
            let above = row_max < v.row_min;
            !(to_left || to_right || below || above)
        });
        let is_invalid = horizontal_edges_invalid || vertical_edges_invalid;
        if !is_invalid {
            out = out.max(size(a, b));
        }
    }
    out
}
