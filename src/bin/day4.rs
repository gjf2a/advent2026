use advent2026::{Part, advent_main, all_lines, combinations::ComboIterator};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        match part {
            Part::One => {
                let s = all_lines(filename)?
                    .map(|pattern| part1_row(&pattern))
                    .sum::<usize>();
                println!("{s}");
            }
            Part::Two => {
                todo!("No part 2 yet")
            }
        }
        Ok(())
    })
}

fn part1_row(pattern: &str) -> usize {
    for size in 1..pattern.len() {
        for v in ComboIterator::new("roygbv".chars(), size) {
            if repeated_match(&v, pattern) {
                return size;
            }
        }
    }
    pattern.len()
}

fn repeated_match(candidate: &Vec<char>, pattern: &str) -> bool {
    pattern
        .char_indices()
        .all(|(i, c)| c == '?' || c == candidate[i % candidate.len()])
}

#[cfg(test)]
mod tests {
    use advent2026::combinations::ComboIterator;

    use crate::{part1_row, repeated_match};

    const EXAMPLE_1: [(&str, usize); 6] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    #[test]
    fn test_part1_row() {
        for (pattern, target) in EXAMPLE_1.iter() {
            assert_eq!(part1_row(pattern), *target);
        }
    }

    #[test]
    fn test_repeated_match() {
        for (true_test, false_test, pattern) in [
            ("rgb", Some("rgbr"), "rgbrgbrgbr"),
            ("vr", Some("rv"), "?rv"),
            ("ovyvo", Some("ovyov"), "o??v???y"),
            ("bvbg", Some("bbbg"), "??bg?v??"),
            ("b", Some("o"), "??b?????"),
            ("r", None, "???"),
        ] {
            assert!(repeated_match(&true_test.chars().collect(), pattern));
            if let Some(false_test) = false_test {
                assert!(!repeated_match(&false_test.chars().collect(), pattern));
            }
        }
    }

    #[test]
    fn combos() {
        for v in ComboIterator::new("roygbv".chars(), 2) {
            println!("{v:?}");
        }
    }
}
