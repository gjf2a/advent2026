use std::{
    collections::{BTreeMap, BTreeSet, HashMap, VecDeque},
    iter::repeat,
};

use common_macros::b_tree_set;

use crate::search_iter::BfsIter;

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

    pub fn shortest_path(&self, n1: &str, n2: &str) -> Option<VecDeque<String>> {
        let mut search = BfsIter::new(n1.to_string(), |node| {
            self.neighbors_of(&node).map(|n| n.to_string()).collect()
        });
        search
            .by_ref()
            .find(|n| n == n2)
            .map(|f| search.path_back_from(&f))
    }

    pub fn are_connected(&self, start: &str, end: &str) -> bool {
        self.graph.get(start).map_or(false, |set| set.contains(end))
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

    pub fn connect2(&mut self, start: &str, end: &str) {
        self.connect(start, end);
        self.connect(end, start);
    }

    pub fn disconnect(&mut self, start: &str, end: &str) {
        if let Some(connections) = self.graph.get_mut(start) {
            connections.remove(end);
        }
    }

    pub fn disconnect2(&mut self, start: &str, end: &str) {
        self.disconnect(start, end);
        self.disconnect(end, start);
    }

    pub fn reversed(&self) -> Self {
        let mut result = AdjacencySets::default();
        for key in self.keys() {
            result.graph.insert(key.to_string(), BTreeSet::default());
        }
        for (start, end) in self.pairs() {
            result.connect(end, start);
        }
        result
    }

    pub fn topological_ordering(&self) -> Option<Vec<String>> {
        let mut awaiting = self.reversed();
        let mut pending = awaiting
            .keys()
            .filter(|k| awaiting.neighbors_of(k).count() == 0)
            .map(|s| s.to_string())
            .collect::<VecDeque<_>>();
        if pending.len() == 0 {
            None
        } else {
            let mut result = vec![];
            while let Some(key) = pending.pop_front() {
                let outgoing = self
                    .neighbors_of(&key)
                    .map(|s| s.to_string())
                    .collect::<Vec<_>>();
                for post in outgoing {
                    awaiting.disconnect(&post, &key);
                    if awaiting.neighbors_of(&post).count() == 0 {
                        pending.push_back(post);
                    }
                }
                result.push(key);
            }
            Some(result)
        }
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

    pub fn is_connected(&self) -> bool {
        let mut search = BfsIter::new(self.keys().next().unwrap(), |s| {
            self.neighbors_of(s).collect()
        });
        search.by_ref().last();
        search.all_depths().len() == self.len()
    }
}

pub struct ShortestPaths {
    distances: HashMap<String, HashMap<String, usize>>,
    predecessors: HashMap<String, HashMap<String, String>>,
}

impl ShortestPaths {
    pub fn new(graph: &AdjacencySets) -> Self {
        // This implementation of the Floyd-Warshall algorithm is derived from Chapter 22 of:
        // https://books.goalkicker.com/AlgorithmsBook/
        assert!(graph.is_connected());
        let mut distances = HashMap::new();
        let mut predecessors = HashMap::new();
        for n1 in graph.keys() {
            set_from_to(&mut distances, n1, n1, 0);
            set_from_to(&mut predecessors, n1, n1, n1.to_string());
            for n2 in graph.neighbors_of(n1) {
                set_from_to(&mut distances, n1, n2, 1);
                set_from_to(&mut predecessors, n1, n2, n1.to_string());
            }
        }
        for k in graph.keys() {
            for i in graph.keys() {
                for j in graph.keys() {
                    if let Some(i2k) = distances.get(i).unwrap().get(k) {
                        if let Some(k2j) = distances.get(k).unwrap().get(j) {
                            let alt_i2j = i2k + k2j;
                            if distances
                                .get(i)
                                .unwrap()
                                .get(j)
                                .map_or(true, |i2j| *i2j > alt_i2j)
                            {
                                set_from_to(&mut distances, &i, &j, alt_i2j);
                                let k_pred = predecessors.get(k).unwrap().get(j).cloned().unwrap();
                                set_from_to(&mut predecessors, &i, &j, k_pred);
                            }
                        }
                    }
                }
            }
        }
        Self {
            distances,
            predecessors,
        }
    }

    pub fn distance_between(&self, p1: &str, p2: &str) -> Option<usize> {
        self.distances.get(p1).and_then(|ds| ds.get(p2)).copied()
    }

    pub fn path_between(&self, p1: &str, p2: &str) -> VecDeque<String> {
        let mut result = VecDeque::new();
        let p1_preds = self.predecessors.get(p1).unwrap();
        result.push_front(p2.to_string());
        while &result[0] != p1 {
            result.push_front(p1_preds.get(&result[0]).cloned().unwrap())
        }
        result
    }
}

fn set_from_to<V>(map: &mut HashMap<String, HashMap<String, V>>, from: &str, to: &str, value: V) {
    match map.get_mut(from) {
        Some(to_values) => {
            to_values.insert(to.to_string(), value);
        }
        None => {
            let mut to_values = HashMap::new();
            to_values.insert(to.to_string(), value);
            map.insert(from.to_string(), to_values);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::{BTreeSet, VecDeque};

    use itertools::Itertools;

    use crate::{
        graph::{AdjacencySets, ShortestPaths},
        search_iter::BfsIter,
    };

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

    #[test]
    fn test_shortest_paths() {
        let test_input = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];
        let mut graph = AdjacencySets::default();
        for connection in test_input.iter() {
            let src_dest = connection.split('-').collect::<Vec<_>>();
            for dest in src_dest[1].split(',') {
                graph.connect2(src_dest[0], dest);
            }
        }

        let shortest_paths = ShortestPaths::new(&graph);
        let expected = vec![
            ("1", "2", vec!["1", "6", "5", "2"]),
            ("1", "3", vec!["1", "3"]),
            ("1", "4", vec!["1", "4"]),
            ("1", "5", vec!["1", "6", "5"]),
            ("1", "6", vec!["1", "6"]),
            ("1", "7", vec!["1", "6", "5", "7"]),
            ("1", "8", vec!["1", "3", "8"]),
            ("1", "9", vec!["1", "4", "9"]),
            ("2", "1", vec!["2", "5", "6", "1"]),
            ("2", "3", vec!["2", "5", "6", "1", "3"]),
            ("2", "4", vec!["2", "9", "4"]),
            ("2", "5", vec!["2", "5"]),
            ("2", "6", vec!["2", "5", "6"]),
            ("2", "7", vec!["2", "5", "7"]),
            ("2", "8", vec!["2", "5", "6", "8"]),
            ("2", "9", vec!["2", "9"]),
            ("3", "1", vec!["3", "1"]),
            ("3", "2", vec!["3", "1", "6", "5", "2"]),
            ("3", "4", vec!["3", "1", "4"]),
            ("3", "5", vec!["3", "1", "6", "5"]),
            ("3", "6", vec!["3", "1", "6"]),
            ("3", "7", vec!["3", "8", "7"]),
            ("3", "8", vec!["3", "8"]),
            ("3", "9", vec!["3", "1", "4", "9"]),
            ("4", "1", vec!["4", "1"]),
            ("4", "2", vec!["4", "9", "2"]),
            ("4", "3", vec!["4", "1", "3"]),
            ("4", "5", vec!["4", "1", "6", "5"]),
            ("4", "6", vec!["4", "1", "6"]),
            ("4", "7", vec!["4", "1", "6", "5", "7"]),
            ("4", "8", vec!["4", "1", "3", "8"]),
            ("4", "9", vec!["4", "9"]),
            ("5", "1", vec!["5", "6", "1"]),
            ("5", "2", vec!["5", "2"]),
            ("5", "3", vec!["5", "6", "1", "3"]),
            ("5", "4", vec!["5", "6", "1", "4"]),
            ("5", "6", vec!["5", "6"]),
            ("5", "7", vec!["5", "7"]),
            ("5", "8", vec!["5", "6", "8"]),
            ("5", "9", vec!["5", "2", "9"]),
            ("6", "1", vec!["6", "1"]),
            ("6", "2", vec!["6", "5", "2"]),
            ("6", "3", vec!["6", "1", "3"]),
            ("6", "4", vec!["6", "1", "4"]),
            ("6", "5", vec!["6", "5"]),
            ("6", "7", vec!["6", "5", "7"]),
            ("6", "8", vec!["6", "8"]),
            ("6", "9", vec!["6", "9"]),
            ("7", "1", vec!["7", "5", "6", "1"]),
            ("7", "2", vec!["7", "5", "2"]),
            ("7", "3", vec!["7", "8", "3"]),
            ("7", "4", vec!["7", "5", "6", "1", "4"]),
            ("7", "5", vec!["7", "5"]),
            ("7", "6", vec!["7", "5", "6"]),
            ("7", "8", vec!["7", "8"]),
            ("7", "9", vec!["7", "5", "2", "9"]),
            ("8", "1", vec!["8", "3", "1"]),
            ("8", "2", vec!["8", "6", "5", "2"]),
            ("8", "3", vec!["8", "3"]),
            ("8", "4", vec!["8", "3", "1", "4"]),
            ("8", "5", vec!["8", "6", "5"]),
            ("8", "6", vec!["8", "6"]),
            ("8", "7", vec!["8", "7"]),
            ("8", "9", vec!["8", "6", "9"]),
            ("9", "1", vec!["9", "4", "1"]),
            ("9", "2", vec!["9", "2"]),
            ("9", "3", vec!["9", "4", "1", "3"]),
            ("9", "4", vec!["9", "4"]),
            ("9", "5", vec!["9", "2", "5"]),
            ("9", "6", vec!["9", "6"]),
            ("9", "7", vec!["9", "2", "5", "7"]),
            ("9", "8", vec!["9", "6", "8"]),
        ];
        for (s, d, p) in expected.iter() {
            let p = p.iter().map(|s| s.to_string()).collect::<VecDeque<_>>();
            assert_eq!(shortest_paths.path_between(s, d), p);
        }
    }

    #[test]
    fn test_bfs_shortest_paths() {
        let test_input = ["7-8", "6-9,8", "1-4,6", "5-7,6,2", "9-2,4", "3-1", "8-3"];
        let mut graph = AdjacencySets::default();
        for connection in test_input.iter() {
            let src_dest = connection.split('-').collect::<Vec<_>>();
            for dest in src_dest[1].split(',') {
                graph.connect2(src_dest[0], dest);
            }
        }

        let expected = vec![
            ("1", "2", vec!["1", "6", "5", "2"]),
            ("1", "3", vec!["1", "3"]),
            ("1", "4", vec!["1", "4"]),
            ("1", "5", vec!["1", "6", "5"]),
            ("1", "6", vec!["1", "6"]),
            ("1", "7", vec!["1", "6", "5", "7"]),
            ("1", "8", vec!["1", "3", "8"]),
            ("1", "9", vec!["1", "4", "9"]),
            ("2", "1", vec!["2", "9", "4", "1"]),
            ("2", "3", vec!["2", "9", "4", "1", "3"]),
            ("2", "4", vec!["2", "9", "4"]),
            ("2", "5", vec!["2", "5"]),
            ("2", "6", vec!["2", "5", "6"]),
            ("2", "7", vec!["2", "5", "7"]),
            ("2", "8", vec!["2", "5", "6", "8"]),
            ("2", "9", vec!["2", "9"]),
            ("3", "1", vec!["3", "1"]),
            ("3", "2", vec!["3", "1", "6", "5", "2"]),
            ("3", "4", vec!["3", "1", "4"]),
            ("3", "5", vec!["3", "1", "6", "5"]),
            ("3", "6", vec!["3", "1", "6"]),
            ("3", "7", vec!["3", "8", "7"]),
            ("3", "8", vec!["3", "8"]),
            ("3", "9", vec!["3", "1", "4", "9"]),
            ("4", "1", vec!["4", "1"]),
            ("4", "2", vec!["4", "9", "2"]),
            ("4", "3", vec!["4", "1", "3"]),
            ("4", "5", vec!["4", "9", "2", "5"]),
            ("4", "6", vec!["4", "1", "6"]),
            ("4", "7", vec!["4", "9", "2", "5", "7"]),
            ("4", "8", vec!["4", "1", "3", "8"]),
            ("4", "9", vec!["4", "9"]),
            ("5", "1", vec!["5", "6", "1"]),
            ("5", "2", vec!["5", "2"]),
            ("5", "3", vec!["5", "6", "1", "3"]),
            ("5", "4", vec!["5", "6", "1", "4"]),
            ("5", "6", vec!["5", "6"]),
            ("5", "7", vec!["5", "7"]),
            ("5", "8", vec!["5", "6", "8"]),
            ("5", "9", vec!["5", "2", "9"]),
            ("6", "1", vec!["6", "1"]),
            ("6", "2", vec!["6", "5", "2"]),
            ("6", "3", vec!["6", "1", "3"]),
            ("6", "4", vec!["6", "1", "4"]),
            ("6", "5", vec!["6", "5"]),
            ("6", "7", vec!["6", "5", "7"]),
            ("6", "8", vec!["6", "8"]),
            ("6", "9", vec!["6", "9"]),
            ("7", "1", vec!["7", "8", "3", "1"]),
            ("7", "2", vec!["7", "5", "2"]),
            ("7", "3", vec!["7", "8", "3"]),
            ("7", "4", vec!["7", "8", "3", "1", "4"]),
            ("7", "5", vec!["7", "5"]),
            ("7", "6", vec!["7", "5", "6"]),
            ("7", "8", vec!["7", "8"]),
            ("7", "9", vec!["7", "5", "2", "9"]),
            ("8", "1", vec!["8", "3", "1"]),
            ("8", "2", vec!["8", "6", "5", "2"]),
            ("8", "3", vec!["8", "3"]),
            ("8", "4", vec!["8", "3", "1", "4"]),
            ("8", "5", vec!["8", "6", "5"]),
            ("8", "6", vec!["8", "6"]),
            ("8", "7", vec!["8", "7"]),
            ("8", "9", vec!["8", "6", "9"]),
            ("9", "1", vec!["9", "4", "1"]),
            ("9", "2", vec!["9", "2"]),
            ("9", "3", vec!["9", "4", "1", "3"]),
            ("9", "4", vec!["9", "4"]),
            ("9", "5", vec!["9", "2", "5"]),
            ("9", "6", vec!["9", "6"]),
            ("9", "7", vec!["9", "2", "5", "7"]),
            ("9", "8", vec!["9", "6", "8"]),
        ];
        for (s, d, p) in expected.iter() {
            let xp = p.iter().map(|s| s.to_string()).collect::<VecDeque<_>>();
            let path = graph.shortest_path(*d, *s).unwrap();
            assert_eq!(path, xp);
        }
    }
}
