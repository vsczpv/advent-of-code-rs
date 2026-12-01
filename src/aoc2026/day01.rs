/* SPDX-License-Identifier: 0BSD */

use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
};

use crate::common::Part;

static PATH: &str = "inputs/i26day01p1.txt";

pub fn main(part: Part) -> Result<(), Box<dyn Error>> {
    let file = std::fs::read_to_string(PATH).expect(format!("Error: {} missing!", PATH).as_str());

    let lines = file.lines().map(|l| l.parse::<i32>()).collect::<Vec<_>>();

    let mut map = HashMap::new();

    for line in lines {
        let line = line?;
        map.entry(line).and_modify(|e| *e = *e + 1).or_insert(1);
    }

    let mut sorted = BTreeMap::new();

    for (key, val) in map.iter() {
        sorted
            .entry(*val)
            .and_modify(|e: &mut Vec<_>| e.push(*key))
            .or_insert(vec![*key]);
    }

    let mut numlist = vec![];

    match part {
        Part::One => {
            let mut iter = sorted.iter_mut().rev();
            let first = iter.next().expect("first number list").1;
            let second = iter.next().expect("second number list").1;
            let third = iter.next().expect("third number list").1;

            eprintln!("first: {}", first.len());
            eprintln!("second: {}", second.len());
            eprintln!("third: {}", third.len());

            numlist.append(first);
            numlist.append(second);
            numlist.append(third);

            if numlist.len() > 3 {
                eprintln!("WARNING: numlist > 3");
            }
        }
        Part::Two => {
            let mut iter = sorted.iter_mut();
            let first = iter.next().expect("first number list").1;
            let second = iter.next().expect("second number list").1;
            let third = iter.next().expect("third number list").1;

            eprintln!("first: {}", first.len());
            eprintln!("second: {}", second.len());
            eprintln!("third: {}", third.len());

            numlist.append(first);
            numlist.append(second);
            numlist.append(third);

            if numlist.len() > 3 {
                eprintln!("WARNING: numlist > 3");
            }
        }
    }

    println!("{}", numlist[0] * numlist[1] * numlist[2]);

    Ok(())
}
