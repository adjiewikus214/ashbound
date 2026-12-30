//! Passive tree allocation: points, reachability from a class start, and the
//! stats a build gives.

use crate::data::{self, NodeKind};
use crate::model::*;
use serde::{Deserialize, Serialize};
use std::collections::HashSet;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreeBuild {
    pub class: Class,
    pub points: Vec<String>,
}

impl TreeBuild {
    pub fn new(class: Class, points: Vec<String>) -> Self {
        Self { class, points }
    }

    pub fn allocated(&self) -> usize {
        self.points.len()
    }

    /// Every node reachable from the class start, following neighbours.
    fn reachable_from_start(class: Class) -> HashSet<&'static str> {
        let mut seen: HashSet<&'static str> = HashSet::new();
        let Some(start) = data::NODES
            .iter()
            .find(|n| n.node_kind == NodeKind::Normal && n.class_start == Some(class))
        else {
            return seen;
        };
        let mut queue: Vec<&str> = vec![start.id];
        seen.insert(start.id);
        while let Some(nid) = queue.pop() {
            if let Some(node) = data::node_by_id(nid) {
                for nb in node.neighbours {
                    if Self::belongs_to_class(nb, class) && seen.insert(nb) {
                        queue.push(nb);
                    }
                }
            }
        }
        seen
    }

    /// Reachability: from the class start, every allocated node must be
    /// reachable by following neighbours. Nodes may be connected by any path.
    pub fn is_reachable(&self) -> bool {
        let seen = Self::reachable_from_start(self.class);
        !seen.is_empty() && self.points.iter().all(|n| seen.contains(n.as_str()))
    }

    /// A node belongs to a class when it is in that class's tree, is one of
    /// its keystones, or is in one of its subclasses. The class start node is
    /// not included: it is the origin and holds no point.
    pub fn belongs_to_class(id: &str, class: Class) -> bool {
        let Some(n) = data::node_by_id(id) else {
            return false;
        };
        match n.node_kind {
            NodeKind::Normal => id.starts_with(class_prefix(class)),
            NodeKind::Keystone => id.starts_with(&format!("key_{}_", class_prefix(class))),
            NodeKind::Ascendancy => {
                // "asc_<subclass>_hub" or "asc_<subclass>_<n>" -> subclass id
                let subclass = id
                    .strip_prefix("asc_")
                    .and_then(|s| s.strip_suffix("_hub").or_else(|| s.rsplit_once('_').map(|(b, _)| b)))
                    .unwrap_or("");
                SUBCLASSES
                    .iter()
                    .any(|(sid, cname)| *sid == subclass && *cname == class_name(class))
            }
        }
    }

    /// Every allocated node exists, is in the class's tree, and is reachable
    /// from the class start.
    pub fn is_valid(&self) -> bool {
        self.points
            .iter()
            .all(|id| Self::belongs_to_class(id, self.class))
            && self.is_reachable()
    }

    /// True when `id` could be allocated now: it is in the class tree, is not
    /// already allocated, and touches the class start or an allocated node.
    pub fn can_allocate(&self, id: &str) -> bool {
        if self.points.iter().any(|p| p == id) || !Self::belongs_to_class(id, self.class) {
            return false;
        }
        let Some(node) = data::node_by_id(id) else {
            return false;
        };
        if node.class_start.is_some() {
            return false;
        }
        let start = data::NODES
            .iter()
            .find(|n| n.node_kind == NodeKind::Normal && n.class_start == Some(self.class))
            .map(|n| n.id)
            .unwrap_or("");
        node.neighbours.contains(&start)
            || self
                .points
                .iter()
                .any(|p| node.neighbours.contains(&p.as_str()))
    }

    /// Add one node to the build if it can be allocated now.
    pub fn try_allocate(&mut self, id: &str) -> bool {
        if !self.can_allocate(id) {
            return false;
        }
        self.points.push(id.to_string());
        true
    }

    /// Sum of stats over all allocated nodes.
    pub fn stats(&self) -> Stats {
        let mut s = Stats::ZERO;
        for id in &self.points {
            if let Some(n) = data::node_by_id(id) {
                s.add(&n.stats);
            }
        }
        s
    }

    /// A simple greedy build for each class: a breadth-first walk from the
    /// class start that takes the next free node in graph order. This is only
    /// a test baseline, not the player build.
    pub fn greedy(class: Class, points: u32) -> Self {
        let start = data::NODES
            .iter()
            .find(|n| n.node_kind == NodeKind::Normal && n.class_start == Some(class))
            .unwrap();
        let mut ids: Vec<String> = Vec::new();
        let mut seen: HashSet<&'static str> = HashSet::new();
        seen.insert(start.id);
        let mut queue = std::collections::VecDeque::from([start.id]);
        while ids.len() < points as usize {
            let Some(cur) = queue.pop_front() else { break };
            let Some(node) = data::node_by_id(cur) else { continue };
            for nb in node.neighbours {
                if ids.len() >= points as usize {
                    break;
                }
                // Only normal tree nodes: no keystones and no subclass wheels,
                // same as the old baseline.
                let normal = data::node_by_id(nb)
                    .map(|n| n.node_kind == NodeKind::Normal && n.class_start.is_none())
                    .unwrap_or(false);
                if seen.insert(nb) && normal && Self::belongs_to_class(nb, class) {
                    ids.push(nb.to_string());
                    queue.push_back(nb);
                }
            }
        }
        Self::new(class, ids)
    }

    /// Nodes allocated but not reachable from the class start.
    pub fn unreachable(&self) -> Vec<String> {
        let seen = Self::reachable_from_start(self.class);
        let mut out: Vec<String> = self
            .points
            .iter()
            .filter(|id| !seen.contains(id.as_str()))
            .cloned()
            .collect();
        out.sort();
        out.dedup();
        out
    }

    /// A valid build that spends exactly `points` on the class, used by the
    /// simulator and the design doc test.
    pub fn valid_build(class: Class, points: u32) -> Self {
        let mut build = Self::greedy(class, points);
        if !build.is_valid() {
            // Fall back to a breadth-first walk from the start that keeps
            // only nodes of this class's tree.
            let start = data::NODES
                .iter()
                .find(|n| n.node_kind == NodeKind::Normal && n.class_start == Some(class))
                .unwrap();
            let mut ids = vec![start.id.to_string()];
            let mut queue = std::collections::VecDeque::from([start.id]);
            while ids.len() < points as usize {
                let Some(cur) = queue.pop_front() else { break };
                let Some(node) = data::node_by_id(cur) else { continue };
                for nb in node.neighbours {
                    if ids.len() >= points as usize {
                        break;
                    }
                    if !ids.iter().any(|id| id == nb) && Self::belongs_to_class(nb, class) {
                        ids.push(nb.to_string());
                        queue.push_back(nb);
                    }
                }
            }
            build = Self::new(class, ids);
        }
        build
    }
}

fn class_prefix(c: Class) -> &'static str {
    match c {
        Class::Ironbound => "iro",
        Class::Shade => "sha",
        Class::Emberwright => "emb",
    }
}

fn class_name(c: Class) -> &'static str {
    match c {
        Class::Ironbound => "Ironbound",
        Class::Shade => "Shade",
        Class::Emberwright => "Emberwright",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tree_has_two_hundred_nineteen_nodes() {
        assert_eq!(data::NODES.len(), 219);
    }

    #[test]
    fn every_neighbour_link_is_symmetric_and_every_node_has_a_position() {
        for n in data::NODES {
            assert!(n.x != 0.0 || n.y != 0.0, "node {} has no position", n.id);
            assert_eq!(n.neighbours.len(), n.neighbours.iter().collect::<HashSet<_>>().len(), "node {} has a duplicate neighbour", n.id);
            for nb in n.neighbours {
                let other = data::node_by_id(nb).unwrap_or_else(|| panic!("node {} links to missing {}", n.id, nb));
                assert!(other.neighbours.contains(&n.id), "link {} -> {} is one way", n.id, nb);
            }
        }
    }

    #[test]
    fn keystones_are_six() {
        let k: Vec<_> = data::NODES.iter().filter(|n| n.node_kind == NodeKind::Keystone).collect();
        assert_eq!(k.len(), 6);
    }

    #[test]
    fn ascendancy_nodes_are_six_wheels_of_six_plus_hubs() {
        // 6 wheels x (1 hub + 6 nodes).
        let a: Vec<_> = data::NODES.iter().filter(|n| n.node_kind == NodeKind::Ascendancy).collect();
        assert_eq!(a.len(), 42);
    }

    #[test]
    fn wheel_hub_belongs_to_its_class_and_opens_from_the_start() {
        for (sub, cname) in SUBCLASSES {
            let class = match cname {
                "Ironbound" => Class::Ironbound,
                "Shade" => Class::Shade,
                _ => Class::Emberwright,
            };
            let hub = format!("asc_{sub}_hub");
            assert!(TreeBuild::belongs_to_class(&hub, class), "{hub} missing from {cname}");
            for other in Class::ALL {
                if other != class {
                    assert!(!TreeBuild::belongs_to_class(&hub, other), "{hub} must not be in {other:?}");
                }
            }
            let b = TreeBuild::new(class, Vec::new());
            assert!(b.can_allocate(&hub), "{hub} must open from the start");
            assert!(b.can_allocate(&format!("asc_{sub}_0")) == false);
        }
    }

    #[test]
    fn start_nodes_are_not_allocatable() {
        for c in Class::ALL {
            let b = TreeBuild::new(c, Vec::new());
            let start = data::NODES
                .iter()
                .find(|n| n.class_start == Some(c))
                .unwrap();
            assert!(!b.can_allocate(start.id));
            assert!(b.can_allocate("iro2_0_0") == (c == Class::Ironbound));
        }
    }

    #[test]
    fn greedy_build_is_reachable_and_valid() {
        for c in Class::ALL {
            let b = TreeBuild::greedy(c, 30);
            assert!(b.is_valid(), "greedy {:?} invalid", c);
        }
    }

    #[test]
    fn valid_build_accepts_thirty_points() {
        for c in Class::ALL {
            let b = TreeBuild::valid_build(c, 30);
            assert!(b.is_valid(), "valid_build {:?} invalid", c);
            assert_eq!(b.allocated(), 30);
        }
    }

    #[test]
    fn stats_of_valid_build_are_non_negative() {
        for c in Class::ALL {
            let b = TreeBuild::valid_build(c, 20);
            let s = b.stats();
            assert!(s.flat_life > 0.0);
            assert!(s.inc_damage > 0.0);
        }
    }

    #[test]
    fn try_allocate_walks_outward_from_the_start() {
        let mut b = TreeBuild::new(Class::Ironbound, Vec::new());
        assert!(b.try_allocate("iro2_0_0"));
        assert!(!b.try_allocate("iro2_0_0")); // already taken
        assert!(!b.try_allocate("iro0_0_0")); // not touching yet
        assert!(b.try_allocate("iro2_0_1")); // next on the ring
        assert!(b.try_allocate("iro2_0_2")); // end of the wedge ring
        assert!(b.try_allocate("irow2_hub")); // the cluster hub opens from the ring end
        assert!(b.try_allocate("irow2_leaf1")); // a leaf opens from the hub
        assert!(b.is_valid());
    }

    #[test]
    fn disconnected_points_are_invalid() {
        let bogus = TreeBuild::new(Class::Ironbound, vec!["not_a_node".to_string()]);
        assert!(!bogus.is_valid());
        // A real node that is not part of the Shade tree.
        let other = TreeBuild::new(Class::Shade, vec!["iro2_0_0".to_string()]);
        assert!(!other.is_valid());
        // A node that exists nowhere: no start can reach it.
        let unconn = TreeBuild::new(Class::Shade, vec!["nosuch_9".to_string()]);
        assert!(!unconn.is_valid());
        assert_eq!(unconn.unreachable(), vec!["nosuch_9".to_string()]);
    }
}
