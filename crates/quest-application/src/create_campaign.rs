use std::error::Error;
use std::fmt;

use quest_core::{Campaign, CampaignId, DomainError};

use crate::CampaignRepository;

#[derive(Debug)]
pub enum CreateCampaignError<E> {
    Domain(DomainError),
    Repository(E),
}

impl<E: fmt::Display> fmt::Display for CreateCampaignError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Domain(error) => write!(f, "Campaign creation failed: {error}"),
            Self::Repository(error) => {
                write!(f, "Failed to persist campaign: {error}")
            }
        }
    }
}

impl<E: Error + 'static> Error for CreateCampaignError<E> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Domain(error) => Some(error),
            Self::Repository(error) => Some(error),
        }
    }
}

pub struct CreateCampaign;

impl CreateCampaign {
    pub fn execute<R>(
        repository: &mut R,
        title: impl Into<String>,
    ) -> Result<CampaignId, CreateCampaignError<R::Error>>
    where
        R: CampaignRepository,
    {
        let campaign = Campaign::new(title).map_err(CreateCampaignError::Domain)?;

        let campaign_id = campaign.id();

        repository
            .insert(campaign)
            .map_err(CreateCampaignError::Repository)?;

        Ok(campaign_id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use quest_core::CampaignId;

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
        fail_on_insert: bool,
    }

    impl CampaignRepository for InMemoryCampaignRepository {
        type Error = StorageError;

        fn insert(&mut self, campaign: Campaign) -> Result<(), Self::Error> {
            if self.fail_on_insert {
                return Err(StorageError);
            }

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
            Ok(self.campaigns.clone())
        }
    }

    #[test]
    fn creates_and_persists_campaign() {
        let mut repository = InMemoryCampaignRepository::default();

        let result = CreateCampaign::execute(&mut repository, "Learn Rust");

        let campaign_id = result.unwrap();

        assert_eq!(repository.campaigns.len(), 1);
        assert_eq!(repository.campaigns[0].id(), campaign_id);
        assert_eq!(repository.campaigns[0].title(), "Learn Rust");
    }

    #[test]
    fn rejects_invalid_campaign_title() {
        let mut repository = InMemoryCampaignRepository::default();

        let result = CreateCampaign::execute(&mut repository, "   ");

        assert!(matches!(
            result,
            Err(CreateCampaignError::Domain(DomainError::EmptyTitle))
        ));

        assert!(repository.campaigns.is_empty());
    }

    #[test]
    fn propagates_repository_errors() {
        let mut repository = InMemoryCampaignRepository {
            campaigns: Vec::new(),
            fail_on_insert: true,
        };

        let result = CreateCampaign::execute(&mut repository, "Learn Rust");

        assert!(matches!(
            result,
            Err(CreateCampaignError::Repository(StorageError))
        ));

        assert!(repository.campaigns.is_empty());
    }
}
