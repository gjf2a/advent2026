use advent2026::{Part, advent_main};
use bare_metal_modulo::{MNum, ModNumC};

const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const PATTERN_LEN: usize = PATTERN.len();

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let program = std::fs::read_to_string(filename)?;
        match part {
            Part::One => {
                println!("{}", part1(program.trim()));
            }
            Part::Two => {
                todo!("No part 2 yet")
            }
        }
        Ok(())
    })
}

fn part1(program: &str) -> usize {
    let mut moves = 0;
    let mut pos: ModNumC<usize, PATTERN_LEN> = ModNumC::new(0);
    for color in program.chars() {
        loop {
            moves += 1;
            pos += 1;
            if PATTERN[pos.a()] == color {
                break;
            }
        }
    }
    moves
}

#[cfg(test)]
mod tests {
    use crate::part1;

    #[test]
    fn test_one() {
        for (program, expected) in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)] {
            assert_eq!(part1(program), expected);
        }
    }
}
