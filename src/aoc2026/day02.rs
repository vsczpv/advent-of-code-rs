/* SPDX-License-Identifier: 0BSD */

use std::collections::HashMap;

use crate::common::Part;

static PATH: &str = "inputs/i26day02p1.txt";

fn color_to_index(color: char) -> i32 {
    match color {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => panic!("no number {}", color as u32),
    }
}

fn count_steps(input: String) -> i32 {
    let mut sequence = 0;
    for ins in input.chars() {
        if !(ins >= 'a' && ins <= 'z') {
            continue;
        }
        let goto = color_to_index(ins);
        sequence += 1;
        while (sequence % 6) != goto {
            sequence += 1;
        }
    }
    sequence
}

fn rearrange(input: String) -> String {
    let mut hist = HashMap::new();

    for c in input.chars() {
        hist.entry(c).and_modify(|e| *e += 1).or_insert(1usize);
    }

    let res =
          "r".repeat(*hist.get(&'r').unwrap_or(&0usize))
        + "v".repeat(*hist.get(&'v').unwrap_or(&0usize)).as_str()
        + "b".repeat(*hist.get(&'b').unwrap_or(&0usize)).as_str()
        + "g".repeat(*hist.get(&'g').unwrap_or(&0usize)).as_str()
        + "y".repeat(*hist.get(&'y').unwrap_or(&0usize)).as_str()
        + "o".repeat(*hist.get(&'o').unwrap_or(&0usize)).as_str();

    res
}

pub fn main(part: Part) {
    let file = std::fs::read_to_string(PATH).expect(format!("Error: {} missing!", PATH).as_str());

    match part {
        Part::One => println!("{}", count_steps(file)),
        Part::Two => println!("{}", count_steps(rearrange(file.clone()))),
    }
}
