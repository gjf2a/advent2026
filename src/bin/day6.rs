use advent2026::{
    Part, advent_main, all_lines, graph::{AdjacencySets, ShortestPaths}, grid::GridWorld, multidim::Position,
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
                todo!("No part 2 yet")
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
    assert_eq!(corners.len(), 4);
    let shortest_paths = ShortestPaths::new(graph);
    let top_left = corners[0].clone();
    corners.sort_by_key(|c| shortest_paths.distance_between(&top_left, c));
    let bottom_left = corners[1].clone();
    let top_right = corners[2].clone();
    let bottom_right = corners[3].clone();
    let width = shortest_paths.distance_between(&top_left, &top_right).unwrap() + 1;
    assert_eq!(width, shortest_paths.distance_between(&bottom_left, &bottom_right).unwrap() + 1);
    let height = shortest_paths.distance_between(&top_left, &bottom_left).unwrap() + 1;
    assert_eq!(height, shortest_paths.distance_between(&bottom_left, &bottom_right).unwrap() + 1);
    let mut grid = GridWorld::new(width, height, 0);
    let top_row = shortest_paths.path_between(&top_left, &top_right);
    let bottom_row = shortest_paths.path_between(&bottom_left, &bottom_right);
    for (x, (top, bottom)) in top_row.iter().zip(bottom_row.iter()).enumerate() {
        for (y, node) in shortest_paths.path_between(top, bottom).iter().enumerate() {
            let p = Position::new([x as isize, y as isize]);
            grid.set(p, node.parse::<u64>().unwrap());
        }
    }
    grid
}

fn part1(grid: &GridWorld<u64>) -> u64 {
    grid.get(grid.width() / 2, grid.height() / 2).unwrap()
}

#[cfg(test)]
mod tests {
    use crate::{corners_from, graph_from, grid_world_from, part1};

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
        assert_eq!(part1(&grid), 6);
    }
}
