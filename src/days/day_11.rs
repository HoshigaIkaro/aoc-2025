use std::{
    collections::HashMap,
    io::Read,
};

pub fn run() {
    let mut file = std::fs::File::open("data/day_11.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}
pub fn part_one(input: &str) -> u64 {
    let mut mapping: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in input.lines() {
        let (source, dests) = line.split_once(':').unwrap();
        let dests: Vec<&str> = dests.split_whitespace().collect();
        mapping.insert(source, dests);
    }
    let mut visited: HashMap<&str, u64> = HashMap::new();
    fn helper<'a>(
        current: &'a str,
        mapping: &HashMap<&'a str, Vec<&'a str>>,
        visited: &mut HashMap<&'a str, u64>,
    ) -> u64 {
        if current == "out" {
            1
        } else if let Some(val) = visited.get(current) {
            *val
        } else {
            let mut total = 0;
            for child in &mapping[&current] {
                let val = helper(child, mapping, visited);
                total += val
            }
            visited.insert(current, total);
            total
        }
    }
    helper("you", &mapping, &mut visited)
}
pub fn part_two(input: &str) -> u64 {
    let mut mapping: HashMap<&str, Vec<&str>> = HashMap::new();
    for line in input.lines() {
        let (source, dests) = line.split_once(':').unwrap();
        let dests: Vec<&str> = dests.split_whitespace().collect();
        mapping.insert(source, dests);
    }
    let mut visited: HashMap<(&str, bool, bool), u64> = HashMap::new();
    fn helper<'a>(
        current: &'a str,
        mapping: &HashMap<&'a str, Vec<&'a str>>,
        visited: &mut HashMap<(&'a str, bool, bool), u64>,
        mut dac: bool,
        mut fft: bool,
    ) -> u64 {
        let state = (current, dac, fft);
        if current == "out" {
            if dac && fft { 1 } else { 0 }
        } else if let Some(val) = visited.get(&state) {
            *val
        } else {
            let mut total = 0;
            for child in &mapping[&current] {
                if current == "dac" {
                    dac = true;
                }
                if current == "fft" {
                    fft = true;
                }
                let val = helper(child, mapping, visited, dac, fft);
                total += val
            }
            visited.insert((current, dac, fft), total);
            total
        }
    }
    helper("svr", &mapping, &mut visited, false, false)
}
