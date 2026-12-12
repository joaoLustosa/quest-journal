use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use quest_core::{DependencyError, Quest, QuestDependencyGraph};

use crate::{DependencyRepository, QuestRepository};

#[derive(Debug)]
pub enum GetAvailableQuestsError<QuestStoreError, DependencyStoreError> {
    QuestRepository(QuestStoreError),
    DependencyRepository(DependencyStoreError),
    InvalidDependencyGraph(DependencyError),
}

impl<QuestStoreError, DependencyStoreError> fmt::Display
    for GetAvailableQuestsError<QuestStoreError, DependencyStoreError>
where
    QuestStoreError: fmt::Display,
    DependencyStoreError: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::QuestRepository(error) => {
                write!(f, "Failed to retrieve quests: {error}")
            }
            Self::DependencyRepository(error) => {
                write!(f, "Failed to retrieve dependencies: {error}")
            }
            Self::InvalidDependencyGraph(error) => {
                write!(f, "Invalid quest dependency graph: {error}")
            }
        }
    }
}

impl<QuestStoreError, DependencyStoreError> Error
    for GetAvailableQuestsError<QuestStoreError, DependencyStoreError>
where
    QuestStoreError: Error + 'static,
    DependencyStoreError: Error + 'static,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::QuestRepository(error) => Some(error),
            Self::DependencyRepository(error) => Some(error),
            Self::InvalidDependencyGraph(error) => Some(error),
        }
    }
}

pub struct GetAvailableQuests;

impl GetAvailableQuests {
    pub fn execute<Q, D>(
        quest_repository: &Q,
        dependency_repository: &D,
    ) -> Result<Vec<Quest>, GetAvailableQuestsError<Q::Error, D::Error>>
    where
        Q: QuestRepository,
        D: DependencyRepository,
    {
        let quests = quest_repository
            .find_all()
            .map_err(GetAvailableQuestsError::QuestRepository)?;

        let dependencies = dependency_repository
            .find_quest_dependencies()
            .map_err(GetAvailableQuestsError::DependencyRepository)?;

        let mut graph = QuestDependencyGraph::new();

        for quest in &quests {
            graph.add_node(quest.id());
        }

        for dependency in dependencies {
            graph
                .add_dependency(*dependency.dependent(), *dependency.prerequisite())
                .map_err(GetAvailableQuestsError::InvalidDependencyGraph)?;
        }

        let completed_ids: HashSet<_> = quests
            .iter()
            .filter(|quest| quest.is_completed())
            .map(|quest| quest.id())
            .collect();

        let available = quests
            .into_iter()
            .filter(|quest| {
                !quest.is_completed()
                    && graph.prerequisites_satisfied(&quest.id(), |prerequisite| {
                        completed_ids.contains(prerequisite)
                    })
            })
            .collect();

        Ok(available)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use quest_core::{CampaignDependency, CampaignId, QuestDependency, QuestId};

    #[derive(Debug)]
    struct StorageError;

    impl fmt::Display for StorageError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Storage operation failed")
        }
    }

    impl Error for StorageError {}

    #[derive(Default)]
    struct InMemoryQuestRepository {
        quests: Vec<Quest>,
        fail_on_find: bool,
    }

    impl QuestRepository for InMemoryQuestRepository {
        type Error = StorageError;

        fn insert(&mut self, quest: Quest) -> Result<(), Self::Error> {
            self.quests.push(quest);
            Ok(())
        }

        fn find_by_id(&self, id: QuestId) -> Result<Option<Quest>, Self::Error> {
            Ok(self.quests.iter().find(|q| q.id() == id).cloned())
        }

        fn find_by_campaign_id(&self, campaign_id: CampaignId) -> Result<Vec<Quest>, Self::Error> {
            Ok(self
                .quests
                .iter()
                .filter(|q| q.campaign_id() == campaign_id)
                .cloned()
                .collect())
        }

        fn update(&mut self, quest: Quest) -> Result<(), Self::Error> {
            let existing = self
                .quests
                .iter_mut()
                .find(|existing| existing.id() == quest.id())
                .ok_or(StorageError)?;

            *existing = quest;
            Ok(())
        }

        fn find_all(&self) -> Result<Vec<Quest>, Self::Error> {
            if self.fail_on_find {
                return Err(StorageError);
            }

            Ok(self.quests.clone())
        }
    }

    #[derive(Default)]
    struct InMemoryDependencyRepository {
        quest_dependencies: Vec<QuestDependency>,
        fail_on_find: bool,
    }

    impl DependencyRepository for InMemoryDependencyRepository {
        type Error = StorageError;

        fn insert_campaign_dependency(
            &mut self,
            dependency: CampaignDependency,
        ) -> Result<(), Self::Error> {
            let _ = dependency;
            Ok(())
        }

        fn find_campaign_dependencies(&self) -> Result<Vec<CampaignDependency>, Self::Error> {
            Ok(Vec::new())
        }

        fn insert_quest_dependency(
            &mut self,
            dependency: QuestDependency,
        ) -> Result<(), Self::Error> {
            self.quest_dependencies.push(dependency);
            Ok(())
        }

        fn find_quest_dependencies(&self) -> Result<Vec<QuestDependency>, Self::Error> {
            if self.fail_on_find {
                return Err(StorageError);
            }

            Ok(self.quest_dependencies.clone())
        }
    }

    fn create_quest(campaign_id: CampaignId, title: &str) -> Quest {
        Quest::new(campaign_id, title).unwrap()
    }

    #[test]
    fn returns_quests_without_prerequisites() {
        let campaign_id = CampaignId::new();

        let first = create_quest(campaign_id, "First");
        let second = create_quest(campaign_id, "Second");

        let repository = InMemoryQuestRepository {
            quests: vec![first.clone(), second.clone()],
            ..Default::default()
        };

        let dependencies = InMemoryDependencyRepository::default();

        let result = GetAvailableQuests::execute(&repository, &dependencies).unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].id(), first.id());
        assert_eq!(result[1].id(), second.id());
    }

    #[test]
    fn returns_dependent_quest_when_prerequisite_is_completed() {
        let campaign_id = CampaignId::new();

        let mut prerequisite = create_quest(campaign_id, "Prerequisite");
        let dependent = create_quest(campaign_id, "Dependent");

        prerequisite.complete();

        let dependency = QuestDependency::new(dependent.id(), prerequisite.id()).unwrap();

        let repository = InMemoryQuestRepository {
            quests: vec![prerequisite, dependent.clone()],
            ..Default::default()
        };

        let mut dependencies = InMemoryDependencyRepository::default();
        dependencies.quest_dependencies.push(dependency);

        let result = GetAvailableQuests::execute(&repository, &dependencies).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id(), dependent.id());
    }

    #[test]
    fn excludes_dependent_quest_when_prerequisite_is_unfinished() {
        let campaign_id = CampaignId::new();

        let prerequisite = create_quest(campaign_id, "Prerequisite");
        let dependent = create_quest(campaign_id, "Dependent");

        let dependency = QuestDependency::new(dependent.id(), prerequisite.id()).unwrap();

        let repository = InMemoryQuestRepository {
            quests: vec![prerequisite.clone(), dependent.clone()],
            ..Default::default()
        };

        let mut dependencies = InMemoryDependencyRepository::default();
        dependencies.quest_dependencies.push(dependency);

        let result = GetAvailableQuests::execute(&repository, &dependencies).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id(), prerequisite.id());
    }

    #[test]
    fn excludes_completed_quests() {
        let campaign_id = CampaignId::new();

        let mut completed = create_quest(campaign_id, "Completed");
        completed.complete();

        let repository = InMemoryQuestRepository {
            quests: vec![completed],
            ..Default::default()
        };

        let dependencies = InMemoryDependencyRepository::default();

        let result = GetAvailableQuests::execute(&repository, &dependencies).unwrap();

        assert!(result.is_empty());
    }

    #[test]
    fn rejects_dependencies_referencing_unknown_quests() {
        let campaign_id = CampaignId::new();

        let dependent = create_quest(campaign_id, "Dependent");
        let unknown = QuestId::new();

        let dependency = QuestDependency::new(dependent.id(), unknown).unwrap();

        let repository = InMemoryQuestRepository {
            quests: vec![dependent],
            ..Default::default()
        };

        let mut dependencies = InMemoryDependencyRepository::default();
        dependencies.quest_dependencies.push(dependency);

        let result = GetAvailableQuests::execute(&repository, &dependencies);

        assert!(matches!(
            result,
            Err(GetAvailableQuestsError::InvalidDependencyGraph(
                DependencyError::UnknownPrerequisite
            ))
        ));
    }

    #[test]
    fn propagates_quest_repository_errors() {
        let repository = InMemoryQuestRepository {
            fail_on_find: true,
            ..Default::default()
        };

        let dependencies = InMemoryDependencyRepository::default();

        let result = GetAvailableQuests::execute(&repository, &dependencies);

        assert!(matches!(
            result,
            Err(GetAvailableQuestsError::QuestRepository(StorageError))
        ));
    }

    #[test]
    fn propagates_dependency_repository_errors() {
        let repository = InMemoryQuestRepository::default();

        let dependencies = InMemoryDependencyRepository {
            fail_on_find: true,
            ..Default::default()
        };

        let result = GetAvailableQuests::execute(&repository, &dependencies);

        assert!(matches!(
            result,
            Err(GetAvailableQuestsError::DependencyRepository(StorageError))
        ));
    }
}
