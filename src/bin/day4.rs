use advent2026::{Part, advent_main, all_lines, combinations::ComboIterator};

const COLORS: &'static str = "roygbv";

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
                println!("{}", part2(filename)?);
            }
        }
        Ok(())
    })
}

fn part1_row(pattern: &str) -> usize {
    for size in 1..pattern.len() {
        for v in ComboIterator::new(COLORS.chars(), size) {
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

fn part2(filename: &str) -> anyhow::Result<usize> {
    let mut target = String::new();
    for line in all_lines(filename)? {
        target.push_str(&line);
    }
    Ok(grow_patterns_until(&target))
}

fn grow_patterns_until(target: &str) -> usize {
    let target_bytes = target.as_bytes();
    let mut patterns = vec![];
    char_grow(target_bytes[0] as char, &vec![], &mut patterns);
    for i in 1..target.len() {
        println!("i: {i} patterns.len(): {}", patterns.len());
        for candidate in patterns.iter() {
            if repeated_match(candidate, target) {
                return i;
            }
        }
        let mut new_patterns = vec![];
        for pattern in patterns.iter() {
            char_grow(target_bytes[i] as char, pattern, &mut new_patterns);
        }
        std::mem::swap(&mut new_patterns, &mut patterns);
    }
    target.len()
}

fn char_grow(current_char: char, pattern: &Vec<char>, patterns: &mut Vec<Vec<char>>) {
    if current_char == '?' {
        for color in COLORS.chars() {
            let mut pattern = pattern.clone();
            pattern.push(color);
            patterns.push(pattern);
        }
    } else {
        let mut pattern = pattern.clone();
        pattern.push(current_char);
        patterns.push(pattern);
    }
}

#[cfg(test)]
mod tests {
    use advent2026::combinations::ComboIterator;

    use crate::{grow_patterns_until, part1_row, repeated_match};

    const EXAMPLE_1: [(&str, usize); 6] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    const EXAMPLE_2: (&'static str, usize) = ("rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r", 16);

    #[test]
    fn test_part1_row() {
        for (pattern, target) in EXAMPLE_1.iter() {
            assert_eq!(part1_row(pattern), *target);
        }
    }

    #[test]
    fn test_grow_patterns_until_part_1() {
        for (target, expected) in EXAMPLE_1.iter() {
            assert_eq!(grow_patterns_until(target), *expected);
        }
    }

    #[test]
    fn test_grow_patterns_until_part_2() {
        assert_eq!(grow_patterns_until(EXAMPLE_2.0), EXAMPLE_2.1);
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
