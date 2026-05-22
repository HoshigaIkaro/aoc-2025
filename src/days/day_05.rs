use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_05.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

type Range = (u64, u64);

fn parse_input(input: &str) -> (Vec<Range>, Vec<u64>) {
    let mut ranges: Vec<Range> = Vec::new();
    let mut ingredients: Vec<u64> = Vec::new();
    let mut swapped = false;
    for line in input.lines() {
        if line.is_empty() {
            swapped = true;
        } else if swapped {
            ingredients.push(line.parse().unwrap());
        } else {
            let mut s = line.split('-');
            let low = s.next().unwrap().parse().unwrap();
            let high = s.next().unwrap().parse().unwrap();
            ranges.push((low, high));
        }
        // println!("{}", line.len());
    }
    (ranges, ingredients)
}

fn merge_ranges(mut ranges: Vec<Range>) -> Vec<Range> {
    ranges.sort_by_key(|(start, _)| *start);
    let mut new_ranges = vec![ranges[0]];
    for range @ (start, end) in ranges.iter().skip(1) {
        let previous = new_ranges.last_mut().unwrap();
        let previous_end = previous.1;
        if *start <= previous_end {
            previous.1 = *end.max(&previous_end);
        } else {
            new_ranges.push(*range);
        }
    }
    new_ranges
}

pub fn part_one(input: &str) -> u64 {
    // parse input
    let (ranges, ingredients) = parse_input(input);

    // merge ranges
    let ranges = merge_ranges(ranges);

    let mut total = 0;
    for i in ingredients {
        if ranges.iter().any(|&(low, high)| low <= i && i <= high) {
            total += 1
        }
    }
    total
}
pub fn part_two(input: &str) -> u64 {
    // parse input
    let (ranges, _) = parse_input(input);

    // merge ranges
    let ranges = merge_ranges(ranges);
    // println!("{ranges:?}");

    let mut total = 0;
    for (start, end) in ranges {
        // println!("{range:?}");
        total += end - start + 1;
    }
    total
}
