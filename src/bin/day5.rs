use std::{collections::HashSet, str::FromStr};

use advent2026::{Part, advent_main, all_lines, search_iter::BfsIter};

// Part 1 failing value: 15445 is too low.

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let input = all_lines(filename)?.next().unwrap();
        match part {
            Part::One => {
                println!("{}", part1(&input));
            }
            Part::Two => {
                println!("{}", part2(&input));
            }
        }
        Ok(())
    })
}

fn part1(input: &str) -> u64 {
    let mut values = HashSet::new();
    let buttons = buttons_from(input);
    let mut searcher = BfsIter::new((vec![], 0), |(pushes, value)| {
        let mut next_nodes = vec![];
        if !values.contains(value) {
            values.insert(*value);
            let display = digits_from(*value);
            for button in buttons.iter() {
                let mut candidate = pushes.clone();
                candidate.push(*button);
                if candidate.len() <= 3 {
                    let updated = button.apply(&display);
                    let updated_value = value_from(&updated);
                    next_nodes.push((candidate, updated_value));
                }
            }
        }
        next_nodes
    });
    searcher.by_ref().last();
    values.iter().sum()
}

fn part2(input: &str) -> u64 {
    let mut values = HashSet::new();
    let buttons = buttons_from(input);
    let mut searcher = BfsIter::new((vec![], 0), |(pushes, value)| {
        let mut next_nodes = vec![];
        if !values.contains(value) {
            values.insert(*value);
            let display = digits_from(*value);
            for button in buttons.iter() {
                let mut candidate = pushes.clone();
                candidate.push(*button);
                let updated = button.apply(&display);
                let updated_value = value_from(&updated);
                if updated_value < 10000 {
                    next_nodes.push((candidate, updated_value));
                }
            }
        }
        next_nodes
    });
    searcher.by_ref().last();
    values.iter().sum()
}

fn buttons_from(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|s| s.parse::<Button>().unwrap())
        .collect()
}

#[derive(Copy, Clone, Debug, Hash, Eq, PartialEq)]
enum Button {
    Append(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Octal,
    Backspace,
}

fn value_from(display: &Vec<u64>) -> u64 {
    let mut value = 0;
    for d in display.iter() {
        value *= 10;
        value += d;
    }
    value
}

fn digits_from(value: u64) -> Vec<u64> {
    if value == 0 {
        vec![0]
    } else {
        let mut result = vec![];
        let mut value = value;
        while value > 0 {
            result.push(value % 10);
            value /= 10;
        }
        result.reverse();
        result
    }
}

fn charbyte2num(charbyte: u8) -> anyhow::Result<u64> {
    let result = (charbyte - '0' as u8) as u64;
    if result > 9 {
        anyhow::bail!("Misshapen result from {charbyte}: {result}");
    }
    Ok(result)
}

impl FromStr for Button {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s == "[oct]" {
            Ok(Self::Octal)
        } else if s == "[bksp]" {
            Ok(Self::Backspace)
        } else {
            let bytes = s.as_bytes();
            if bytes[0] as char != '[' {
                anyhow::bail!("bad start");
            } else if bytes[1] as char == '*' {
                Ok(Self::Multiply(charbyte2num(bytes[2])?))
            } else if bytes[1] as char == '/' {
                Ok(Self::Divide(charbyte2num(bytes[2])?))
            } else {
                let num1 = charbyte2num(bytes[1])?;
                if bytes[2] as char == '-' {
                    Ok(Self::Replace(num1, charbyte2num(bytes[4])?))
                } else {
                    Ok(Self::Append(num1))
                }
            }
        }
    }
}

impl Button {
    fn apply(&self, display: &Vec<u64>) -> Vec<u64> {
        match self {
            Button::Append(n) => {
                if display.len() == 1 && display[0] == 0 {
                    vec![*n]
                } else {
                    let mut display = display.clone();
                    display.push(*n);
                    display
                }
            }
            Button::Multiply(n) => digits_from(value_from(display) * *n),
            Button::Divide(n) => digits_from(value_from(display) / *n),
            Button::Replace(a, b) => display
                .iter()
                .map(|n| if n == a { *b } else { *n })
                .collect(),
            Button::Octal => {
                let value = value_from(&display);
                let octal_str = format!("{value:o}");
                octal_str
                    .chars()
                    .map(|c| c.to_digit(10).unwrap() as u64)
                    .collect()
            }
            Button::Backspace => {
                if display.len() == 1 {
                    vec![0]
                } else {
                    let mut display = display.clone();
                    display.pop();
                    display
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{part1, part2};

    const EXAMPLE_1: &'static str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    #[test]
    fn test_part_1() {
        assert_eq!(part1(EXAMPLE_1), 4268);
    }

    #[test]
    fn test_part_2() {
        assert_eq!(part2(EXAMPLE_1), 35332647);
    }
}
