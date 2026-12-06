use std::{
    collections::{BTreeMap, BTreeSet},
    iter::repeat,
};

use common_macros::b_tree_set;

#[derive(Debug, Clone, Eq, PartialEq, Default)]
pub struct AdjacencySets {
    graph: BTreeMap<String, BTreeSet<String>>,
    empty: BTreeSet<String>, // Always empty. Default value for neighbors_of()
}

impl AdjacencySets {
    pub fn keys(&self) -> impl Iterator<Item = &str> {
        self.graph.keys().map(|s| s.as_str())
    }

    pub fn len(&self) -> usize {
        self.graph.len()
    }

    pub fn num_edges(&self) -> usize {
        self.pairs().count()
    }

    pub fn num_symmetric_edges(&self) -> usize {
        self.pairs()
            .map(|(a, b)| if a < b { (a, b) } else { (b, a) })
            .collect::<BTreeSet<_>>()
            .len()
    }

    pub fn is_directed(&self) -> bool {
        self.num_symmetric_edges() * 2 != self.num_edges()
    }

    pub fn pairs(&self) -> impl Iterator<Item = (&str, &str)> {
        // Inspired by: https://stackoverflow.com/a/78248495/906268
        self.graph.keys().flat_map(|k| {
            repeat(k.as_str()).zip(
                self.graph
                    .get(k.as_str())
                    .unwrap()
                    .iter()
                    .map(|s| s.as_str()),
            )
        })
    }

    pub fn neighbors_of(&self, node: &str) -> impl Iterator<Item = &str> {
        self.graph
            .get(node)
            .unwrap_or(&self.empty)
            .iter()
            .map(|s| s.as_str())
    }

    pub fn are_connected(&self, start: &str, end: &str) -> bool {
        self.graph.get(start).map_or(false, |set| set.contains(end))
    }

    pub fn connect2(&mut self, start: &str, end: &str) {
        self.connect(start, end);
        self.connect(end, start);
    }

    pub fn connect(&mut self, start: &str, end: &str) {
        match self.graph.get_mut(start) {
            None => {
                self.graph
                    .insert(start.to_string(), b_tree_set! {end.to_string()});
            }
            Some(connections) => {
                connections.insert(end.to_string());
            }
        }
    }

    pub fn reversed(&self) -> Self {
        let mut result = AdjacencySets::default();
        for (start, end) in self.pairs() {
            result.connect(end, start);
        }
        result
    }

    pub fn without(&self, node_to_remove: &str) -> Self {
        let mut result = Self::default();
        for (p1, p2) in self.pairs() {
            if p1 != node_to_remove && p2 != node_to_remove {
                result.connect(p1, p2);
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use itertools::Itertools;

    use crate::{graph::AdjacencySets, search_iter::BfsIter};

    #[test]
    fn graph_test() {
        let mut graph = AdjacencySets::default();
        for (a, b) in [
            ("start", "A"),
            ("start", "b"),
            ("A", "c"),
            ("A", "b"),
            ("b", "d"),
            ("A", "end"),
            ("b", "end"),
        ] {
            graph.connect2(a, b);
        }
        assert_eq!(graph.num_edges(), 14);
        assert_eq!(graph.num_symmetric_edges(), 7);
        assert!(!graph.is_directed());

        let keys = graph.keys().collect::<Vec<_>>();
        assert_eq!(keys, vec!["A", "b", "c", "d", "end", "start"]);
        let mut searcher = BfsIter::new("start", |s| graph.neighbors_of(s).collect());
        let found = searcher.by_ref().collect_vec();
        assert_eq!(found, vec!["start", "A", "b", "c", "end", "d"]);

        let path = searcher.path_back_from(&"end");
        let path_str = format!("{:?}", path);
        assert_eq!(path_str, r#"["end", "A", "start"]"#);
    }

    #[test]
    fn test_pair_iter() {
        let mut graph = AdjacencySets::default();
        for (a, b) in [
            ("start", "A"),
            ("start", "b"),
            ("A", "c"),
            ("A", "b"),
            ("b", "d"),
            ("A", "end"),
            ("b", "end"),
        ] {
            graph.connect2(a, b);
        }
        assert!(!graph.is_directed());

        let pair_str = format!("{:?}", graph.pairs().collect_vec());
        assert_eq!(
            pair_str.as_str(),
            r#"[("A", "b"), ("A", "c"), ("A", "end"), ("A", "start"), ("b", "A"), ("b", "d"), ("b", "end"), ("b", "start"), ("c", "A"), ("d", "b"), ("end", "A"), ("end", "b"), ("start", "A"), ("start", "b")]"#
        );
    }

    #[test]
    fn test_directed_neighbors() {
        let test_input = [
            ("aaa", "you hhh"),
            ("you", "bbb ccc"),
            ("bbb", "ddd eee"),
            ("ccc", "ddd eee fff"),
            ("ddd", "ggg"),
            ("eee", "out"),
            ("fff", "out"),
            ("ggg", "out"),
            ("hhh", "ccc fff iii"),
            ("iii", "out"),
        ];
        let mut graph = AdjacencySets::default();
        for (start, ends) in test_input.iter() {
            for end in ends.split_whitespace() {
                graph.connect(start, end);
            }
        }
        assert!(graph.is_directed());

        for (start, ends) in test_input.iter() {
            for end in ends.split_whitespace() {
                assert!(graph.are_connected(start, end));
                assert!(!graph.are_connected(end, start));
            }
            let expected_neighbors: BTreeSet<&str> = ends.split_whitespace().collect();
            let actual_neighbors: BTreeSet<&str> = graph.neighbors_of(start).collect();
            assert_eq!(expected_neighbors, actual_neighbors);
        }

        let reversed = graph.reversed();
        for (start, end) in graph.pairs() {
            assert!(reversed.are_connected(end, start));
            assert!(!reversed.are_connected(start, end));
        }

        assert!(
            graph
                .neighbors_of(&"-out")
                .zip(["eee", "fff", "ggg", "iii"])
                .all(|(a, b)| a == b)
        );

        let no_eee_graph = graph.without(&"eee");
        for (start, ends) in test_input.iter() {
            for end in ends.split_whitespace() {
                let is_eee = *start == "eee" || end == "eee";
                assert!(no_eee_graph.are_connected(start, end) != is_eee);
            }
        }
    }
}
