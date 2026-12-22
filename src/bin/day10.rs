use advent2026::{
    Part, advent_main, grid::{GridCharWorld, ManyWorlds}, multidim::{DirType, ManhattanDir, Position}, search_iter::BfsIter,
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
                todo!("No part 2 yet")
            }
        }
        Ok(())
    })
}

fn part1(worlds: &ManyWorlds<char>) -> usize {
    worlds.worlds().iter().map(|w| min_instructions_to_shelters(w)).product()
}

#[derive(Clone, Eq, PartialEq, Hash, Debug)]
struct Node {
    robots: Vec<Position>,
    shelters: Vec<Position>,
}

impl Node {
    fn new(world: &GridCharWorld) -> Self {
        Self {
            robots: world.position_value_iter().filter(|(_, v)| *v == '@').map(|(p, _)| p).collect(),
            shelters: world.position_value_iter().filter(|(_, v)| *v == 'S').map(|(p, _)| p).collect(),
        }
    }

    fn done(&self) -> bool {
        self.robots == self.shelters
    }

    fn successors(&self, world: &GridCharWorld) -> Vec<Node> {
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
}

fn min_instructions_to_shelters(world: &GridCharWorld) -> usize {
    let mut iter = BfsIter::new(Node::new(world), |n| n.successors(world));
    if let Some(n) = iter.by_ref().find(|n| n.done()) {
        iter.path_back_from(&n).len() - 1
    } else {
        panic!("oops");
    }
    /* 
    let mut iter = BfsIter::new(world.clone(), |w| {
        let mut successors = vec![];
        for (robot, _) in w.position_value_iter().filter(|(_, v)| *v == '@') {
            for dir in all::<ManhattanDir>() {
                let n = dir.neighbor(&robot);
                if let Some(v) = w.value(&n) {
                    if v == '.' {
                        let mut next = w.clone();
                        next.swap(&n, &robot);
                        successors.push(next);
                    } else if v == 'S' {
                        let mut next = w.clone();
                        next.set(&robot, '.');
                        next.set(&n, 'H');
                        successors.push(next);
                    }
                }
            }
        }
        successors
    });
    if let Some(w) = iter
        .by_ref()
        .find(|n| n.position_value_iter().filter(|(_, c)| *c == '@').count() == 0)
    {
        iter.path_back_from(&w).len() - 1
    } else {
        panic!("oops");
    }
    */
}

#[cfg(test)]
mod tests {
    use advent2026::grid::ManyWorlds;

    use crate::min_instructions_to_shelters;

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
    fn example_1() {
        let worlds = EXAMPLE.parse::<ManyWorlds<char>>().unwrap();
        let expected_min = vec![28, 36, 48];
        for (world, expected) in worlds.worlds().iter().zip(expected_min.iter()) {
            assert_eq!(min_instructions_to_shelters(world), *expected);
        }
    }
}
