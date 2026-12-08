use std::error::Error;
use std::fmt;

use crate::{CampaignId, QuestId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DependencyError {
    SelfDependency,
}

impl fmt::Display for DependencyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::SelfDependency => {
                write!(f, "An entity cannot depend on itself.")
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

pub type CampaignDependency = Dependency<CampaignId>;
pub type QuestDependency = Dependency<QuestId>;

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
}
