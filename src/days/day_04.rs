use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_04.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

type Board = Vec<Vec<char>>;

fn to_board(input: &str) -> Vec<Vec<char>> {
    input.lines().map(|line| line.chars().collect()).collect()
}

const DELTAS: [(i32, i32); 8] = [
    (-1, -1),
    (-1, 0),
    (-1, 1),
    (0, -1),
    (0, 1),
    (1, -1),
    (1, 0),
    (1, 1),
];

fn num_rolls_adj(board: &Board, row: usize, col: usize) -> usize {
    DELTAS
        .iter()
        .map(|(dy, dx)| {
            let ny = row as i32 + dy;
            let nx = col as i32 + dx;
            if ny < 0 || nx < 0 {
                0
            } else {
                let ny = ny as usize;
                let nx = nx as usize;
                let neighbor = board.get(ny).iter().flat_map(|row| row.get(nx)).next();
                match neighbor {
                    Some('@') => 1,
                    Some('.') | None => 0,
                    _ => unreachable!(),
                }
            }
        })
        .sum()
}

pub fn part_one(input: &str) -> u32 {
    let board = to_board(input);
    let num_rows = board.len();
    let num_cols = board[0].len();
    let mut total = 0;
    for y in 0..num_rows {
        for x in 0..num_cols {
            let current = board[y][x];
            if current == '@' && num_rolls_adj(&board, y, x) < 4 {
                total += 1
            }
        }
    }
    total
}
pub fn part_two(input: &str) -> u32 {
    let mut board = to_board(input);
    let num_rows = board.len();
    let num_cols = board[0].len();
    let mut total = 0;
    loop {
        let mut changed = false;
        for y in 0..num_rows {
            for x in 0..num_cols {
                let current = board[y][x];
                if current == '@' && num_rolls_adj(&board, y, x) < 4 {
                    total += 1;
                    board[y][x] = '.';
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    total
}
