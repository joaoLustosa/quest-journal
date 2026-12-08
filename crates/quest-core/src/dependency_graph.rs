use crate::{CampaignId, Dependency, DependencyError, DependencySet, QuestId};
use std::collections::HashMap;
use std::hash::Hash;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencyGraph<T> {
    dependencies: DependencySet<T>,
}

impl<T: Eq> DependencyGraph<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn edges(&self) -> impl Iterator<Item = &Dependency<T>> {
        self.dependencies.iter()
    }

    pub fn len(&self) -> usize {
        self.dependencies.len()
    }

    pub fn is_empty(&self) -> bool {
        self.dependencies.is_empty()
    }
}

impl<T> Default for DependencyGraph<T> {
    fn default() -> Self {
        Self {
            dependencies: DependencySet::default(),
        }
    }
}

impl<T: Eq> DependencyGraph<T> {
    pub fn add_dependency(&mut self, dependent: T, prerequisite: T) -> Result<(), DependencyError> {
        let dependency = Dependency::new(dependent, prerequisite)?;

        self.dependencies.insert(dependency)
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

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum VisitState {
    Visiting,
    Visited,
}

impl<T: Copy + Eq + Hash> DependencyGraph<T> {
    pub fn has_cycle(&self) -> bool {
        let mut adjacency: HashMap<T, Vec<T>> = HashMap::new();

        for edge in self.edges() {
            let dependent = *edge.dependent();
            let prerequisite = *edge.prerequisite();

            adjacency.entry(dependent).or_default().push(prerequisite);

            adjacency.entry(prerequisite).or_default();
        }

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

    #[test]
    fn graph_tracks_multiple_prerequisites() {
        let first = QuestId::new();
        let second = QuestId::new();
        let dependent = QuestId::new();

        let mut graph = QuestDependencyGraph::new();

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

        let mut graph = QuestDependencyGraph::new();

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

        let mut graph = QuestDependencyGraph::new();

        graph.add_dependency(dependent, prerequisite).unwrap();

        let result = graph.add_dependency(dependent, prerequisite);

        assert_eq!(result, Err(DependencyError::DuplicateDependency));

        assert_eq!(graph.len(), 1);
    }

    #[test]
    fn graph_detects_direct_cycles() {
        let first = QuestId::new();
        let second = QuestId::new();

        let mut graph = QuestDependencyGraph::new();

        graph.add_dependency(first, second).unwrap();
        graph.add_dependency(second, first).unwrap();

        assert!(graph.has_cycle());
    }

    #[test]
    fn graph_detects_longer_cycles() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();

        let mut graph = QuestDependencyGraph::new();

        graph.add_dependency(first, second).unwrap();
        graph.add_dependency(second, third).unwrap();
        graph.add_dependency(third, first).unwrap();

        assert!(graph.has_cycle());
    }

    #[test]
    fn graph_accepts_valid_chains() {
        let first = QuestId::new();
        let second = QuestId::new();
        let third = QuestId::new();

        let mut graph = QuestDependencyGraph::new();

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

        let mut graph = QuestDependencyGraph::new();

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

        let mut graph = QuestDependencyGraph::new();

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

        let mut graph = QuestDependencyGraph::new();

        graph.add_dependency(first, second).unwrap();
        graph.add_dependency(third, fourth).unwrap();
        graph.add_dependency(fourth, third).unwrap();

        assert!(graph.has_cycle());
    }
}
