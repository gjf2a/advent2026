use std::{
    collections::{BTreeSet, VecDeque},
    fmt::Display,
    str::FromStr,
};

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

fn run_program(program: &Vec<Instr>, init: i64) -> i64 {
    run_program_from(program, init, 0)
}

fn run_program_from(program: &Vec<Instr>, init: i64, start: usize) -> i64 {
    (start..program.len()).map(|i| program[i]).fold(init, |acc, instr| instr.apply(acc))
}

fn naive_invert(program: &Vec<Instr>, goal: i64) -> VecDeque<BTreeSet<i64>> {
    let mut result = VecDeque::new();
    result.push_front(BTreeSet::new());
    result[0].insert(goal);
    for i in (0..program.len()).rev() {
        let mut new_candidates = BTreeSet::new();
        for answer in result[0].iter() {
            let (one, two) = program[i].invert(*answer);
            new_candidates.insert(one);
            two.map(|v| new_candidates.insert(v));
        }
        let checked_candidates = new_candidates.iter().filter(|v| run_program_from(program, **v, i) == goal).copied().collect();
        result.push_front(checked_candidates);
    }
    result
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

    fn invert(&self, answer: i64) -> i64 {
        match self {
            Math::Add(v) => answer - *v,
            Math::Sub(_) => self.apply(answer),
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

    fn invert(&self, answer: i64) -> (i64, Option<i64>) {
        match self.cond {
            Some(cond) => {
                let inverted = self.math.invert(answer);
                (
                    answer,
                    if cond.check(inverted) {
                        Some(inverted)
                    } else {
                        None
                    },
                )
            }
            None => (self.math.invert(answer), None),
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

impl Display for Instr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "acc = ")?;
        match self.math {
            Math::Add(v) => write!(f, "acc + {v}")?,
            Math::Sub(v) => write!(f, "{v} - acc")?,
        }
        if let Some(cond) = self.cond {
            match cond {
                Cond::Less(v) => write!(f, " if acc < {v}")?,
                Cond::Greater(v) => write!(f, " if acc > {v}")?,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use crate::{Instr, naive_invert, run_program};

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

    fn passes_from(program: &Vec<Instr>, step: usize, value: i64, goal: i64) -> bool {
        (step..program.len())
            .map(|i| program[i])
            .fold(value, |v, instr| instr.apply(v))
            == goal
    }

    #[test]
    fn explore_2_naive() {
        let program = EXAMPLE
            .lines()
            .map(|line| line.parse::<Instr>().unwrap())
            .collect::<Vec<_>>();
        let result = naive_invert(&program, 2026);
        for (i, row) in result.iter().enumerate() {
            println!("row {i}: {} answers", row.len());
            if i < program.len() {
                println!("{}", program[i]);
            }
            println!("{row:?}");
            let passing: Vec<i64> = row
                .iter()
                .filter(|v| passes_from(&program, i, **v, 2026))
                .copied()
                .collect();
            println!("# passing: {}", passing.len());
            println!("{passing:?}\n");
        }
    }
}
