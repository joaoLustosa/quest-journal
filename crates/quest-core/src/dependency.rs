use std::error::Error;
use std::fmt;

use crate::{CampaignId, QuestId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyError {
    SelfDependency,
    DuplicateDependency,
    CircularDependency,
    UnknownDependent,
    UnknownPrerequisite,
}

impl fmt::Display for DependencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SelfDependency => {
                write!(f, "An entity cannot depend on itself.")
            }
            Self::DuplicateDependency => {
                write!(f, "This dependency already exists.")
            }
            Self::CircularDependency => {
                write!(f, "This dependency would create a cycle.")
            }
            Self::UnknownDependent => {
                write!(f, "The dependent entity does not exist.")
            }
            Self::UnknownPrerequisite => {
                write!(f, "The prerequisite entity does not exist.")
            }
        }
    }
}

impl Error for DependencyError {}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Dependency<T> {
    dependent: T,
    prerequisite: T,
}

impl<T: Eq> Dependency<T> {
    pub fn new(dependent: T, prerequisite: T) -> Result<Self, DependencyError> {
        if dependent == prerequisite {
            return Err(DependencyError::SelfDependency);
        }

        Ok(Self {
            dependent,
            prerequisite,
        })
    }
}

impl<T> Dependency<T> {
    pub const fn dependent(&self) -> &T {
        &self.dependent
    }

    pub const fn prerequisite(&self) -> &T {
        &self.prerequisite
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DependencySet<T> {
    dependencies: Vec<Dependency<T>>,
}

impl<T> DependencySet<T> {
    pub fn new() -> Self {
        Self {
            dependencies: Vec::new(),
        }
    }
}

impl<T> Default for DependencySet<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Eq> DependencySet<T> {
    pub fn insert(&mut self, dependency: Dependency<T>) -> Result<(), DependencyError> {
        if self.dependencies.contains(&dependency) {
            return Err(DependencyError::DuplicateDependency);
        }

        self.dependencies.push(dependency);

        Ok(())
    }

    pub fn iter(&self) -> impl Iterator<Item = &Dependency<T>> {
        self.dependencies.iter()
    }

    pub fn len(&self) -> usize {
        self.dependencies.len()
    }

    pub fn is_empty(&self) -> bool {
        self.dependencies.is_empty()
    }
}

pub type CampaignDependency = Dependency<CampaignId>;
pub type QuestDependency = Dependency<QuestId>;
pub type CampaignDependencies = DependencySet<CampaignId>;
pub type QuestDependencies = DependencySet<QuestId>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn campaign_dependency_preserves_direction() {
        let prerequisite = CampaignId::new();
        let dependent = CampaignId::new();

        let dependency = CampaignDependency::new(dependent, prerequisite).unwrap();

        assert_eq!(*dependency.dependent(), dependent);
        assert_eq!(*dependency.prerequisite(), prerequisite);
    }

    #[test]
    fn quest_dependency_preserves_direction() {
        let prerequisite = QuestId::new();
        let dependent = QuestId::new();

        let dependency = QuestDependency::new(dependent, prerequisite).unwrap();

        assert_eq!(*dependency.dependent(), dependent);
        assert_eq!(*dependency.prerequisite(), prerequisite);
    }

    #[test]
    fn campaign_cannot_depend_on_itself() {
        let campaign = CampaignId::new();

        let result = CampaignDependency::new(campaign, campaign);

        assert_eq!(result, Err(DependencyError::SelfDependency));
    }

    #[test]
    fn quest_cannot_depend_on_itself() {
        let quest = QuestId::new();

        let result = QuestDependency::new(quest, quest);

        assert_eq!(result, Err(DependencyError::SelfDependency));
    }

    #[test]
    fn dependency_set_rejects_duplicates() {
        let prerequisite = QuestId::new();
        let dependent = QuestId::new();

        let dependency = QuestDependency::new(dependent, prerequisite).unwrap();

        let mut dependencies = QuestDependencies::new();

        assert!(dependencies.insert(dependency).is_ok());

        assert_eq!(
            dependencies.insert(dependency),
            Err(DependencyError::DuplicateDependency)
        );

        assert_eq!(dependencies.len(), 1);
    }

    #[test]
    fn dependency_set_supports_multiple_prerequisites() {
        let first_prerequisite = QuestId::new();
        let second_prerequisite = QuestId::new();
        let dependent = QuestId::new();

        let mut dependencies = QuestDependencies::new();

        dependencies
            .insert(QuestDependency::new(dependent, first_prerequisite).unwrap())
            .unwrap();

        dependencies
            .insert(QuestDependency::new(dependent, second_prerequisite).unwrap())
            .unwrap();

        assert_eq!(dependencies.len(), 2);
    }

    #[test]
    fn dependency_set_starts_empty() {
        let dependencies = QuestDependencies::new();

        assert!(dependencies.is_empty());
        assert_eq!(dependencies.len(), 0);
    }

    #[test]
    fn circular_dependency_error_has_message() {
        assert_eq!(
            DependencyError::CircularDependency.to_string(),
            "This dependency would create a cycle."
        );
    }

    #[test]
    fn unknown_dependent_error_has_message() {
        assert_eq!(
            DependencyError::UnknownDependent.to_string(),
            "The dependent entity does not exist."
        );
    }

    #[test]
    fn unknown_prerequisite_error_has_message() {
        assert_eq!(
            DependencyError::UnknownPrerequisite.to_string(),
            "The prerequisite entity does not exist."
        );
    }
}
