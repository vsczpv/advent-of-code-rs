/* SPDX-License-Identifier: 0BSD */

use std::{
    collections::{BTreeMap, HashMap},
    error::Error,
};

use crate::common::Part;

static PATH: &str = "inputs/i26day01p1.txt";

pub fn main(part: Part) -> Result<(), Box<dyn Error>> {
    let file = std::fs::read_to_string(PATH).expect(format!("Error: {} missing!", PATH).as_str());

    let mut map = HashMap::new();

    for l in file.lines().map(|l| l.parse::<i32>()) {
        map.entry(l?).and_modify(|e| *e = *e + 1).or_insert(1);
    }

    let mut sorted = BTreeMap::new();

    for (key, val) in map.iter() {
        sorted
            .entry(*val)
            .and_modify(|e: &mut Vec<_>| e.push(*key))
            .or_insert(vec![*key]);
    }

    let mut temp_iter1;
    let mut temp_iter2;

    let iter: &mut dyn Iterator<Item = _> = match part {
        Part::One => {
            temp_iter1 = sorted.values_mut().rev();
            &mut temp_iter1
        }
        Part::Two => {
            temp_iter2 = sorted.values_mut();
            &mut temp_iter2
        }
    };

    let numlist = iter
        .take(3)
        .reduce(|a, b| {
            a.append(b);
            a
        })
        .unwrap();

    println!("{}", numlist[0] * numlist[1] * numlist[2]);

    Ok(())
}
