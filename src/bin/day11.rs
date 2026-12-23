use std::str::FromStr;

use advent2026::{Part, advent_main, all_lines};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        match part {
            Part::One => {
                let program = all_lines(filename)?
                    .map(|s| s.parse::<Instr>())
                    .collect::<Result<Vec<_>, _>>()?;
                println!("{}", run_program(&program, 2026));
            }
            Part::Two => {
                todo!("No part 2 yet")
            }
        }
        Ok(())
    })
}

fn run_program(program: &Vec<Instr>, start: i64) -> i64 {
    program.iter().fold(start, |acc, instr| instr.apply(acc))
}

#[derive(Copy, Clone, Debug)]
enum Cond {
    Less(i64),
    Greater(i64),
}

#[derive(Copy, Clone, Debug)]
enum Math {
    Add(i64),
    Sub(i64),
}

#[derive(Copy, Clone, Debug)]
struct Instr {
    math: Math,
    cond: Option<Cond>,
}

impl Cond {
    fn check(&self, value: i64) -> bool {
        match self {
            Cond::Less(v) => value < *v,
            Cond::Greater(v) => value > *v,
        }
    }
}

impl Math {
    fn apply(&self, value: i64) -> i64 {
        match self {
            Math::Add(v) => value + *v,
            Math::Sub(v) => *v - value,
        }
    }
}

impl Instr {
    fn apply(&self, value: i64) -> i64 {
        if self.cond.map_or(true, |cond| cond.check(value)) {
            self.math.apply(value)
        } else {
            value
        }
    }
}

impl FromStr for Instr {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let if_split = s.split(" if ").collect::<Vec<_>>();
        let math_split = if_split[0]
            .split(" = ")
            .skip(1)
            .next()
            .unwrap()
            .split_whitespace()
            .collect::<Vec<_>>();
        let math = if math_split[1] == "+" {
            Math::Add(math_split[2].parse()?)
        } else {
            Math::Sub(math_split[0].parse()?)
        };
        let cond = if if_split.len() > 1 {
            let cond_split = if_split[1].split_whitespace().collect::<Vec<_>>();
            Some(if cond_split[1] == ">" {
                Cond::Greater(cond_split[2].parse()?)
            } else {
                Cond::Less(cond_split[2].parse()?)
            })
        } else {
            None
        };
        Ok(Self { math, cond })
    }
}

#[cfg(test)]
mod tests {
    use crate::{Instr, run_program};

    const EXAMPLE: &'static str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

    #[test]
    fn test1() {
        let program = EXAMPLE
            .lines()
            .map(|line| line.parse::<Instr>().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(run_program(&program, 2026), 3545);
    }
}
