use std::error::Error;
use std::fmt;

use quest_core::{CampaignId, DomainError};

use crate::CampaignRepository;

#[derive(Debug)]
pub enum RenameCampaignError<E> {
    NotFound(CampaignId),
    Domain(DomainError),
    Repository(E),
}

impl<E: fmt::Display> fmt::Display for RenameCampaignError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound(id) => {
                write!(f, "Campaign {id} was not found.")
            }
            Self::Domain(error) => {
                write!(f, "Campaign renaming failed: {error}")
            }
            Self::Repository(error) => {
                write!(f, "Failed to update campaign: {error}")
            }
        }
    }
}

impl<E: Error + 'static> Error for RenameCampaignError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::NotFound(_) => None,
            Self::Domain(error) => Some(error),
            Self::Repository(error) => Some(error),
        }
    }
}

pub struct RenameCampaign;

impl RenameCampaign {
    pub fn execute<R>(
        repository: &mut R,
        campaign_id: CampaignId,
        new_title: impl Into<String>,
    ) -> Result<CampaignId, RenameCampaignError<R::Error>>
    where
        R: CampaignRepository,
    {
        let mut campaign = repository
            .find_by_id(campaign_id)
            .map_err(RenameCampaignError::Repository)?
            .ok_or(RenameCampaignError::NotFound(campaign_id))?;

        campaign
            .rename(new_title)
            .map_err(RenameCampaignError::Domain)?;

        repository
            .update(campaign)
            .map_err(RenameCampaignError::Repository)?;

        Ok(campaign_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quest_core::{Campaign, CampaignId};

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
        fail_on_update: bool,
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
            if self.fail_on_update {
                return Err(StorageError);
            }

            let existing = self
                .campaigns
                .iter_mut()
                .find(|existing| existing.id() == campaign.id())
                .ok_or(StorageError)?;

            *existing = campaign;
            Ok(())
        }

        fn find_all(&self) -> Result<Vec<Campaign>, Self::Error> {
            Ok(self.campaigns.clone())
        }
    }

    #[test]
    fn renames_existing_campaign() {
        let campaign = Campaign::new("Old title").unwrap();
        let campaign_id = campaign.id();

        let mut repository = InMemoryCampaignRepository::default();
        repository.insert(campaign).unwrap();

        let result = RenameCampaign::execute(&mut repository, campaign_id, "New title");

        assert_eq!(result.unwrap(), campaign_id);
        assert_eq!(repository.campaigns[0].title(), "New title");
    }

    #[test]
    fn rejects_invalid_campaign_title() {
        let campaign = Campaign::new("Original title").unwrap();
        let campaign_id = campaign.id();

        let mut repository = InMemoryCampaignRepository::default();
        repository.insert(campaign).unwrap();

        let result = RenameCampaign::execute(&mut repository, campaign_id, "   ");

        assert!(matches!(
            result,
            Err(RenameCampaignError::Domain(DomainError::EmptyTitle))
        ));

        assert_eq!(repository.campaigns[0].title(), "Original title");
    }

    #[test]
    fn rejects_unknown_campaign() {
        let mut repository = InMemoryCampaignRepository::default();
        let campaign_id = CampaignId::new();

        let result = RenameCampaign::execute(&mut repository, campaign_id, "New title");

        assert!(matches!(
            result,
            Err(RenameCampaignError::NotFound(id)) if id == campaign_id
        ));
    }

    #[test]
    fn propagates_repository_update_errors() {
        let campaign = Campaign::new("Original title").unwrap();
        let campaign_id = campaign.id();

        let mut repository = InMemoryCampaignRepository {
            campaigns: vec![campaign],
            fail_on_update: true,
        };

        let result = RenameCampaign::execute(&mut repository, campaign_id, "New title");

        assert!(matches!(
            result,
            Err(RenameCampaignError::Repository(StorageError))
        ));
    }
}
