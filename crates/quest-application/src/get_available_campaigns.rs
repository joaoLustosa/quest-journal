use std::collections::HashSet;
use std::error::Error;
use std::fmt;

use quest_core::{Campaign, CampaignDependencyGraph, DependencyError};

use crate::{CampaignRepository, DependencyRepository};

#[derive(Debug)]
pub enum GetAvailableCampaignsError<CampaignStoreError, DependencyStoreError> {
    CampaignRepository(CampaignStoreError),
    DependencyRepository(DependencyStoreError),
    InvalidDependencyGraph(DependencyError),
}

impl<CampaignStoreError, DependencyStoreError> fmt::Display
    for GetAvailableCampaignsError<CampaignStoreError, DependencyStoreError>
where
    CampaignStoreError: fmt::Display,
    DependencyStoreError: fmt::Display,
{
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CampaignRepository(error) => {
                write!(f, "Failed to retrieve campaigns: {error}")
            }
            Self::DependencyRepository(error) => {
                write!(f, "Failed to retrieve dependencies: {error}")
            }
            Self::InvalidDependencyGraph(error) => {
                write!(f, "Invalid campaign dependency graph: {error}")
            }
        }
    }
}

impl<CampaignStoreError, DependencyStoreError> Error
    for GetAvailableCampaignsError<CampaignStoreError, DependencyStoreError>
where
    CampaignStoreError: Error + 'static,
    DependencyStoreError: Error + 'static,
{
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::CampaignRepository(error) => Some(error),
            Self::DependencyRepository(error) => Some(error),
            Self::InvalidDependencyGraph(error) => Some(error),
        }
    }
}

pub struct GetAvailableCampaigns;

impl GetAvailableCampaigns {
    pub fn execute<C, D>(
        campaign_repository: &C,
        dependency_repository: &D,
    ) -> Result<Vec<Campaign>, GetAvailableCampaignsError<C::Error, D::Error>>
    where
        C: CampaignRepository,
        D: DependencyRepository,
    {
        let campaigns = campaign_repository
            .find_all()
            .map_err(GetAvailableCampaignsError::CampaignRepository)?;

        let dependencies = dependency_repository
            .find_campaign_dependencies()
            .map_err(GetAvailableCampaignsError::DependencyRepository)?;

        let mut graph = CampaignDependencyGraph::new();

        for campaign in &campaigns {
            graph.add_node(campaign.id());
        }

        for dependency in dependencies {
            graph
                .add_dependency(*dependency.dependent(), *dependency.prerequisite())
                .map_err(GetAvailableCampaignsError::InvalidDependencyGraph)?;
        }

        let completed_ids: HashSet<_> = campaigns
            .iter()
            .filter(|campaign| campaign.is_completed())
            .map(|campaign| campaign.id())
            .collect();

        let available = campaigns
            .into_iter()
            .filter(|campaign| {
                !campaign.is_completed()
                    && graph.prerequisites_satisfied(&campaign.id(), |prerequisite| {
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

    use quest_core::{Campaign, CampaignDependency, CampaignId, QuestDependency};

    #[derive(Debug)]
    struct StorageError;

    impl fmt::Display for StorageError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "Storage operation failed")
        }
    }

    impl Error for StorageError {}

    #[derive(Default)]
    struct InMemoryCampaignRepository {
        campaigns: Vec<Campaign>,
        fail_on_find: bool,
    }

    impl CampaignRepository for InMemoryCampaignRepository {
        type Error = StorageError;

        fn insert(&mut self, campaign: Campaign) -> Result<(), Self::Error> {
            self.campaigns.push(campaign);
            Ok(())
        }

        fn find_by_id(&self, id: CampaignId) -> Result<Option<Campaign>, Self::Error> {
            Ok(self.campaigns.iter().find(|c| c.id() == id).cloned())
        }

        fn update(&mut self, campaign: Campaign) -> Result<(), Self::Error> {
            let existing = self
                .campaigns
                .iter_mut()
                .find(|existing| existing.id() == campaign.id())
                .ok_or(StorageError)?;

            *existing = campaign;
            Ok(())
        }

        fn find_all(&self) -> Result<Vec<Campaign>, Self::Error> {
            if self.fail_on_find {
                return Err(StorageError);
            }

            Ok(self.campaigns.clone())
        }
    }

    #[derive(Default)]
    struct InMemoryDependencyRepository {
        campaign_dependencies: Vec<CampaignDependency>,
        fail_on_find: bool,
    }

    impl DependencyRepository for InMemoryDependencyRepository {
        type Error = StorageError;

        fn insert_campaign_dependency(
            &mut self,
            dependency: CampaignDependency,
        ) -> Result<(), Self::Error> {
            self.campaign_dependencies.push(dependency);
            Ok(())
        }

        fn find_campaign_dependencies(&self) -> Result<Vec<CampaignDependency>, Self::Error> {
            if self.fail_on_find {
                return Err(StorageError);
            }

            Ok(self.campaign_dependencies.clone())
        }

        fn insert_quest_dependency(
            &mut self,
            _dependency: QuestDependency,
        ) -> Result<(), Self::Error> {
            Ok(())
        }

        fn find_quest_dependencies(&self) -> Result<Vec<QuestDependency>, Self::Error> {
            Ok(Vec::new())
        }
    }

    #[test]
    fn returns_campaigns_without_prerequisites() {
        let first = Campaign::new("First campaign").unwrap();
        let second = Campaign::new("Second campaign").unwrap();

        let repository = InMemoryCampaignRepository {
            campaigns: vec![first.clone(), second.clone()],
            ..Default::default()
        };

        let dependencies = InMemoryDependencyRepository::default();

        let result = GetAvailableCampaigns::execute(&repository, &dependencies).unwrap();

        assert_eq!(result.len(), 2);
        assert_eq!(result[0].id(), first.id());
        assert_eq!(result[1].id(), second.id());
    }

    #[test]
    fn returns_dependent_campaign_when_prerequisite_is_completed() {
        let mut prerequisite = Campaign::new("Prerequisite").unwrap();
        let dependent = Campaign::new("Dependent").unwrap();

        prerequisite.complete_if_all_quests_completed(&[quest_core::Quest::new(
            prerequisite.id(),
            "Complete prerequisite",
        )
        .unwrap()]);

        // A campaign cannot complete with an unfinished quest.
        // Use an empty campaign here only to verify that it remains incomplete.
        // The test below will establish completion through its public API.

        let mut prerequisite = Campaign::new("Prerequisite").unwrap();
        let mut prerequisite_quest =
            quest_core::Quest::new(prerequisite.id(), "Complete prerequisite").unwrap();

        prerequisite_quest.complete();

        prerequisite.complete_if_all_quests_completed(&[prerequisite_quest]);

        let dependency = CampaignDependency::new(dependent.id(), prerequisite.id()).unwrap();

        let repository = InMemoryCampaignRepository {
            campaigns: vec![prerequisite, dependent.clone()],
            ..Default::default()
        };

        let mut dependencies = InMemoryDependencyRepository::default();
        dependencies.campaign_dependencies.push(dependency);

        let result = GetAvailableCampaigns::execute(&repository, &dependencies).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id(), dependent.id());
    }

    #[test]
    fn excludes_dependent_campaign_when_prerequisite_is_unfinished() {
        let prerequisite = Campaign::new("Prerequisite").unwrap();
        let dependent = Campaign::new("Dependent").unwrap();

        let dependency = CampaignDependency::new(dependent.id(), prerequisite.id()).unwrap();

        let repository = InMemoryCampaignRepository {
            campaigns: vec![prerequisite.clone(), dependent],
            ..Default::default()
        };

        let mut dependencies = InMemoryDependencyRepository::default();
        dependencies.campaign_dependencies.push(dependency);

        let result = GetAvailableCampaigns::execute(&repository, &dependencies).unwrap();

        assert_eq!(result.len(), 1);
        assert_eq!(result[0].id(), prerequisite.id());
    }

    #[test]
    fn excludes_completed_campaigns() {
        let mut campaign = Campaign::new("Completed campaign").unwrap();

        let mut quest = quest_core::Quest::new(campaign.id(), "Complete campaign").unwrap();

        quest.complete();

        campaign.complete_if_all_quests_completed(&[quest]);

        let repository = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            ..Default::default()
        };

        let dependencies = InMemoryDependencyRepository::default();

        let result = GetAvailableCampaigns::execute(&repository, &dependencies).unwrap();

        assert!(result.is_empty());
    }

    #[test]
    fn rejects_dependencies_referencing_unknown_campaigns() {
        let dependent = Campaign::new("Dependent").unwrap();
        let unknown = CampaignId::new();

        let dependency = CampaignDependency::new(dependent.id(), unknown).unwrap();

        let repository = InMemoryCampaignRepository {
            campaigns: vec![dependent],
            ..Default::default()
        };

        let mut dependencies = InMemoryDependencyRepository::default();
        dependencies.campaign_dependencies.push(dependency);

        let result = GetAvailableCampaigns::execute(&repository, &dependencies);

        assert!(matches!(
            result,
            Err(GetAvailableCampaignsError::InvalidDependencyGraph(
                DependencyError::UnknownPrerequisite
            ))
        ));
    }

    #[test]
    fn propagates_campaign_repository_errors() {
        let repository = InMemoryCampaignRepository {
            fail_on_find: true,
            ..Default::default()
        };

        let dependencies = InMemoryDependencyRepository::default();

        let result = GetAvailableCampaigns::execute(&repository, &dependencies);

        assert!(matches!(
            result,
            Err(GetAvailableCampaignsError::CampaignRepository(StorageError))
        ));
    }

    #[test]
    fn propagates_dependency_repository_errors() {
        let repository = InMemoryCampaignRepository::default();

        let dependencies = InMemoryDependencyRepository {
            fail_on_find: true,
            ..Default::default()
        };

        let result = GetAvailableCampaigns::execute(&repository, &dependencies);

        assert!(matches!(
            result,
            Err(GetAvailableCampaignsError::DependencyRepository(
                StorageError
            ))
        ));
    }
}
