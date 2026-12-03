use std::cmp::min;

use advent2026::{Part, advent_main, grid::GridCharWorld, multidim::Position};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let gw = GridCharWorld::from_char_file(filename)?;
        match part {
            Part::One => {
                println!("{}", part1(&gw));
            }
            Part::Two => {
                todo!("No part 2 yet")
            }
        }
        Ok(())
    })
}

fn part1(gw: &GridCharWorld) -> usize {
    gw.position_iter()
        .filter(|p| hashtag(*p, gw))
        .map(|p| square_sizes_anchored_at(p, gw).len())
        .sum()
}

fn hashtag(p: Position, gw: &GridCharWorld) -> bool {
    gw.value(p).map_or(false, |v| v == '#')
}

fn square_sizes_anchored_at(p: Position, gw: &GridCharWorld) -> Vec<isize> {
    let mut sizes_at = vec![];
    for size in 1..min(gw.width() as isize - p[0], gw.height() as isize - p[1]) {
        if hashtag(p, gw)
            && hashtag(p + (size, 0), gw)
            && hashtag(p + (0, size), gw)
            && hashtag(p + (size, size), gw)
        {
            sizes_at.push(size);
        }
    }
    sizes_at
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use advent2026::grid::GridCharWorld;

    use crate::part1;

    const EXAMPLES_1: [(&str, usize); 10] = [
        (
            "#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            ".#..#
.....
.....
.#..#
.....",
            1,
        ),
        (
            ".....
.....
.##..
.##..
.....",
            1,
        ),
        (
            "#.###
.##.#
##.##
.#.#.
.##.#",
            1,
        ),
        (
            "#..#
.##.
.##.
#..#",
            2,
        ),
        (
            "#...#
.....
..#.#
.....
#.#.#",
            2,
        ),
        (
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#",
            2,
        ),
        (
            ".##..
.##.#
.....
#.##.
..##.",
            2,
        ),
        (
            "#.#.#
.....
#.#.#
.....
#.#.#",
            5,
        ),
        (
            "#####
#####
#####
#####
#####",
            30,
        ),
    ];

    #[test]
    fn test_1() {
        for (grid, expected) in EXAMPLES_1.iter() {
            let gw = GridCharWorld::from_str(*grid).unwrap();
            assert_eq!(part1(&gw), *expected);
        }
    }
}
