use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use crate::{CampaignId, Dependency, DependencyError, DependencySet, QuestId};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencyGraph<T: Eq + Hash> {
    nodes: HashSet<T>,
    dependencies: DependencySet<T>,
}

impl<T: Eq + Hash> DependencyGraph<T> {
    pub fn edges(&self) -> impl Iterator<Item = &Dependency<T>> {
        self.dependencies.iter()
    }

    pub fn len(&self) -> usize {
        self.dependencies.len()
    }

    pub fn is_empty(&self) -> bool {
        self.dependencies.is_empty()
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn prerequisites_of<'a>(&'a self, dependent: &'a T) -> impl Iterator<Item = &'a T> + 'a
    where
        T: 'a,
    {
        self.dependencies.iter().filter_map(move |dependency| {
            if dependency.dependent() == dependent {
                Some(dependency.prerequisite())
            } else {
                None
            }
        })
    }

    pub fn dependents_of<'a>(&'a self, prerequisite: &'a T) -> impl Iterator<Item = &'a T> + 'a
    where
        T: 'a,
    {
        self.dependencies.iter().filter_map(move |dependency| {
            if dependency.prerequisite() == prerequisite {
                Some(dependency.dependent())
            } else {
                None
            }
        })
    }
}

impl<T: Eq + Hash> Default for DependencyGraph<T> {
    fn default() -> Self {
        Self {
            nodes: HashSet::new(),
            dependencies: DependencySet::default(),
        }
    }
}

impl<T: Eq + Hash> DependencyGraph<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, node: T) -> bool {
        self.nodes.insert(node)
    }

    pub fn has_node(&self, node: &T) -> bool {
        self.nodes.contains(node)
    }

    pub fn prerequisites_satisfied<F>(&self, node: &T, is_completed: F) -> bool
    where
        F: FnMut(&T) -> bool,
    {
        if !self.nodes.contains(node) {
            return false;
        }

        self.prerequisites_of(node).all(is_completed)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum VisitState {
    Visiting,
    Visited,
}

impl<T: Copy + Eq + Hash> DependencyGraph<T> {
    pub fn add_dependency(&mut self, dependent: T, prerequisite: T) -> Result<(), DependencyError> {
        let dependency = Dependency::new(dependent, prerequisite)?;

        if !self.nodes.contains(&dependent) {
            return Err(DependencyError::UnknownDependent);
        }

        if !self.nodes.contains(&prerequisite) {
            return Err(DependencyError::UnknownPrerequisite);
        }

        if self.has_path(prerequisite, dependent) {
            return Err(DependencyError::CircularDependency);
        }

        self.dependencies.insert(dependency)
    }

    fn adjacency_list(&self) -> HashMap<T, Vec<T>> {
        let mut adjacency: HashMap<T, Vec<T>> = HashMap::with_capacity(self.nodes.len());

        for node in &self.nodes {
            adjacency.entry(*node).or_default();
        }

        for edge in self.edges() {
            let dependent = *edge.dependent();
            let prerequisite = *edge.prerequisite();

            adjacency.entry(dependent).or_default().push(prerequisite);
        }

        adjacency
    }

    fn has_path(&self, start: T, target: T) -> bool {
        let adjacency = self.adjacency_list();
        let mut visited = HashSet::new();
        let mut pending = vec![start];

        while let Some(node) = pending.pop() {
            if node == target {
                return true;
            }

            if !visited.insert(node) {
                continue;
            }

            if let Some(prerequisites) = adjacency.get(&node) {
                pending.extend(prerequisites.iter().copied());
            }
        }

        false
    }

    pub fn has_cycle(&self) -> bool {
        let adjacency = self.adjacency_list();
        let mut states = HashMap::with_capacity(adjacency.len());

        for node in adjacency.keys().copied() {
            if Self::visit(node, &adjacency, &mut states) {
                return true;
            }
        }

        false
    }

    fn visit(node: T, adjacency: &HashMap<T, Vec<T>>, states: &mut HashMap<T, VisitState>) -> bool {
        match states.get(&node) {
            Some(VisitState::Visiting) => return true,
            Some(VisitState::Visited) => return false,
            None => {}
        }

        states.insert(node, VisitState::Visiting);

        if let Some(prerequisites) = adjacency.get(&node) {
            for prerequisite in prerequisites {
                if Self::visit(*prerequisite, adjacency, states) {
                    return true;
                }
            }
        }

        states.insert(node, VisitState::Visited);

        false
    }
}

pub type CampaignDependencyGraph = DependencyGraph<CampaignId>;
pub type QuestDependencyGraph = DependencyGraph<QuestId>;

#[cfg(test)]
mod tests {
    use super::*;

    fn quest_graph_with_nodes(nodes: &[QuestId]) -> QuestDependencyGraph {
        let mut graph = QuestDependencyGraph::default();

        for node in nodes {
            graph.add_node(*node);
        }

        graph
    }

    fn graph_with_unchecked_edges(edges: &[(QuestId, QuestId)]) -> QuestDependencyGraph {
        let mut graph = QuestDependencyGraph::default();

        for &(dependent, prerequisite) in edges {
            graph.add_node(dependent);
            graph.add_node(prerequisite);

            let dependency = Dependency::new(dependent, prerequisite).unwrap();

            graph.dependencies.insert(dependency).unwrap();
        }

        graph
    }

    #[test]
    fn graph_registers_nodes() {
        let quest = QuestId::new();
        let mut graph = QuestDependencyGraph::new();

        assert!(graph.add_node(quest));
        assert!(graph.has_node(&quest));
        assert_eq!(graph.node_count(), 1);
    }

    #[test]
    fn graph_does_not_duplicate_nodes() {
        let quest = QuestId::new();
        let mut graph = QuestDependencyGraph::new();

        assert!(graph.add_node(quest));
        assert!(!graph.add_node(quest));
        assert_eq!(graph.node_count(), 1);
    }

    #[test]
    fn graph_rejects_unknown_dependent() {
        let dependent = QuestId::new();
        let prerequisite = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[prerequisite]);

        let result = graph.add_dependency(dependent, prerequisite);

        assert_eq!(result, Err(DependencyError::UnknownDependent));
        assert_eq!(graph.len(), 0);
    }

    #[test]
    fn graph_rejects_unknown_prerequisite() {
        let dependent = QuestId::new();
        let prerequisite = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[dependent]);

        let result = graph.add_dependency(dependent, prerequisite);

        assert_eq!(result, Err(DependencyError::UnknownPrerequisite));
        assert_eq!(graph.len(), 0);
    }

    #[test]
    fn graph_tracks_multiple_prerequisites() {
        let first = QuestId::new();
        let second = QuestId::new();
        let dependent = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[first, second, dependent]);

        graph.add_dependency(dependent, first).unwrap();
        graph.add_dependency(dependent, second).unwrap();

        let prerequisites = graph
            .prerequisites_of(&dependent)
            .copied()
            .collect::<Vec<_>>();

        assert_eq!(prerequisites, vec![first, second]);
    }

    #[test]
    fn graph_tracks_dependents_of_prerequisites() {
        let prerequisite = QuestId::new();
        let first_dependent = QuestId::new();
        let second_dependent = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[prerequisite, first_dependent, second_dependent]);

        graph.add_dependency(first_dependent, prerequisite).unwrap();

        graph
            .add_dependency(second_dependent, prerequisite)
            .unwrap();

        let dependents = graph
            .dependents_of(&prerequisite)
            .copied()
            .collect::<Vec<_>>();

        assert_eq!(dependents, vec![first_dependent, second_dependent]);
    }

    #[test]
    fn graph_rejects_duplicate_edges() {
        let prerequisite = QuestId::new();
        let dependent = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[prerequisite, dependent]);

        graph.add_dependency(dependent, prerequisite).unwrap();

        let result = graph.add_dependency(dependent, prerequisite);

        assert_eq!(result, Err(DependencyError::DuplicateDependency));
        assert_eq!(graph.len(), 1);
    }

    #[test]
    fn graph_detects_direct_cycles() {
        let first = QuestId::new();
        let second = QuestId::new();

        let graph = graph_with_unchecked_edges(&[(first, second), (second, first)]);

        assert!(graph.has_cycle());
    }

    #[test]
    fn graph_detects_longer_cycles() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();

        let graph = graph_with_unchecked_edges(&[(first, second), (second, third), (third, first)]);

        assert!(graph.has_cycle());
    }

    #[test]
    fn graph_accepts_valid_chains() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[first, second, third]);

        graph.add_dependency(first, second).unwrap();
        graph.add_dependency(second, third).unwrap();

        assert!(!graph.has_cycle());
    }

    #[test]
    fn graph_accepts_branching_dependencies() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();
        let fourth = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[first, second, third, fourth]);

        graph.add_dependency(first, second).unwrap();
        graph.add_dependency(first, third).unwrap();
        graph.add_dependency(second, fourth).unwrap();
        graph.add_dependency(third, fourth).unwrap();

        assert!(!graph.has_cycle());
    }

    #[test]
    fn graph_accepts_disconnected_acyclic_components() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();
        let fourth = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[first, second, third, fourth]);

        graph.add_dependency(first, second).unwrap();
        graph.add_dependency(third, fourth).unwrap();

        assert!(!graph.has_cycle());
    }

    #[test]
    fn graph_detects_cycles_in_disconnected_components() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();
        let fourth = QuestId::new();

        let graph =
            graph_with_unchecked_edges(&[(first, second), (third, fourth), (fourth, third)]);

        assert!(graph.has_cycle());
    }

    #[test]
    fn graph_rejects_direct_circular_dependency() {
        let first = QuestId::new();
        let second = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[first, second]);

        graph.add_dependency(first, second).unwrap();

        let result = graph.add_dependency(second, first);

        assert_eq!(result, Err(DependencyError::CircularDependency));
        assert_eq!(graph.len(), 1);
        assert!(!graph.has_cycle());
    }

    #[test]
    fn graph_rejects_longer_circular_dependency() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();

        let mut graph = quest_graph_with_nodes(&[first, second, third]);

        graph.add_dependency(first, second).unwrap();
        graph.add_dependency(second, third).unwrap();

        let result = graph.add_dependency(third, first);

        assert_eq!(result, Err(DependencyError::CircularDependency));
        assert_eq!(graph.len(), 2);
        assert!(!graph.has_cycle());
    }

    #[test]
    fn campaign_graph_supports_dependencies() {
        let prerequisite = CampaignId::new();
        let dependent = CampaignId::new();

        let mut graph = CampaignDependencyGraph::new();

        graph.add_node(prerequisite);
        graph.add_node(dependent);

        graph.add_dependency(dependent, prerequisite).unwrap();

        let prerequisites = graph
            .prerequisites_of(&dependent)
            .copied()
            .collect::<Vec<_>>();

        assert_eq!(prerequisites, vec![prerequisite]);
        assert!(!graph.has_cycle());
    }

    #[test]
    fn campaign_graph_rejects_circular_dependencies() {
        let first = CampaignId::new();
        let second = CampaignId::new();

        let mut graph = CampaignDependencyGraph::new();

        graph.add_node(first);
        graph.add_node(second);

        graph.add_dependency(first, second).unwrap();

        assert_eq!(
            graph.add_dependency(second, first),
            Err(DependencyError::CircularDependency)
        );

        assert_eq!(graph.len(), 1);
    }

    #[test]
    fn node_without_prerequisites_has_satisfied_requirements() {
        let quest = QuestId::new();
        let mut graph = QuestDependencyGraph::new();

        graph.add_node(quest);

        assert!(graph.prerequisites_satisfied(&quest, |_| false));
    }

    #[test]
    fn node_with_all_prerequisites_completed_is_available() {
        let first = QuestId::new();
        let second = QuestId::new();
        let dependent = QuestId::new();

        let mut graph = QuestDependencyGraph::new();

        graph.add_node(first);
        graph.add_node(second);
        graph.add_node(dependent);

        graph.add_dependency(dependent, first).unwrap();
        graph.add_dependency(dependent, second).unwrap();

        assert!(graph.prerequisites_satisfied(&dependent, |prerequisite| {
            *prerequisite == first || *prerequisite == second
        }));
    }

    #[test]
    fn node_with_unfinished_prerequisite_is_unavailable() {
        let first = QuestId::new();
        let second = QuestId::new();
        let dependent = QuestId::new();

        let mut graph = QuestDependencyGraph::new();

        graph.add_node(first);
        graph.add_node(second);
        graph.add_node(dependent);

        graph.add_dependency(dependent, first).unwrap();
        graph.add_dependency(dependent, second).unwrap();

        assert!(
            !graph.prerequisites_satisfied(&dependent, |prerequisite| { *prerequisite == first })
        );
    }

    #[test]
    fn unregistered_node_is_not_available() {
        let quest = QuestId::new();
        let graph = QuestDependencyGraph::new();

        assert!(!graph.prerequisites_satisfied(&quest, |_| true));
    }
}
