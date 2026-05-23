use std::{collections::HashMap, io::Read};

pub fn run() {
    let mut file = std::fs::File::open("data/day_08.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

type Position = (i64, i64, i64);

fn get_positions(input: &str) -> Vec<Position> {
    input
        .lines()
        .map(|line| {
            let mut s = line.split(",").take(3).map(|c| c.parse().unwrap());
            let x = s.next().unwrap();
            let y = s.next().unwrap();
            let z = s.next().unwrap();
            (x, y, z)
        })
        .collect()
}

fn distance(a: Position, b: Position) -> f64 {
    let total = (a.0 - b.0).pow(2) + (a.1 - b.1).pow(2) + (a.2 - b.2).pow(2);
    (total as f64).sqrt()
}

#[allow(clippy::upper_case_acronyms)]
struct DSU {
    parents: HashMap<Position, Position>,
    sizes: HashMap<Position, u64>,
    ranks: HashMap<Position, u64>,
}

impl DSU {
    fn new() -> Self {
        Self {
            parents: HashMap::new(),
            sizes: HashMap::new(),
            ranks: HashMap::new(),
        }
    }

    fn make_set(&mut self, element: Position) {
        if !self.sizes.contains_key(&element) {
            self.parents.insert(element, element);
            self.sizes.insert(element, 1);
            self.ranks.insert(element, 0);
        }
    }

    fn find(&mut self, x: Position) -> Position {
        let parent = self.parents[&x];
        if parent != x {
            let root = self.find(parent);
            self.parents.insert(x, parent);
            root
        } else {
            parent
        }
    }

    /// Union by rank. True if already in same set
    fn union(&mut self, x: Position, y: Position) -> bool {
        let x = self.find(x);
        let y = self.find(y);

        if x == y {
            return true;
        }

        let x_rank = self.ranks[&x];
        let y_rank = self.ranks[&y];
        let (larger, smaller) = if x_rank > y_rank { (x, y) } else { (y, x) };

        self.parents.insert(smaller, larger);

        if x_rank == y_rank {
            self.ranks.insert(larger, x_rank + 1);
        }

        let s_size = self.sizes[&smaller];
        let l_size = self.sizes.get_mut(&larger).unwrap();
        *l_size += s_size;
        false
    }
}

pub fn part_one(input: &str) -> u64 {
    let positions = get_positions(input);
    let distances: HashMap<(Position, Position), f64> = positions
        .iter()
        .enumerate()
        .flat_map(|(idx, &a)| {
            positions
                .iter()
                .skip(idx + 1)
                .map(move |&b| ((a, b), distance(a, b)))
        })
        .collect();
    let mut sorted = distances.iter().collect::<Vec<_>>();
    sorted.sort_by(|a, b| a.1.total_cmp(b.1));

    let top_thousand = sorted.iter().take(1000).map(|v| v.0);
    let mut dsu = DSU::new();
    for &(a, b) in top_thousand {
        dsu.make_set(a);
        dsu.make_set(b);
        dsu.union(a, b);
    }
    let mut sizes: Vec<u64> = dsu.sizes.into_values().collect();
    sizes.sort();
    sizes.iter().rev().take(3).product()
}
pub fn part_two(input: &str) -> i64 {
    let positions = get_positions(input);
    let distances: HashMap<(Position, Position), f64> = positions
        .iter()
        .enumerate()
        .flat_map(|(idx, &a)| {
            positions
                .iter()
                .skip(idx + 1)
                .map(move |&b| ((a, b), distance(a, b)))
        })
        .collect();
    let mut sorted = distances.iter().collect::<Vec<_>>();
    sorted.sort_by(|a, b| a.1.total_cmp(b.1));

    let mut dsu = DSU::new();
    let mut num_diff = positions.len();
    for &(a, b) in sorted.iter().map(|v| v.0) {
        dsu.make_set(a);
        dsu.make_set(b);
        if !dsu.union(a, b) {
            num_diff -= 1;
        }
        if num_diff == 1 {
            return a.0 * b.0;
        }
    }
    0
}
