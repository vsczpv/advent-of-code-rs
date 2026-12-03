/* SPDX-License-Identifier: 0BSD */

use crate::common::Part;

static PATH: &str = "inputs/i26day03p1.txt";

fn to_grid(input: String) -> Vec<Vec<bool>> {
    let mut res = Vec::new();
    for line in input.lines() {
        let mut lv = vec![];
        for column in line.chars() {
            if column == '#' {
                lv.push(true);
            } else {
                lv.push(false);
            }
        }
        res.push(lv);
    }
    res
}

pub fn main(part: Part) {
    let file = std::fs::read_to_string(PATH).expect(format!("Error: {} missing!", PATH).as_str());
    let grid = to_grid(file);

    let width = grid.len();
    let height = grid[0].len();

    if width != height {
        panic!("grid not square");
    }

    let mut count = 0;
    for x in 0..width {
        for y in 0..height {
            let max = width - x.max(y);
            for i in 1..max {
                let range = match part {
                    Part::One => 0..1,
                    Part::Two => 0..i,
                };
                for j in range {
                    if grid[x + j][y] == true {
                        count += (
							grid[x + i]    [y + j]     &&
							grid[x]        [y + i - j] &&
							grid[x + i - j][y + i]
						) as i32;
                    }
                }
            }
        }
    }

    println!("{count}");
}
