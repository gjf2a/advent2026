use std::cmp::min;

use advent2026::{Part, advent_main, grid::GridCharWorld, multidim::Position};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let gw = GridCharWorld::from_char_file(filename)?;
        println!("width and height: {}, {}", gw.width(), gw.height());
        match part {
            Part::One => {
                println!("{}", part1(&gw));
            }
            Part::Two => {
                println!("{}", part2(&gw));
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
    gw.value(&p).map_or(false, |v| v == '#')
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

fn part2(gw: &GridCharWorld) -> usize {
    gw.position_iter()
        .filter(|p| hashtag(*p, gw))
        .map(|p| weird_squares_anchored_at(p, gw))
        .sum()
}

fn weird_squares_anchored_at(p: Position, gw: &GridCharWorld) -> usize {
    let mut weird_squares = 0;
    for size in 1..((gw.width() + gw.height()) as isize) {
        for x in 1..=size {
            let y = size - x;
            if hashtag(p, gw)
                && hashtag(p + (x, y), gw)
                && hashtag(p + (-y, x), gw)
                && hashtag(p + (-y + x, x + y), gw)
            {
                weird_squares += 1;
            }
        }
    }
    weird_squares
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use advent2026::grid::GridCharWorld;

    use crate::{part1, part2};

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

    const EXAMPLES_2: [(&str, usize); 8] = [
        (
            "#...#
.....
.....
.....
#...#",
            1,
        ),
        (
            ".#...
....#
.....
#....
...#.",
            1,
        ),
        (
            "..#..
.....
#...#
.....
..#..",
            1,
        ),
        (
            "....#..
.......
#......
.......
......#
.......
..#....",
            1,
        ),
        (
            "#..#..#
.......
.......
#..#..#
.......
.......
#..#..#",
            6,
        ),
        (
            "..#....
....#..
.#....#
...#...
#....#.
..#....
....#..",
            6,
        ),
        (
            "#.###
.##.#
##.##
.#.#.
.##.#",
            5,
        ),
        (
            "#######
#######
#######
#######
#######
#######
#######",
            196,
        ),
    ];

    #[test]
    fn test_2() {
        for (grid, expected) in EXAMPLES_2.iter() {
            let gw = GridCharWorld::from_str(*grid).unwrap();
            assert_eq!(part2(&gw), *expected);
        }
    }
}
