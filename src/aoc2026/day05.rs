/* SPDX-License-Identifier: 0BSD */

use std::{collections::HashSet, hash::Hash};

use crate::common::Part;

// static PATH: &str = "testdata/t26day05.txt";
static PATH: &str = "inputs/i26day05.txt";

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct FancyNumber {
    backing: u64,
}

impl FancyNumber {
    fn new() -> Self {
        FancyNumber { backing: 0 }
    }
    fn appended(self, digit: u8) -> Self {
        if digit == 0 {
            return FancyNumber {
                backing: digit.into(),
            };
        }
        FancyNumber {
            backing: (self.backing.to_string() + digit.to_string().as_str())
                .parse()
                .unwrap(),
        }
    }
    fn multiplied(self, digit: u8) -> Self {
        FancyNumber {
            backing: self.backing * digit as u64,
        }
    }
    fn divided(self, digit: u8) -> Self {
        assert!(digit != 0);
        FancyNumber {
            backing: self.backing / digit as u64,
        }
    }
    fn replaced(self, a: u8, b: u8) -> Self {
        FancyNumber {
            backing: self
                .backing
                .to_string()
                .replace(a.to_string().as_str(), b.to_string().as_str())
                .parse()
                .unwrap(),
        }
    }
    fn octaled(self) -> Self {
        FancyNumber {
            backing: format!("{:o}", self.backing).parse().unwrap(),
        }
    }
    fn backspaced(self) -> Self {
        if self.backing == 0 {
            return self;
        }
        let mut s = self.backing.to_string();
        s.truncate(s.len() - 1);
        if s.len() == 0 {
            FancyNumber { backing: 0 }
        } else {
            FancyNumber {
                backing: s.parse().unwrap(),
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum Command {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    ToOctal,
    Backspace,
}

impl Command {
    fn operate(self, numb: FancyNumber) -> FancyNumber {
        match self {
            Command::Append(n) => numb.appended(n),
            Command::Multiply(n) => numb.multiplied(n),
            Command::Divide(n) => numb.divided(n),
            Command::Replace(a, b) => numb.replaced(a, b),
            Command::ToOctal => numb.octaled(),
            Command::Backspace => numb.backspaced(),
        }
    }
}

fn parsefile(input: String) -> Vec<Command> {
    let mut cmds = Vec::new();
    for button in input.split([' ', '\n']) {
        if button.len() == 0 {
            continue;
        }
        let content = button.split_at(1).1.split_at(button.len() - 2).0;
        if content == "bksp" {
            cmds.push(Command::Backspace);
            continue;
        } else if content == "oct" {
            cmds.push(Command::ToOctal);
            continue;
        }
        if content.chars().nth(0).unwrap() == '*' {
            let num = content.split_at(1).1;
            cmds.push(Command::Multiply(num.parse().unwrap()));
            continue;
        } else if content.chars().nth(0).unwrap() == '/' {
            let num = content.split_at(1).1;
            cmds.push(Command::Divide(num.parse().unwrap()));
            continue;
        }
        if content.len() != 1 {
            let mut parts = content.split("->");
            cmds.push(Command::Replace(
                parts.next().unwrap().parse().unwrap(),
                parts.next().unwrap().parse().unwrap(),
            ));
            continue;
        }
        cmds.push(Command::Append(content.parse().unwrap()));
    }
    cmds
}

fn numbersbfs(cmds: Vec<Command>, part: Part) -> u64 {
    let mut results = HashSet::new();
    let mut lastnums = HashSet::from([FancyNumber::new()]);

    let mut changed;
    let mut i = 0;
    while i < 3 {
        changed = false;

        let mut newnums = HashSet::new();
        for ln in lastnums.iter().cloned() {
            for cmd in cmds.iter().cloned() {
                let nn = cmd.operate(ln);
                if nn.backing <= 9999 {
                    newnums.insert(nn);
                }
            }
        }

        for e in newnums.iter().cloned() {
            changed |= results.insert(e);
        }

        lastnums.clear();
        lastnums = newnums;

        if changed == false {
            break;
        }

        if matches!(part, Part::One) {
            i += 1;
        }
    }
    return results
        .iter()
        .cloned()
        .map(|n| n.backing)
        .reduce(|a, b| a + b)
        .unwrap();
}

pub fn main(part: Part) {
    let file = parsefile(
        std::fs::read_to_string(PATH).expect(format!("Error: {} missing!", PATH).as_str()),
    );
    println!("{}", numbersbfs(file, part));
}
