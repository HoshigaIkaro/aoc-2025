use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_03.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

fn to_digits(line: &str) -> impl Iterator<Item = u32> {
    line.chars().map(|c| c.to_digit(10).unwrap())
}

pub fn part_one(input: &str) -> u32 {
    input
        .lines()
        .map(|line| {
            let digits = to_digits(line);
            let mut best_left = 0;
            let mut best_right = 0;
            for (idx, c) in digits.enumerate() {
                if idx < line.len() - 1 {
                    if c > best_left {
                        best_left = c;
                        best_right = 0;
                    } else if c > best_right {
                        best_right = c;
                    }
                } else if c > best_right {
                    best_right = c;
                }
            }
            best_left * 10 + best_right
        })
        .sum()
}
pub fn part_two(input: &str) -> u64 {
    input
        .lines()
        .map(|line| {
            let mut digits = line.chars().map(|c| c.to_digit(10).unwrap());
            let mut out: Vec<u32> = Vec::with_capacity(12);
            out.push(digits.next().unwrap());
            let mut skips_left = line.len() - 12;
            for d in digits {
                while skips_left > 0 && !out.is_empty() && *out.last().unwrap() < d {
                    // println!("    {out:?}");
                    out.pop();
                    skips_left -= 1;
                }
                out.push(d);
            }

            out.iter()
                .take(12)
                .rev()
                .enumerate()
                .map(|(a, &b)| 10_u64.pow(a as u32) * b as u64)
                .sum::<u64>()
        })
        .sum()
}
