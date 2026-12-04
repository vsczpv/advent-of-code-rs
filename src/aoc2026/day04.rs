/* SPDX-License-Identifier: 0BSD */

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

fn parsefile(input: String, part: Part) -> Vec<Vec<Option<i32>>> {
    let mut res = vec![];
    for line in input.lines() {
        if line == "\n" {
            continue;
        }
        let mut v = vec![];
        for c in line.chars() {
            v.push(color_to_index(c));
        }
        res.push(v);
    }
    match part {
        Part::One => res,
        Part::Two => vec![res.iter().cloned().flatten().collect()],
    }
}

fn buckets(code: &Vec<Option<i32>>) -> usize {
    let dc = {
        let mut colors = [false; 6];

        code.iter().for_each(|c| {
            c.inspect(|c| colors[*c as usize] = true);
        });

        colors
            .iter()
            .map(|c| *c as i32)
            .reduce(|a, b| a + b)
            .unwrap() as usize
    };
    'next: for len in dc..=code.len() {
        let mut buckets = vec![None; len];
        for (i, c) in code.iter().enumerate() {
            if let Some(c) = *c {
                let refr = &mut buckets[i % len];
                if let Some(o) = *refr
                    && o != c
                {
                    continue 'next;
                } else {
                    *refr = Some(c);
                }
            }
        }
        return len;
    }
    panic!()
}

fn count(code: &Vec<Option<i32>>) -> usize {
    let trivial = code
        .iter()
        .map(|i| i.is_some())
        .reduce(|a, b| a || b)
        .unwrap();
    match trivial {
        false => return 1,
        true => buckets(code),
    }
}

pub fn main(part: Part) {
    let file = std::fs::read_to_string(PATH).expect(format!("Error: {} missing!", PATH).as_str());
    let file = parsefile(file, part);

    let mut sum = 0;
    for barcode in file.iter() {
        sum += count(barcode);
    }

    println!("{sum}");
}
