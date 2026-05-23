use std::{
    collections::{HashMap, HashSet, VecDeque},
    io::Read,
};

pub fn run() {
    let mut file = std::fs::File::open("data/day_07.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

struct Grid {
    start: (usize, usize),
    splitters: HashSet<(usize, usize)>,
    max_y: usize,
}

impl Grid {
    fn new(input: &str) -> Self {
        let mut start = (0, 0);
        let mut splitters = HashSet::new();
        let mut max_y = 0;
        for (row, line) in input.lines().enumerate() {
            max_y = row;
            for (col, val) in line.chars().enumerate() {
                match val {
                    'S' => start = (row, col),
                    '^' => {
                        splitters.insert((row, col));
                    }
                    _ => (),
                }
            }
        }
        Self {
            start,
            splitters,
            max_y,
        }
    }
}

fn num_splits_starting_at(grid: Grid, start: (usize, usize)) -> u64 {
    let splitters = grid.splitters;
    let max_y = grid.max_y;
    let mut queue = VecDeque::new();
    queue.push_back(start);
    let mut visited: HashSet<(usize, usize)> = HashSet::new();
    let mut splits = 0;
    while !queue.is_empty() {
        let current @ (y, x) = queue.pop_front().unwrap();
        if visited.insert(current) {
            if splitters.contains(&current) {
                splits += 1;
                queue.push_back((y + 1, x - 1));
                queue.push_back((y + 1, x + 1));
            } else if y < max_y - 1 {
                queue.push_back((y + 1, x));
            }
        }
    }
    splits
}

pub fn part_one(input: &str) -> u64 {
    let grid = Grid::new(input);
    let start = grid.start;
    num_splits_starting_at(grid, start)
}

fn explore(
    grid: &Grid,
    current @ (y, x): (usize, usize),
    visited: &mut HashMap<(usize, usize), u64>,
) -> u64 {
    if let Some(val) = visited.get(&current) {
        *val
    } else if grid.splitters.contains(&current) {
        let left_val = explore(grid, (y + 1, x - 1), visited);
        let right_val = explore(grid, (y + 1, x + 1), visited);
        let val = left_val + right_val;
        visited.insert(current, val);
        val
    } else if y < grid.max_y - 1 {
        let val = explore(grid, (y + 1, x), visited);
        visited.insert(current, val);
        val
    } else {
        visited.insert(current, 1);
        1
    }
}

pub fn part_two(input: &str) -> u64 {
    let grid = Grid::new(input);
    let start = grid.start;
    let mut visited = HashMap::new();
    explore(&grid, start, &mut visited)
}
