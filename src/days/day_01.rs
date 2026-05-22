use std::io::Read;

pub fn run() {
    let mut file = std::fs::File::open("data/day_01.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}
pub fn part_one(input: &str) -> i32 {
    let mut times = 0;
    let mut dial = 50;
    for line in input.lines() {
        let (a, b) = line.split_at(1);
        let num: i32 = b.parse().unwrap();
        match a {
            "R" => dial = (dial + num) % 100,
            "L" => dial = (dial - num) % 100,
            _ => unreachable!(),
        }
        if dial == 0 {
            times += 1;
        }
    }
    times
}

pub fn part_two(input: &str) -> i32 {
    let mut times = 0;
    let mut dial = 50;
    for line in input.lines() {
        let (a, b) = line.split_at(1);
        let num: i32 = b.parse().unwrap();
        let new_dial = match a {
            "R" => dial + num,
            "L" => dial - num,
            _ => unreachable!(),
        };
        if new_dial > 0 {
            times += new_dial / 100;
        } else if new_dial < 0 {
            if dial == 0 {
                times += -new_dial / 100;
            } else {
                times += 1 - new_dial / 100;
            }
        } else {
            times += 1;
        }
        dial = new_dial.rem_euclid(100);
        // println!("Times: {times}");
        // println!("Dial: {new_dial}\n");
    }
    times
}
