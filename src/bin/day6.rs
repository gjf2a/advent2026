use advent2026::{
    Part, advent_main, all_lines, graph::AdjacencySets, grid::GridWorld, multidim::Position, search_iter::BfsIter,
};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let graph = graph_from(all_lines(filename)?);
        let grid = grid_world_from(&graph);
        match part {
            Part::One => {
                println!("{}", part1(&grid));
            }
            Part::Two => {
                println!("{}", part2(&grid, Position::new([47,30]), Position::new([29,59]), Position::new([56,35]), 2026));
            }
        }
        Ok(())
    })
}

fn graph_from<I: Iterator<Item = String>>(iter: I) -> AdjacencySets {
    let mut result = AdjacencySets::default();
    for line in iter {
        let src_dest = line.split('-').collect::<Vec<_>>();
        assert_eq!(src_dest.len(), 2);
        let dests = src_dest[1].split(',').collect::<Vec<_>>();
        for d in dests {
            result.connect2(src_dest[0], d);
        }
    }
    result
}

fn corners_from(graph: &AdjacencySets) -> Vec<String> {
    graph
        .keys()
        .filter(|n| graph.neighbors_of(*n).count() == 2)
        .map(|n| n.to_string())
        .collect()
}

fn grid_world_from(graph: &AdjacencySets) -> GridWorld<u64> {
    let mut corners = corners_from(graph);
    let mut search = BfsIter::new(corners[0].clone(), |node| {
        graph.neighbors_of(node).map(|s| s.to_string()).collect()
    });
    search.by_ref().last();
    let depths = search.all_depths();
    corners.sort_by_key(|k| depths.get(k));
    let bottom_right = corners[1].clone();
    let top_left = corners[2].clone();
    let bottom_left = corners[3].clone();
    let width = depths.get(&top_left).unwrap() + 1;
    let height = depths.get(&bottom_right).unwrap() + 1;
    let top_row = search.path_back_from(&top_left);
    let bottom_row = graph.shortest_path(&bottom_left, &bottom_right).unwrap();
    let mut grid = GridWorld::new(width, height, 0);
    for (x, (top, bottom)) in top_row.iter().zip(bottom_row.iter()).enumerate() {
        for (y, node) in graph.shortest_path(bottom, top).unwrap().iter().enumerate() {
            let p = Position::new([x as isize, y as isize]);
            grid.set(p, node.parse::<u64>().unwrap());
        }
    }
    grid
}

fn part1(grid: &GridWorld<u64>) -> u64 {
    grid.get(grid.width() / 2, grid.height() / 2).unwrap()
}

fn part2(grid: &GridWorld<u64>, p1: Position, p2: Position, p3: Position, target: u64) -> Position {
    let transforms = Transform::find_transforms_from(grid, p1, p2, p3);
    let target_position = grid.any_position_for(target);
    Transform::apply_all(target_position, transforms.iter())
}

enum Transform {
    ReflectX(isize),
    ReflectY(isize),
    TranslateX(isize),
    TranslateY(isize),
}

impl Transform {
    fn apply(&self, p: Position) -> Position {
        let (x, y) = match self {
            Transform::ReflectX(width) => (*width - p[0], p[1]),
            Transform::ReflectY(height) => (p[0], *height - p[1]),
            Transform::TranslateX(offset) => (*offset + p[0], p[1]),
            Transform::TranslateY(offset) => (p[0], *offset + p[1]),
        };
        Position::new([x, y])
    }

    fn apply_all<'a, I: Iterator<Item=&'a Self>>(p: Position, iter: I) -> Position {
        iter.fold(p, |p, t| t.apply(p))
    }

    fn find_transforms_from(grid: &GridWorld<u64>, p1: Position, p2: Position, p3: Position) -> Vec<Self> {
        let g1 = grid.any_position_for(1);
        let g2 = grid.any_position_for(2);
        let g3 = grid.any_position_for(3);
        assert_eq!(g1.manhattan_distance(&g2), p1.manhattan_distance(&p2));
        assert_eq!(g2.manhattan_distance(&g3), p2.manhattan_distance(&p3));
        assert_eq!(g3.manhattan_distance(&g1), p3.manhattan_distance(&p1));
        todo!();
    }
}

#[cfg(test)]
mod tests {
    use advent2026::multidim::Position;

use crate::{corners_from, graph_from, grid_world_from, part1, part2};

    const EXAMPLE_1: [&'static str; 7] =
        ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];

    #[test]
    fn test_corners() {
        let graph = graph_from(EXAMPLE_1.iter().map(|s| s.to_string()));
        let corners = corners_from(&graph);
        let expected = [2, 3, 4, 7]
            .iter()
            .map(|n| format!("{n}"))
            .collect::<Vec<_>>();
        assert_eq!(corners, expected);
    }

    #[test]
    fn test_part_1() {
        let graph = graph_from(EXAMPLE_1.iter().map(|s| s.to_string()));
        let grid = grid_world_from(&graph);
        println!("{grid:?}");
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 3);
        assert_eq!(part1(&grid), 6);
    }

    #[test]
    fn test_part_2() {
        let graph = graph_from(EXAMPLE_1.iter().map(|s| s.to_string()));
        let grid = grid_world_from(&graph);
        let part2 = part2(&grid, Position::new([11,20]), Position::new([10,22]), Position::new([12,20]), 7);
        assert_eq!(part2, Position::new([12,22]));
    }
}
