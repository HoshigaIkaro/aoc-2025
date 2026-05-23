use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_02.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("Part 1: {res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

fn is_invalid(number: f64) -> bool {
    let len = f64::floor(number.log(10.0)) as u32 + 1;
    if len % 2 == 1 {
        false
    } else {
        let denom = 10_u64.pow(len / 2);
        let number = number as u64;
        let fh = number / denom;
        let sh = number % denom;
        fh == sh
    }
}

fn is_invalid_str_t(number: &str) -> bool {
    let len = number.len();
    let bnumber = number.as_bytes();
    (1..len / 2 + 1)
        .filter(|size| len.is_multiple_of(*size))
        .any(|size| {
            let mut chunks = bnumber.chunks(size);
            let first = chunks.next().unwrap();
            chunks.all(|new_chunk| first == new_chunk)
        })
}

pub fn part_one(input: &str) -> u64 {
    input
        .split(',')
        .map(|range| {
            // let loc = range.find('-').unwrap();
            // let low = &range[0..loc];
            // let high = &range[(loc + 1)..range.len()];

            // let (low, high) = range.split_at(range.find('-').unwrap());
            // let l: i64 = low.parse().unwrap();
            // let h: i64 = high.parse().unwrap();
            let mut loc = range.split('-');
            let low: u64 = loc.next().unwrap().parse().unwrap();
            let high: u64 = loc.next().unwrap().parse().unwrap();
            let mut total = 0;
            for i in low..=high {
                if is_invalid(i as f64) {
                    total += i;
                }
            }
            total
        })
        .sum()
}

pub fn part_two(input: &str) -> u64 {
    input
        .split(',')
        .map(|range| {
            let mut loc = range.split('-');
            let low: u64 = loc.next().unwrap().parse().unwrap();
            let high: u64 = loc.next().unwrap().parse().unwrap();
            // let mut total = 0;
            // for i in low..=high {
            //     if is_invalid_str_t(&i.to_string()) {
            //         // println!("{i}");
            //         total += i;
            //     }
            // }
            // total
            (low..=high)
                .filter(|i| is_invalid_str_t(&i.to_string()))
                .sum::<u64>()
        })
        .sum()
}
