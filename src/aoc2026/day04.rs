/* SPDX-License-Identifier: 0BSD */

use std::{collections::HashMap, io::Write};

use crate::common::Part;

// static PATH: &str = "testdata/t26day04.txt";
static PATH: &str = "inputs/i26day04.txt";

fn color_to_index(color: char) -> Option<i32> {
    match color {
        'r' => Some(0),
        'o' => Some(1),
        'y' => Some(2),
        'g' => Some(3),
        'b' => Some(4),
        'v' => Some(5),
        '?' => None,
        _ => panic!("no number {}", color as u32),
    }
}

fn parsefile(input: String) -> HashMap<Vec<Option<i32>>, i32> {
    let mut res = HashMap::new();
    for line in input.lines() {
        if line == "\n" {
            continue;
        }
        let mut v = vec![];
        for c in line.chars() {
            v.push(color_to_index(c));
        }
        res.entry(v).and_modify(|c| *c += 1).or_insert(1);
    }
    res
}

enum Triviality {
    AllNone,
    AllSame,
    NonTrivial,
}

fn triviality_check(code: &Vec<Option<i32>>) -> Triviality {
    use Triviality::*;
    let mut memory = None;
    for item in code {
        if let Some(curr) = memory {
            if let Some(val) = *item
                && val != curr
            {
                return NonTrivial;
            }
        } else {
            if item.is_some() {
                memory = *item;
            }
        }
    }
    match memory {
        Some(_) => AllSame,
        None => AllNone,
    }
}

fn bruteforce(code: &Vec<Option<i32>>) -> usize {
    for len in 1..=code.len() {
        let mut pattern = vec![0i32; len];
        for combination in 0..(6usize.pow(len as u32)) {
            'attempt: for slot in 0..len {
                pattern[slot] = (combination as i32 / (6i32.pow(slot as u32)).max(1)) % 6;
                let generated = Vec::from_iter(
                    std::iter::successors(Some(0), |x| Some(*x + 1))
                        .take(code.len())
                        .map(|i| pattern[i % pattern.len()]),
                );
                for (a, b) in code.iter().zip(generated.iter()) {
                    if let Some(a) = a {
                        if *a != *b {
                            continue 'attempt;
                        }
                    }
                }
                return len;
            }
        }
    }
    panic!()
}

fn correct(code: &Vec<Option<i32>>) -> usize {
    match triviality_check(code) {
        Triviality::AllNone | Triviality::AllSame => return 1,
        Triviality::NonTrivial => bruteforce(code),
    }
}

pub fn main(_part: Part) {
    let file = std::fs::read_to_string(PATH).expect(format!("Error: {} missing!", PATH).as_str());
    let file = parsefile(file);

    let mut sum = 0;
    for (i, (barcode, times)) in file.iter().enumerate() {
        sum += correct(barcode) * (*times as usize);
        if i % 128 == 0 {
            print!(
                "progress: {:03.02}%\r",
                (i as f32 / file.len() as f32) * 100f32
            );
            std::io::stdout().flush().unwrap();
        }
    }
    println!("\n{sum}\n");
}
