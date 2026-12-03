use advent2026::{Part, advent_main};
use bare_metal_modulo::{MNum, ModNumC};
use hash_histogram::HashHistogram;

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
                println!("{}", part2(program.trim()));
            }
        }
        Ok(())
    })
}

fn part1(program: &str) -> usize {
    let mut moves = 0;
    let mut pos: ModNumC<usize, PATTERN_LEN> = ModNumC::new(0);
    for color in program.chars() {
        let move_count = move_count(color, pos);
        moves += move_count;
        pos += move_count;
    }
    moves
}

fn part2(program: &str) -> usize {
    let mut available = program.chars().collect::<HashHistogram<char, usize>>();
    let mut moves = 0;
    let mut pos: ModNumC<usize, PATTERN_LEN> = ModNumC::new(0);
    while available.total_count() > 0 {
        let mut move_counts = HashHistogram::new();
        for (c, _) in available.iter() {
            move_counts.bump_by(c, move_count(*c, pos));
        }
        let winner = move_counts.ranking()[0];
        available.dec(&winner);
        let move_count = move_counts.count(&winner);
        moves += move_count;
        pos += move_count;
    }
    moves
}

fn move_count(color: char, pos: ModNumC<usize, PATTERN_LEN>) -> usize {
    let mut moves = 0;
    loop {
        moves += 1;
        if PATTERN[(pos + moves).a()] == color {
            return moves;
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::{part1, part2};

    #[test]
    fn test_one() {
        for (program, expected) in [("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)] {
            assert_eq!(part1(program), expected);
        }
    }

    #[test]
    fn test_two() {
        for (program, expected) in [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103),
        ] {
            assert_eq!(part2(program), expected);
        }
    }
}
