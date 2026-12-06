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
    Ok(find_matching_length(&target))
}

fn find_matching_length(target: &str) -> usize {
    for length in 1..target.len() {
        if let Some(_) = match_at_length(&target, length) {
            return length;
        }
    }
    target.len()
}

fn match_at_length(target: &str, length: usize) -> Option<Vec<char>> {
    let mut slots = std::iter::repeat_n('?', length).collect::<Vec<_>>();
    for (i, c) in target.char_indices() {
        if c != '?' {
            if slots[i % length] == '?' {
                slots[i % length] = c;
            } else if slots[i % length] != c {
                return None;
            }
        }
    }
    Some(slots)
}

#[cfg(test)]
mod tests {
    use advent2026::combinations::ComboIterator;

    use crate::{find_matching_length, part1_row, repeated_match};

    const EXAMPLE_1: [(&str, usize); 6] = [
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    const EXAMPLE_2: (&'static str, usize) = (
        "rro???g?g?????r???????g???yy?v?o???vb?g???y??v?or????r?o????????r??v?r",
        16,
    );

    #[test]
    fn test_part1_row() {
        for (pattern, target) in EXAMPLE_1.iter() {
            assert_eq!(part1_row(pattern), *target);
        }
    }

    #[test]
    fn test_part2() {
        assert_eq!(find_matching_length(EXAMPLE_2.0), EXAMPLE_2.1);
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
