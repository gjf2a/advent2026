use advent2026::{
    Part, advent_main,
    grid::{GridCharWorld, ManyWorlds},
    multidim::{DirType, ManhattanDir},
    search_iter::BfsIter,
};
use enum_iterator::all;

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let file_str = std::fs::read_to_string(filename)?;
        let worlds = file_str.parse::<ManyWorlds<char>>()?;
        match part {
            Part::One => {
                todo!("No part 1 yet")
            }
            Part::Two => {
                todo!("No part 2 yet")
            }
        }
        Ok(())
    })
}

fn min_instructions_to_shelters(world: &GridCharWorld) -> usize {
    let mut iter = BfsIter::new(world.clone(), |w| {
        println!("popping\n{w}\n");
        let mut successors = vec![];
        for (robot, _) in w.position_value_iter().filter(|(_, v)| *v == '@') {
            for dir in all::<ManhattanDir>() {
                let n = dir.neighbor(robot);
                //assert!(n != robot);
                if let Some(v) = w.value(n) {
                    if v == '.' {
                        let mut next = w.clone();
                        //next.swap(n, robot);
                        next.set(robot, '.');
                        next.set(n, '@');
                        println!("Pushing...\n{next}");
                        assert!(next != *w);
                        successors.push(next);
                    } else if v == 'S' {
                        let mut next = w.clone();
                        next.set(robot, '.');
                        next.set(n, 'H');
                        println!("Pushing...\n{next}");
                        successors.push(next);
                    }
                }
            }
        }
        println!("# successors: {}", successors.len());
        successors
    });
    if let Some(w) = iter
        .by_ref()
        .find(|n| n.position_value_iter().filter(|(_, c)| *c == '@').count() == 0)
    {
        iter.path_back_from(&w).len()
    } else {
        panic!("oops");
    }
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
