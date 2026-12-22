use std::str::FromStr;

use advent2026::{Part, advent_main};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let input = std::fs::read_to_string(filename)?;
        let spec = input.parse::<Spec>()?;
        match part {
            Part::One => {
                println!("{}", spec.extract_password());
            }
            Part::Two => {
                println!("{}", spec.extract_insane_password());
            }
        }
        Ok(())
    })
}

struct Spec {
    seed: String,
    start: usize,
    len: usize,
}

impl Spec {
    fn extract_password(&self) -> String {
        let mut src = self.seed.clone();
        let mut i = 1;
        while src.len() < self.start + self.len {
            let new_chars = (&src[(i - 1)..(2 * i - 1)]).to_string();
            for c in new_chars.chars().rev() {
                src.push(c);
            }
            i += 1;
        }
        (&src[self.start..(self.start + self.len)]).to_string()
    }

    fn extract_insane_password(&self) -> String {
        let start = self.start + 100_000_000_000_000;
        (start..(start + self.len))
            .map(|i| self.char_at(i))
            .collect()
    }

    fn char_at(&self, i: usize) -> char {
        if i < self.seed.len() {
            self.seed.as_bytes()[i] as char
        } else {
            todo!()
        }
    }
}

impl FromStr for Spec {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts = s.lines().collect::<Vec<_>>();
        let seed = parse_after(&parts[0], 1)?;
        let start = parse_after(&parts[1], 2)?.parse::<usize>()?;
        let len = parse_after(&parts[2], 2)?.parse::<usize>()?;
        Ok(Self {
            seed: seed.to_string(),
            start: start - 1,
            len,
        })
    }
}

fn parse_after(s: &str, num_skip: usize) -> anyhow::Result<&str> {
    s.split_whitespace()
        .skip(num_skip)
        .next()
        .ok_or(anyhow::anyhow!("oops"))
}

#[cfg(test)]
mod tests {
    use crate::Spec;

    const EXAMPLE_1: &str = "Seed: abcde
Password start: 60
Password length: 8";

    #[test]
    fn test_part_1() {
        let spec = EXAMPLE_1.parse::<Spec>().unwrap();
        assert_eq!(spec.extract_password(), "dceacbed");
    }

    #[test]
    fn test_part_2() {
        let spec = EXAMPLE_1.parse::<Spec>().unwrap();
        assert_eq!(spec.extract_insane_password(), "edebcaac");
    }
}
