use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_12.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
}

fn get_area(p: &[&str]) -> u64 {
    p.iter()
        .map(|r| r.chars().map(|c| if c == '#' { 1 } else { 0 }).sum::<u64>())
        .sum()
}

pub fn part_one(input: &str) -> u64 {
    let s: Vec<_> = input.lines().collect();
    let split: Vec<&[&str]> = s.split(|c| c.is_empty()).collect();
    let (pieces, trees) = split.split_at(split.len() - 1);
    let areas: Vec<u64> = pieces.iter().map(|p| get_area(p)).collect();
    let mut total = 0;
    for tree in trees[0] {
        let (size, nums) = tree.split_once(": ").unwrap();
        let (l, w) = size.split_once('x').unwrap();
        let size: u64 = l.parse::<u64>().unwrap() * w.parse::<u64>().unwrap();
        let total_required_area: u64 = nums
            .split_whitespace()
            .zip(&areas)
            .map(|(n, area)| n.parse::<u64>().unwrap() * area)
            .sum();
        if total_required_area <= size {
            total += 1;
        }
    }
    total
}
