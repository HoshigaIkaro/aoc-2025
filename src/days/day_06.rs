use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_06.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

pub fn part_one(input: &str) -> u64 {
    let mut lines = input.lines();
    let mut problems: Vec<Vec<&str>> = lines
        .next()
        .unwrap()
        .split_whitespace()
        .map(|c| vec![c])
        .collect();
    // println!("{problems:?}");
    for line in lines {
        for (idx, val) in line.split_whitespace().enumerate() {
            problems[idx].push(val)
        }
    }
    // println!("{problems:?}");
    problems
        .iter()
        .map(|p| {
            let n = p.len();
            let seq = p.iter().take(n - 1).map(|c| c.parse::<u64>().unwrap());
            let ans = match p[n - 1] {
                "*" => seq.product::<u64>(),
                "+" => seq.sum::<u64>(),
                _ => unreachable!(),
            };
            // println!("{ans}");
            ans
        })
        .sum::<u64>()
}
pub fn part_two(input: &str) -> u64 {
    let mut n = 0;
    let mut grid: Vec<_> = input
        .lines()
        .map(|line| {
            n = line.len();
            line.chars()
        })
        .collect();
    let len = grid.len();
    let (grid, last) = grid.split_at_mut(len - 1);
    let ops: Vec<char> = last
        .into_iter()
        .next()
        .unwrap()
        .filter(|c| !c.is_whitespace())
        .collect();
    let new_grid: Vec<u64> = (0..n)
        .map(|_| {
            grid.iter_mut()
                .map(|c| c.next().unwrap())
                .filter(|c| c.is_numeric())
                .rev()
                .enumerate()
                .map(|(i, v)| 10_u64.pow(i as u32) * v.to_digit(10).unwrap_or(0) as u64)
                .sum::<u64>()
        })
        .collect();
    // println!("{new_grid:?}");
    new_grid
        .split(|c| *c == 0)
        .zip(ops)
        .map(|(nums, op)| match op {
            '*' => nums.iter().product::<u64>(),
            '+' => nums.iter().sum::<u64>(),
            _ => unreachable!(),
        })
        .sum()
}
