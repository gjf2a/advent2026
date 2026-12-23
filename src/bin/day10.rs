use advent2026::{
    Part, advent_main,
    grid::{GridCharWorld, ManyWorlds},
    multidim::{DirType, ManhattanDir, Position},
    pt,
    search_iter::{BfsIter, PrioritySearchIter},
};
use enum_iterator::all;

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let file_str = std::fs::read_to_string(filename)?;
        let worlds = file_str.parse::<ManyWorlds<char>>()?;
        match part {
            Part::One => {
                println!("{}", part1(&worlds));
            }
            Part::Two => {
                println!("{}", part2(&worlds));
            }
        }
        Ok(())
    })
}

fn part1(worlds: &ManyWorlds<char>) -> usize {
    worlds.worlds().iter().map(|w| min_part_1(w)).product()
}

fn part2(worlds: &ManyWorlds<char>) -> usize {
    worlds.worlds().iter().map(|w| min_part_2(w)).product()
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct Node {
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

impl Node {
    fn new(world: &GridCharWorld) -> Self {
        Self {
            robots: world
                .position_value_iter()
                .filter(|(_, v)| *v == '@')
                .map(|(p, _)| p)
                .collect(),
            shelters: world
                .position_value_iter()
                .filter(|(_, v)| *v == 'S')
                .map(|(p, _)| p)
                .collect(),
        }
    }

    fn done(&self) -> bool {
        self.robots == self.shelters
    }

    fn part1(&self, world: &GridCharWorld) -> Vec<Self> {
        let mut result = vec![];
        for (i, robot) in self.robots.iter().enumerate() {
            if !self.shelters.contains(robot) {
                for dir in all::<ManhattanDir>() {
                    let n = dir.neighbor(robot);
                    if let Some(v) = world.value(&n) {
                        if v != '#' && !self.robots.contains(&n) {
                            let mut next = self.clone();
                            next.robots[i] = n;
                            result.push(next);
                        }
                    }
                }
            }
        }
        result
    }

    fn part2(&self, world: &GridCharWorld) -> Vec<(Self, usize)> {
        let mut result = vec![];
        for dir in all::<ManhattanDir>() {
            let mut next = self.clone();
            for (i, robot) in self.robots.iter().enumerate() {
                let n = dir.neighbor(robot);
                let can_move = world.value(&n).map_or(false, |v| v != '#');
                if can_move {
                    next.robots[i] = n;
                }
            }
            result.push((next, 1));
        }
        result
    }
}

fn split_worlds(world: &GridCharWorld) -> Vec<GridCharWorld> {
    let mut vertical_bars = vec![];
    for col in 0..world.width() {
        if (0..world.height()).all(|row| {
            world
                .value(&pt!(col as isize, row as isize))
                .map_or(false, |v| v == '#')
        }) {
            vertical_bars.push(col);
        }
    }
    assert!(vertical_bars.len() >= 2);

    let mut result = vec![];
    for i in 0..(vertical_bars.len() - 1) {
        let bar_start = vertical_bars[i];
        let bar_end = vertical_bars[i + 1];
        let mut grid = GridCharWorld::new(bar_end - bar_start + 1, world.height(), '#');
        for col in bar_start..=bar_end {
            for row in 0..world.height() {
                let old_p = pt!(col as isize, row as isize);
                let new_p = pt!((col - bar_start) as isize, row as isize);
                grid.set(&new_p, world.value(&old_p).unwrap());
            }
        }
        result.push(grid);
    }
    result
}

fn min_part_1(world: &GridCharWorld) -> usize {
    split_worlds(world)
        .iter()
        .map(|w| min_instructions_to_shelters(w))
        .sum()
}

fn min_instructions_to_shelters(world: &GridCharWorld) -> usize {
    let mut iter = BfsIter::new(Node::new(world), |n| n.part1(world));
    if let Some(n) = iter.find(|n| n.done()) {
        iter.path_back_from(&n).len() - 1
    } else {
        panic!("oops");
    }
}

fn min_part_2(world: &GridCharWorld) -> usize {
    let mut iter = PrioritySearchIter::a_star(
        Node::new(world),
        |n| n.part2(world),
        |n| {
            n.robots
                .iter()
                .zip(n.shelters.iter())
                .map(|(r, s)| r.manhattan_distance(s))
                .min()
                .unwrap() as usize
        },
    );
    if let Some(n) = iter.find(|n| n.done()) {
        iter.path_back_from(&n).len() - 1
    } else {
        panic!("oops");
    }
}

#[cfg(test)]
mod tests {
    use advent2026::grid::ManyWorlds;

    use crate::{min_part_1, min_part_2};

    const EXAMPLE: &'static str = "###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################";

    #[test]
    fn part_1() {
        let worlds = EXAMPLE.parse::<ManyWorlds<char>>().unwrap();
        let expected_min = vec![28, 36, 48];
        for (world, expected) in worlds.worlds().iter().zip(expected_min.iter()) {
            assert_eq!(min_part_1(world), *expected);
        }
    }

    #[test]
    fn part_2() {
        let worlds = EXAMPLE.parse::<ManyWorlds<char>>().unwrap();
        let expected_min = vec![21, 16, 34];
        for (world, expected) in worlds.worlds().iter().zip(expected_min.iter()) {
            assert_eq!(min_part_2(world), *expected);
        }
    }
}
