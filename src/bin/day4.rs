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
    let subs = all_fixed_subsequences(target);
    let target_bytes = target.as_bytes();
    let mut patterns = vec![];
    char_grow(target_bytes[0] as char, &vec![], &mut patterns, &subs);
    for i in 1..target.len() {
        println!("i: {i} patterns.len(): {}", patterns.len());
        for candidate in patterns.iter() {
            if repeated_match(candidate, target) {
                return i;
            }
        }
        let mut new_patterns = vec![];
        for pattern in patterns.iter() {
            char_grow(target_bytes[i] as char, pattern, &mut new_patterns, &subs);
        }
        std::mem::swap(&mut new_patterns, &mut patterns);
    }
    target.len()
}

fn char_grow(
    current_char: char,
    pattern: &Vec<char>,
    patterns: &mut Vec<Vec<char>>,
    subs: &Vec<(String, usize)>,
) {
    let expansions = if current_char == '?' {
        COLORS.chars().collect::<Vec<_>>()
    } else {
        vec![current_char]
    };
    for color in expansions {
        let mut pattern = pattern.clone();
        pattern.push(color);
        if all_subs_matchable(&pattern, subs) {
            patterns.push(pattern);
        }
    }
}

fn all_fixed_subsequences(target: &str) -> Vec<(String, usize)> {
    let mut subseqs = vec![];
    let mut current = None;
    for (i, c) in target.char_indices() {
        if c == '?' {
            if let Some((start, span)) = current {
                current = None;
                subseqs.push((target[start..(start + span)].to_string(), start));
            }
        } else {
            match &mut current {
                None => current = Some((i, 1)),
                Some((_, span)) => *span += 1,
            }
        }
    }
    subseqs
}

fn all_subs_matchable(candidate: &Vec<char>, subseqs: &Vec<(String, usize)>) -> bool {
    subseqs.iter().all(|(subseq, start)| {
        candidate.len() >= *start + subseq.len() && matchable(candidate, subseq)
    })
}

fn matchable(candidate: &Vec<char>, subseq: &str) -> bool {
    (0..candidate.len()).any(|start| matches_at(candidate, subseq, start))
}

fn matches_at(candidate: &Vec<char>, subseq: &str, start: usize) -> bool {
    subseq
        .chars()
        .zip((start..).map(|i| candidate[i % candidate.len()] as char))
        .all(|(c1, c2)| c1 == c2)
}

#[cfg(test)]
mod tests {
    use advent2026::combinations::ComboIterator;

    use crate::{
        all_fixed_subsequences, grow_patterns_until, matchable, part1_row, repeated_match,
    };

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

    #[test]
    fn test_all_fixed_subsequences() {
        let expected = vec![
            ("rro", 0),
            ("g", 6),
            ("g", 8),
            ("r", 14),
            ("g", 22),
            ("yy", 26),
            ("v", 29),
            ("o", 31),
            ("vb", 35),
            ("g", 38),
            ("y", 42),
            ("v", 45),
            ("or", 47),
            ("r", 53),
            ("o", 55),
            ("r", 64),
            ("v", 67),
            ("r", 69),
        ];
        for ((sub, start), (expect_sub, expect_start)) in all_fixed_subsequences(EXAMPLE_2.0)
            .iter()
            .zip(expected.iter())
        {
            assert_eq!(sub, expect_sub);
            assert_eq!(start, expect_start);
        }
    }

    #[test]
    fn test_matchable_positive() {
        let solution = "rrovbrgogryybvro".chars().collect::<Vec<_>>();
        for (subseq, _) in all_fixed_subsequences(EXAMPLE_2.0) {
            assert!(matchable(&solution, &subseq));
        }
    }

    #[test]
    fn test_matchable_negative() {
        let not_solution = "rrovbrgogrybvro".chars().collect::<Vec<_>>();
        for (subseq, _) in all_fixed_subsequences(EXAMPLE_2.0) {
            if subseq == "yy" {
                assert!(!matchable(&not_solution, &subseq));
            } else {
                assert!(matchable(&not_solution, &subseq));
            }
        }
    }
}
