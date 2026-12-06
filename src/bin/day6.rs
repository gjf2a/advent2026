use std::collections::{BTreeSet, HashSet};

use advent2026::{
    Part, advent_main, all_lines, graph::AdjacencySets, grid::GridWorld, multidim::Position, pt, search_iter::BfsIter,
};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        let graph = graph_from(all_lines(filename)?);
        let grid = grid_world_from(&graph);
        if true {
            let mut all_nums = BTreeSet::new();
            let mut all_src = BTreeSet::new();
            let mut all_dest = BTreeSet::new();
            for line in all_lines(filename)? {
                let a = line.split('-').collect::<Vec<_>>();
                let b = a[1].split(',').collect::<Vec<_>>();
                all_nums.insert(a[0].parse::<u64>()?);
                all_src.insert(a[0].parse::<u64>()?);
                for s in b {
                    all_nums.insert(s.parse::<u64>()?);
                    all_dest.insert(s.parse::<u64>()?);
                }
            }
            let first10 = all_nums.iter().take(10).collect::<Vec<_>>();
            println!("First 10 raw: {first10:?}");
            let first10src = all_src.iter().take(10).collect::<Vec<_>>();
            println!("First 10 src: {first10src:?}");
            let first10dest = all_dest.iter().take(10).collect::<Vec<_>>();
            println!("First 10 dest: {first10dest:?}");
        }
        match part {
            Part::One => {
                println!("{}", part1(&grid));
            }
            Part::Two => {
                let values = grid.position_value_iter().map(|(_, v)| v).collect::<BTreeSet<_>>();
                let first10 = values.iter().take(10).collect::<Vec<_>>();
                println!("first 10 values: {first10:?}");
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
    // New algorithm
    // * Find corners
    // * Run BFS from the first corner until it finds any one of the others.
    // * Seed the grid with the path back; call it the top row
    // * For cell in each remaining row
    //.  * Look upwards to the cell above
    //.  * Fill the current cell with the only neighbor of the above cell not already in the grid
    // * To aid in the above, create a set of all nodes that are in the grid
    let mut corners = corners_from(graph);
    let mut search = BfsIter::new(corners[0].clone(), |node| {
        graph.neighbors_of(node).map(|s| s.to_string()).collect()
    });
    search.by_ref().last();
    let depths = search.all_depths();
    corners.sort_by_key(|k| depths.get(k));
    let bottom_right = corners[1].clone();
    let top_left = corners[2].clone();
    let width = depths.get(&top_left).unwrap() + 1;
    let height = depths.get(&bottom_right).unwrap() + 1;
    let mut grid = GridWorld::new(width, height, 0);
    let mut in_grid = HashSet::new();
    for (x, cell) in search.path_back_from(&top_left).iter().enumerate() {
        let value = cell.parse::<u64>().unwrap();
        grid.set(pt!(x as isize, 0), value);
        in_grid.insert(value);
    }    

    for y in 1..height {
        for x in 0..width {
            let up = pt!(x as isize, (y - 1) as isize);
            let up_node = format!("{}", grid.value(up).unwrap());
            let value = graph.neighbors_of(&up_node).map(|n| n.parse::<u64>().unwrap()).find(|n| !in_grid.contains(n)).unwrap();
            grid.set(pt!(x as isize, y as isize), value);
            in_grid.insert(value);
        }
    }

    grid
}

fn part1(grid: &GridWorld<u64>) -> u64 {
    grid.get(grid.width() / 2, grid.height() / 2).unwrap()
}

fn part2(grid: &GridWorld<u64>, p1: Position, p2: Position, p3: Position, target: u64) -> Position {
    let opt1 = options_for(grid, 1, p1, target);
    let opt2 = options_for(grid, 2, p2, target);
    let opt3 = options_for(grid, 3, p3, target);
    opt3.intersection(&opt1.intersection(&opt2).copied().collect::<HashSet<_>>()).next().copied().unwrap()
}

fn options_for(grid: &GridWorld<u64>, v: u64, p: Position, target: u64) -> HashSet<Position> {
    let g = grid.any_position_for(v);
    let t = grid.any_position_for(target);
    let g2t = g - t;
    [[g2t[0], g2t[1]], [-g2t[0], g2t[1]], [g2t[0], -g2t[1]], [-g2t[0], -g2t[1]]].iter().map(|offset| p + Position::new(*offset)).collect()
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
