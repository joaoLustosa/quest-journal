use crate::{CampaignId, QuestId};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Dependency<T> {
    dependent: T,
    prerequisite: T,
}

impl<T> Dependency<T> {
    pub const fn new(dependent: T, prerequisite: T) -> Self {
        Self {
            dependent,
            prerequisite,
        }
    }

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

        let dependency = CampaignDependency::new(dependent, prerequisite);

        assert_eq!(*dependency.dependent(), dependent);
        assert_eq!(*dependency.prerequisite(), prerequisite);
    }

    #[test]
    fn quest_dependency_preserves_direction() {
        let prerequisite = QuestId::new();
        let dependent = QuestId::new();

        let dependency = QuestDependency::new(dependent, prerequisite);

        assert_eq!(*dependency.dependent(), dependent);
        assert_eq!(*dependency.prerequisite(), prerequisite);
    }
}
