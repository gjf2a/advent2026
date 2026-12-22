use advent2026::{
    Part, advent_main,
    grid::GridCharWorld,
    multidim::{DirType, ManhattanDir, Position},
};
use enum_iterator::all;

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let grid = GridCharWorld::from_char_file(filename)?;
        match part {
            Part::One => {
                let end = Part1Iterator { grid: Some(grid) }.last().unwrap();
                println!("{}", print_time(&end));
            }
            Part::Two => {
                todo!("No part 2 yet")
            }
        }
        Ok(())
    })
}

fn print_time(grid: &GridCharWorld) -> u64 {
    grid.position_value_iter()
        .map(|(p, v)| {
            let base_time = match v {
                '.' | '#' => 0,
                '|' => 2,
                '-' => 3,
                'F' => 5,
                '7' => 7,
                'L' => 11,
                'J' => 13,
                _ => panic!("oops! {v}"),
            };
            let position_factor = (p[0] * 1000 + p[1] + 1) as u64;
            base_time * position_factor
        })
        .sum()
}

struct Part1Iterator {
    grid: Option<GridCharWorld>,
}

impl Iterator for Part1Iterator {
    type Item = GridCharWorld;

    fn next(&mut self) -> Option<Self::Item> {
        let result = self.grid.clone();
        if let Some(prev_grid) = &self.grid {
            let mut new_grid = prev_grid.clone();
            for (p, v) in prev_grid.position_value_iter() {
                if v == '.' {
                    if let Some(new_tile) = new_tile_for(&p, prev_grid) {
                        new_grid.set(p, new_tile);
                    }
                }
            }
            self.grid = if new_grid == *prev_grid {
                None
            } else {
                Some(new_grid)
            };
        }
        result
    }
}

#[derive(Eq, PartialEq, Copy, Clone)]
enum NeighborState {
    Blocked,
    Incoming,
    None,
}

impl NeighborState {
    fn new(start: &Position, dir: ManhattanDir, world: &GridCharWorld) -> Self {
        assert_eq!(world.value(*start).unwrap(), '.');
        let neighbor = dir.neighbor(*start);
        match world.value(neighbor) {
            None => Self::Blocked,
            Some(c) => match c {
                '.' => Self::None,
                '#' => Self::Blocked,
                '|' => match dir {
                    ManhattanDir::N | ManhattanDir::S => Self::Incoming,
                    _ => Self::Blocked,
                },
                '-' => match dir {
                    ManhattanDir::E | ManhattanDir::W => Self::Incoming,
                    _ => Self::Blocked,
                },
                'F' => match dir {
                    ManhattanDir::W | ManhattanDir::N => Self::Incoming,
                    _ => Self::Blocked,
                },
                '7' => match dir {
                    ManhattanDir::N | ManhattanDir::E => Self::Incoming,
                    _ => Self::Blocked,
                },
                'L' => match dir {
                    ManhattanDir::S | ManhattanDir::W => Self::Incoming,
                    _ => Self::Blocked,
                },
                'J' => match dir {
                    ManhattanDir::S | ManhattanDir::E => Self::Incoming,
                    _ => Self::Blocked,
                },
                _ => panic!("Unrecognized char: {c}"),
            },
        }
    }
}

fn new_tile_for(p: &Position, world: &GridCharWorld) -> Option<char> {
    assert_eq!(world.value(*p).unwrap(), '.');
    let blocked: Vec<ManhattanDir> = all::<ManhattanDir>()
        .filter(|dir| NeighborState::new(p, *dir, world) == NeighborState::Blocked)
        .collect();
    let incoming: Vec<ManhattanDir> = all::<ManhattanDir>()
        .filter(|dir| NeighborState::new(p, *dir, world) == NeighborState::Incoming)
        .collect();
    if incoming.len() == 2 {
        match &incoming[..] {
            &[ManhattanDir::N, ManhattanDir::E] => Some('L'),
            &[ManhattanDir::N, ManhattanDir::S] => Some('|'),
            &[ManhattanDir::N, ManhattanDir::W] => Some('J'),
            &[ManhattanDir::E, ManhattanDir::S] => Some('F'),
            &[ManhattanDir::E, ManhattanDir::W] => Some('-'),
            &[ManhattanDir::S, ManhattanDir::W] => Some('7'),
            _ => panic!("oops 1"),
        }
    } else if blocked.len() == 2 {
        match &blocked[..] {
            &[ManhattanDir::N, ManhattanDir::E] => Some('7'),
            &[ManhattanDir::N, ManhattanDir::S] => Some('-'),
            &[ManhattanDir::N, ManhattanDir::W] => Some('F'),
            &[ManhattanDir::E, ManhattanDir::S] => Some('J'),
            &[ManhattanDir::E, ManhattanDir::W] => Some('|'),
            &[ManhattanDir::S, ManhattanDir::W] => Some('L'),
            _ => panic!("oops 2"),
        }
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use advent2026::grid::GridCharWorld;

    use crate::{Part1Iterator, print_time};

    const EX_1: &'static str = "...#..
......
F...F.
L..7..
......
...#..";

    const EX_1_ITER: &'static str = "F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ";

    const EX_2: &'static str = "F-7
|#|
L-J";

    #[test]
    fn test_ex_1() {
        let start = GridCharWorld::from_str(EX_1).unwrap();
        let mut iter = Part1Iterator { grid: Some(start) };
        let end = iter.by_ref().last().unwrap();
        let expected = GridCharWorld::from_str(EX_1_ITER).unwrap();
        assert_eq!(expected, end);
        assert_eq!(print_time(&end), 290521);
    }

    #[test]
    fn test_ex_2() {
        let grid = GridCharWorld::from_str(EX_2).unwrap();
        assert_eq!(print_time(&grid), 50104);
    }
}
