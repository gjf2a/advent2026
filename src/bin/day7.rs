use std::{
    collections::{BTreeSet, HashMap},
    str::FromStr,
};

use advent2026::{
    Part, advent_main, all_lines, graph::AdjacencySets, multidim::Position, search_iter::BfsIter,
};

fn main() -> anyhow::Result<()> {
    advent_main(|filename, part, _| {
        match part {
            Part::One => {
                let part1 = dig(all_lines(filename)?).unwrap();
                println!("{:?}", part1.get("SHOVEL"));
            }
            Part::Two => {
                let points = dig(all_lines(filename)?).unwrap();
                let (constraint_graph, name2constraint) =
                    build_constraint_graph(all_lines(filename)?);
                let num_missing_dependencies = name2constraint
                    .iter()
                    .filter(|(_, c)| match c {
                        Constraint::Between(_, _, _) => true,
                        _ => false,
                    })
                    .map(|(n, c)| {
                        (
                            n.clone(),
                            c.depends_on().len()
                                - c.depends_on()
                                    .iter()
                                    .filter(|s| points.contains_key(*s))
                                    .count(),
                        )
                    })
                    .collect::<HashMap<_, _>>();
                for (k, n) in num_missing_dependencies.iter().filter(|(_, n)| **n == 1) {
                    println!("{k}: {n}");
                }

                let partially_ready = name2constraint
                    .iter()
                    .filter_map(|(_, c)| match c {
                        Constraint::Between(goal, a, b) => {
                            let ap = points.get(a);
                            let bp = points.get(b);
                            if ap.is_some() && bp.is_none() {
                                Some((
                                    goal.clone(),
                                    format!("{a}:\t{}", ap.unwrap()),
                                    format!("{b} unknown"),
                                ))
                            } else if ap.is_none() && bp.is_some() {
                                Some((
                                    goal.clone(),
                                    format!("{b}:\t{}", bp.unwrap()),
                                    format!("{a} unknown"),
                                ))
                            } else {
                                None
                            }
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>();
                for (target, known, unknown) in partially_ready {
                    let helped_by_another = num_missing_dependencies
                        .get(&unknown)
                        .map_or(false, |v| *v == 1);
                    println!(
                        "{target}\t{known}\t{unknown};\thelped_by_another: {helped_by_another};\tunknown; {:?}",
                        num_missing_dependencies.get(&unknown)
                    );
                }

                if false {
                    let preconds = constraint_graph.reversed();
                    let mut x_needs = BTreeSet::new();
                    let mut searcher = BfsIter::new(format!("X"), |s| {
                        x_needs.insert(s.clone());
                        preconds
                            .neighbors_of(&s)
                            .chain(constraint_graph.neighbors_of(&s))
                            .map(|s| s.to_string())
                            .collect()
                    });
                    searcher.by_ref().last();
                    println!("X needs: {x_needs:?}");
                    let needs_met = x_needs
                        .iter()
                        .filter(|s| points.contains_key(*s))
                        .collect::<Vec<_>>();
                    println!("needs with points: {needs_met:?}");
                    //println!("{part2}");
                }
            }
        }
        Ok(())
    })
}

fn build_constraint_graph<I: Iterator<Item = String>>(
    iter: I,
) -> (AdjacencySets, HashMap<String, Constraint>) {
    let mut name2constraint = HashMap::new();
    let mut constraint_graph = AdjacencySets::default();
    for constraint in iter
        .map(|s| s.parse::<Constraint>())
        .filter(|s| s.is_ok())
        .map(|s| s.unwrap())
    {
        for precond in constraint.depends_on() {
            constraint_graph.connect(&precond, &constraint.assignee());
        }
        name2constraint.insert(constraint.assignee(), constraint);
    }
    (constraint_graph, name2constraint)
}

fn dig<I: Iterator<Item = String>>(iter: I) -> Option<HashMap<String, Position>> {
    let (constraint_graph, name2constraint) = build_constraint_graph(iter);
    constraint_graph.topological_ordering().map(|ordering| {
        let mut points = HashMap::new();
        for key in ordering {
            if let Some(constraint) = name2constraint.get(&key) {
                if let Err(_) = constraint.add_to(&mut points) {}
            }
        }
        points
    })
}

#[derive(Clone, Eq, PartialEq, Debug, Hash)]
enum Constraint {
    At(String, Position),
    Offset(String, Position, String),
    Between(String, String, String),
}

impl FromStr for Constraint {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.contains("is at") {
            let parts = s.split(" is at ").collect::<Vec<_>>();
            Ok(Self::At(parts[0].to_string(), parts[1].parse()?))
        } else if s.contains("is between") {
            let parts = s
                .split(" is between ")
                .flat_map(|s| s.split(" and "))
                .collect::<Vec<_>>();
            Ok(Self::Between(
                parts[0].to_string(),
                parts[1].to_string(),
                parts[2].to_string(),
            ))
        } else if s.contains("is") && s.contains("from") {
            let parts = s
                .split(" is ")
                .flat_map(|s| s.split(" from "))
                .collect::<Vec<_>>();
            Ok(Self::Offset(
                parts[0].to_string(),
                parts[1].parse()?,
                parts[2].to_string(),
            ))
        } else {
            anyhow::bail!("Unrecognized constraint: {s}")
        }
    }
}

impl Constraint {
    fn add_to(&self, points: &mut HashMap<String, Position>) -> anyhow::Result<()> {
        match self {
            Constraint::At(name, point) => {
                points.insert(name.clone(), *point);
                Ok(())
            }
            Constraint::Offset(name, point, src) => {
                let src = *points.get(src).ok_or(anyhow::anyhow!("Not there"))?;
                points.insert(name.clone(), src + *point);
                Ok(())
            }
            Constraint::Between(name, a, b) => {
                let a = points.get(a).ok_or(anyhow::anyhow!("Not there"))?;
                let b = points.get(b).ok_or(anyhow::anyhow!("Not there"))?;
                points.insert(name.clone(), (*a + *b) / 2);
                Ok(())
            }
        }
    }

    fn assignee(&self) -> String {
        match self {
            Constraint::At(s, _) => s.clone(),
            Constraint::Offset(s, _, _) => s.clone(),
            Constraint::Between(s, _, _) => s.clone(),
        }
    }

    fn depends_on(&self) -> Vec<String> {
        match self {
            Constraint::At(_, _) => vec![],
            Constraint::Offset(_, _, src) => vec![src.clone()],
            Constraint::Between(_, a, b) => vec![a.clone(), b.clone()],
        }
    }
}

#[cfg(test)]
mod tests {
    use advent2026::{multidim::Position, pt};

    use crate::dig;

    const EXAMPLE_1: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    #[test]
    fn test_part_1() {
        let shovel = dig(EXAMPLE_1.lines().map(|s| s.to_string())).unwrap();
        assert_eq!(shovel.get("SHOVEL").copied(), Some(pt!(10185, 13797)));
    }
}
