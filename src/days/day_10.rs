use std::{
    collections::{HashMap, HashSet},
    io::Read,
};

use good_lp::{Expression, Solution, SolverModel, constraint, microlp, variable, variables};
use itertools::Itertools;

pub fn run() {
    let mut file = std::fs::File::open("data/day_10.txt").unwrap();
    let mut input = String::new();
    file.read_to_string(&mut input).unwrap();
    let res_one = part_one(&input);
    println!("{res_one}");
    let res_two = part_two(&input);
    println!("{res_two}");
}

fn remove_brackets(input: &str) -> &str {
    &input[1..input.len() - 1]
}

fn parse_target(input: &str) -> Vec<usize> {
    remove_brackets(input)
        .chars()
        .map(|c| match c {
            '.' => 0,
            _ => 1,
        })
        .collect()
}

fn parse_button(input: &str) -> Vec<usize> {
    remove_brackets(input)
        .split(",")
        .map(|c| c.parse().unwrap())
        .collect()
}

fn parse_voltages(input: &str) -> Vec<u32> {
    remove_brackets(input)
        .split(",")
        .map(|c| c.parse().unwrap())
        .collect()
}

pub fn part_one(input: &str) -> u64 {
    let mut total = 0;
    for line in input.lines() {
        let s: Vec<&str> = line.split_whitespace().collect();
        let len = s.len();
        let target = parse_target(s[0]);
        // let buttons: Vec<_> = s[1..len]
        //     .iter()
        //     .map(|input: &&str| parse_button(*input))
        //     .collect();
        let mut light_to_buttons: HashMap<usize, HashSet<usize>> =
            (0..target.len()).map(|i| (i, HashSet::new())).collect();
        for (idx, button) in s[1..len - 1].iter().enumerate() {
            for light in parse_button(button) {
                if let Some(val) = light_to_buttons.get_mut(&light) {
                    val.insert(idx);
                };
            }
        }
        // println!("{:?}", light_to_buttons);
        // let voltages = parse_voltages(s[len - 1]);
        // println!("{:?} {:?} {:?}", target, buttons, voltages);
        let num_buttons = s.len() - 2;
        let num_lights = target.len();
        variables! {vars:
            x[num_buttons] (binary);
            0 <= k[num_lights] (integer)
        };
        // println!("{}", vars.display(&x[1]));
        // variables! {vars: 0 <= button_presses_helper[num_buttons] (integer)};

        let mut constraints = Vec::new();
        for idx in 0..num_lights {
            let sum: Expression = light_to_buttons[&idx].iter().map(|b| x[*b]).sum();
            let c = if target[idx] == 0 {
                constraint!(sum == k[idx] * 2)
            } else {
                constraint!(sum == k[idx] * 2 + 1)
            };
            constraints.push(c);
        }
        let obj: Expression = x.iter().sum();
        let model = vars.minimise(obj).using(microlp).with_all(constraints);
        let solution = model.solve().unwrap();
        let num_presses = (0..num_buttons)
            .map(|idx| solution.eval(x[idx]))
            .sum::<f64>() as u64;
        total += num_presses;
    }
    total
}
pub fn part_two(input: &str) -> u64 {
    let mut total = 0;
    for line in input.lines() {
        let s: Vec<&str> = line.split_whitespace().collect();
        let len = s.len();
        let target = parse_voltages(s[len - 1]);
        let mut counter_to_buttons: HashMap<usize, HashSet<usize>> =
            (0..target.len()).map(|i| (i, HashSet::new())).collect();
        for (idx, button) in s[1..len - 1].iter().enumerate() {
            for counter in parse_button(button) {
                if let Some(val) = counter_to_buttons.get_mut(&counter) {
                    val.insert(idx);
                };
            }
        }
        let num_buttons = s.len() - 2;
        let num_targets = target.len();
        let max_press = *target.iter().max().unwrap() as f64;
        variables! {vars:
            0 <= x[num_buttons] (integer) <= max_press;
            0 <= k[num_targets] (integer)
        };
        // println!("{}", vars.display(&x[1]));
        // variables! {vars: 0 <= button_presses_helper[num_buttons] (integer)};

        let mut constraints = Vec::new();
        for idx in 0..num_targets {
            let sum: Expression = counter_to_buttons[&idx].iter().map(|b| x[*b]).sum();
            let c = constraint!(sum == target[idx]);
            constraints.push(c);
        }
        let obj: Expression = x.iter().sum();
        let model = vars.minimise(obj).using(microlp).with_all(constraints);
        let solution = model.solve().unwrap();
        let num_presses = (0..num_buttons)
            .map(|idx| solution.eval(x[idx]))
            .sum::<f64>() as u64;
        total += num_presses;
    }
    total
}
